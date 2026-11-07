use std::{
  collections::HashMap,
  ffi::c_void,
  panic::{AssertUnwindSafe, catch_unwind},
  sync::{Arc, Mutex, OnceLock}
};

use andromeda_abi::{
  ABI_MAJOR, AN_STATUS_FAULT, AN_STATUS_NOT_FOUND, AN_STATUS_VERSION, AnMemoryV1, AnScanV1, AnStatus, AnUiV1
};
use andromeda_common::adapters::{
  ActiveAdapter, AdapterFactory, AdapterServices, BuildIdentity, GameId, GameRequirement, InterfaceProvider,
  InterfaceTable, ProbeResult, ProcessObservation, SessionAccess, SharedOptionalSessionAttachment
};
use andromeda_common::lifecycle::LifecycleRuntime;

use super::SessionRuntimeAccess;

#[derive(Clone, Eq, Hash, PartialEq)]
struct InterfaceKey {
  namespace: String,
  major: u32
}

#[derive(Clone)]
struct Published {
  provider: Arc<dyn InterfaceProvider>,
  // Lifetime/provenance only. Provider/session gates remain the only admission
  // authority; generation and module leases remain reachable through the owner.
  owner: Option<Arc<dyn ActiveAdapter>>,
  identity: Option<BuildIdentity>
}

impl Published {
  fn common(provider: Arc<dyn InterfaceProvider>) -> Self {
    Self {
      provider,
      owner: None,
      identity: None
    }
  }
}

#[derive(Clone)]
struct RegisteredFactory {
  id: GameId,
  factory: Arc<dyn AdapterFactory>
}

struct State {
  factories: Vec<RegisteredFactory>,
  selected: Option<Arc<dyn ActiveAdapter>>,
  hooks_installed: bool,
  interfaces: HashMap<InterfaceKey, Published>,
  common: HashMap<InterfaceKey, Published>,
  retired_adapters: Vec<Arc<dyn ActiveAdapter>>,
  #[allow(dead_code)]
  retired_providers: Vec<Arc<dyn InterfaceProvider>>,
  retired_factories: Vec<Arc<dyn AdapterFactory>>,
  capability_revision: u64,
  publication: Option<&'static crate::host_publication::HostPublicationCoordinator>,
  diagnostics: Vec<String>
}

pub(crate) struct AdapterRegistry {
  state: Mutex<State>
}

static GLOBAL: OnceLock<Arc<AdapterRegistry>> = OnceLock::new();
static INITIALIZED: OnceLock<()> = OnceLock::new();

impl AdapterRegistry {
  fn new(
    common: HashMap<InterfaceKey, Published>,
    publication: Option<&'static crate::host_publication::HostPublicationCoordinator>
  ) -> Self {
    Self {
      state: Mutex::new(State {
        factories: Vec::new(),
        selected: None,
        hooks_installed: false,
        interfaces: common.clone(),
        common,
        retired_adapters: Vec::new(),
        retired_providers: Vec::new(),
        retired_factories: Vec::new(),
        capability_revision: 0,
        publication,
        diagnostics: Vec::new()
      })
    }
  }

  fn record(&self, diagnostic: String) {
    log::warn!("adapter registry: {diagnostic}");
    if let Ok(mut state) = self.state.lock() {
      state.diagnostics.push(diagnostic);
    }
  }

  fn register_factories(&self, factories: Vec<Arc<dyn AdapterFactory>>) {
    let mut grouped: HashMap<GameId, Vec<Arc<dyn AdapterFactory>>> = HashMap::new();
    for factory in factories {
      match catch_unwind(AssertUnwindSafe(|| factory.id().clone())) {
        Ok(id) => {
          grouped.entry(id).or_default().push(factory);
        }
        Err(_) => {
          self.record("adapter factory panicked while publishing its ID".to_string());
          if let Ok(mut state) = self.state.lock() {
            state.retired_factories.push(factory);
          }
        }
      }
    }
    let mut accepted = Vec::new();
    let mut retired = Vec::new();
    for (id, candidates) in grouped {
      if candidates.len() == 1 {
        accepted.push(RegisteredFactory {
          id,
          factory: candidates.into_iter().next().expect("factory count checked")
        });
      } else {
        self.record(format!("duplicate adapter factory id {id} rejected"));
        retired.extend(candidates);
      }
    }
    accepted.sort_by(|left, right| left.id.cmp(&right.id));
    if let Ok(mut state) = self.state.lock() {
      state.factories = accepted;
      state.retired_factories.extend(retired);
    }
  }

  fn select(&self, observation: &ProcessObservation, services: &AdapterServices) {
    let factories = self
      .state
      .lock()
      .map(|state| state.factories.clone())
      .unwrap_or_default();
    let mut verified = Vec::new();
    for registered in factories {
      let factory_id = registered.id.clone();
      let result = catch_unwind(AssertUnwindSafe(|| registered.factory.prepare(observation, services)));
      match result {
        Ok(ProbeResult::Verified(adapter)) => match adapter_identity(&adapter) {
          Ok(identity) if identity.game_id == factory_id => verified.push(adapter),
          Ok(identity) => {
            self.record(format!(
              "adapter factory {} returned mismatching identity {}",
              factory_id, identity.game_id
            ));
            self.deactivate_and_retain(adapter);
          }
          Err(()) => {
            self.record(format!("adapter factory {factory_id} returned a panicking identity"));
            self.deactivate_and_retain(adapter);
          }
        },
        Ok(ProbeResult::Candidate { diagnostic }) => self.record(diagnostic),
        Ok(ProbeResult::Failed { diagnostic }) => self.record(diagnostic),
        Ok(ProbeResult::Unsupported) => {}
        Err(_) => self.record(format!("adapter factory {factory_id} panicked during preparation"))
      }
    }

    match verified.len() {
      0 => {}
      1 => {
        let adapter = verified.pop().expect("verified adapter count checked");
        if let Err(diagnostic) = self.publish(adapter.clone()) {
          self.record(diagnostic);
          self.deactivate_and_retain(adapter);
        }
      }
      _ => {
        self.record("ambiguous verified adapter candidates rejected".to_string());
        for adapter in verified {
          self.deactivate_and_retain(adapter);
        }
      }
    }
  }

  fn publish(&self, adapter: Arc<dyn ActiveAdapter>) -> Result<(), String> {
    let identity =
      adapter_identity(&adapter).map_err(|()| "selected adapter panicked while publishing its identity".to_string())?;
    let adapter_id = &identity.game_id;
    let publications = catch_unwind(AssertUnwindSafe(|| adapter.interfaces()))
      .map_err(|_| "selected adapter panicked while publishing interfaces".to_string())?;
    let returned = publications
      .into_iter()
      .map(|publication| (publication.namespace, publication.major, publication.provider))
      .collect::<Vec<_>>();
    let mut additions = HashMap::new();
    for (namespace, major, provider) in &returned {
      let key = match validate_namespace(namespace, *major) {
        Ok(key) => key,
        Err(diagnostic) => {
          self.retain_returned_providers(&returned);
          return Err(format!("adapter {adapter_id} {diagnostic}"));
        }
      };
      if additions.contains_key(&key) {
        self.retain_returned_providers(&returned);
        return Err(format!(
          "adapter {adapter_id} published duplicate namespace/major {namespace}/{major}"
        ));
      }
      additions.insert(
        key,
        Published {
          provider: provider.clone(),
          owner: Some(adapter.clone()),
          identity: Some(identity.clone())
        }
      );
    }
    let mut state = match self.state.lock() {
      Ok(state) => state,
      Err(_) => {
        self.retain_returned_providers(&returned);
        return Err("adapter registry lock poisoned".to_string());
      }
    };
    if state.selected.is_some() {
      state
        .retired_providers
        .extend(returned.iter().map(|(_, _, provider)| provider.clone()));
      return Err("adapter selection is already published; hot replacement is disabled".to_string());
    }
    let mut merged = state.common.clone();
    for (key, publication) in &additions {
      if merged.contains_key(key) {
        state
          .retired_providers
          .extend(returned.iter().map(|(_, _, provider)| provider.clone()));
        return Err(format!(
          "adapter namespace/major {}/{} conflicts with an existing publication",
          key.namespace, key.major
        ));
      }
      merged.insert(key.clone(), publication.clone());
    }
    state.interfaces = merged;
    state.selected = Some(adapter);
    drop(state);
    self.bump_capability_revision();
    Ok(())
  }

  fn retain_adapter(&self, adapter: Arc<dyn ActiveAdapter>) {
    if let Ok(mut state) = self.state.lock() {
      state.retired_adapters.push(adapter);
    }
  }

  fn retain_returned_providers(&self, returned: &[(String, u32, Arc<dyn InterfaceProvider>)]) {
    if let Ok(mut state) = self.state.lock() {
      state
        .retired_providers
        .extend(returned.iter().map(|(_, _, provider)| provider.clone()));
    }
  }

  fn deactivate_and_retain(&self, adapter: Arc<dyn ActiveAdapter>) {
    if catch_unwind(AssertUnwindSafe(|| adapter.deactivate())).is_err() {
      self.record("adapter panicked while being deactivated".to_string());
    }
    self.retain_adapter(adapter);
  }

  fn bump_capability_revision(&self) {
    let Some(publication) = self.state.lock().ok().and_then(|state| state.publication) else {
      return;
    };
    match publication.publish_capability_change() {
      Ok(revision) => {
        if let Ok(mut state) = self.state.lock() {
          state.capability_revision = revision;
        }
      }
      Err(status) => self.record(format!("capability revision publication failed: status {status}"))
    }
  }

  fn query(
    &self,
    context: *mut c_void,
    name: &str,
    requested_major: u32,
    min_minor: u32,
    min_size: u32
  ) -> Result<*const c_void, AnStatus> {
    if name == "ui.immediate" && crate::plugins::lifecycle_event_active() {
      return Err(andromeda_abi::AN_STATUS_NOT_READY);
    }
    let publication = {
      let state = self.state.lock().map_err(|_| andromeda_abi::AN_STATUS_NOT_READY)?;
      if let Some(publication) = state.interfaces.get(&InterfaceKey {
        namespace: name.to_string(),
        major: requested_major
      }) {
        publication.clone()
      } else if state.interfaces.keys().any(|key| key.namespace == name) {
        return Err(AN_STATUS_VERSION);
      } else {
        return Err(AN_STATUS_NOT_FOUND);
      }
    };
    // Keep the publication's adapter owner alive across a lookup racing
    // withdrawal. The immutable identity is diagnostic, never authorization.
    let _owner = &publication.owner;
    let table = match catch_unwind(AssertUnwindSafe(|| publication.provider.resolve(context))) {
      Ok(Ok(table)) => table,
      Ok(Err(status)) if status == andromeda_abi::AN_STATUS_VERSION => return Err(AN_STATUS_VERSION),
      Ok(Err(andromeda_abi::AN_STATUS_INVALID_ARGUMENT)) => return Err(AN_STATUS_VERSION),
      Ok(Err(andromeda_abi::AN_STATUS_REVOKED)) => return Err(andromeda_abi::AN_STATUS_REVOKED),
      Ok(Err(_)) | Err(_) => {
        log::debug!(
          "capability {name}/{requested_major} unavailable; selected identity={:?}",
          publication.identity
        );
        return Err(AN_STATUS_NOT_FOUND);
      }
    };
    let header = table.header();
    if header.major != requested_major || header.struct_size < min_size || header.minor < min_minor {
      return Err(AN_STATUS_VERSION);
    }
    Ok(table.as_ptr())
  }

  fn matches(&self, fingerprint: Option<&str>, requirements: Option<&[GameRequirement]>) -> bool {
    let adapter = self.state.lock().ok().and_then(|state| state.selected.clone());
    let Some(adapter) = adapter else {
      return fingerprint.is_none() && requirements.map_or(true, |items| items.is_empty());
    };
    let Ok(identity) = adapter_identity(&adapter) else {
      return false;
    };
    if fingerprint.is_some_and(|value| value != identity.fingerprint) {
      return false;
    }
    let Some(requirements) = requirements else {
      return true;
    };
    if requirements.is_empty() {
      return true;
    }
    requirements
      .iter()
      .any(|requirement| catch_unwind(AssertUnwindSafe(|| adapter.matches_requirement(requirement))).unwrap_or(false))
  }

  fn selected(&self) -> Option<Arc<dyn ActiveAdapter>> {
    self.state.lock().ok().and_then(|state| state.selected.clone())
  }

  fn optional_attachment(&self) -> Option<SharedOptionalSessionAttachment> {
    // Clone the adapter while holding the registry lock, then call the
    // adapter accessor after the lock has been released.  The accessor is a
    // retained owner snapshot, not a provider lifecycle call.
    let adapter = self.selected()?;
    catch_unwind(AssertUnwindSafe(|| adapter.optional_attachment()))
      .ok()
      .flatten()
  }

  fn install_selected_hooks_inner(&self) -> Result<(), AnStatus> {
    let adapter = {
      let mut state = self.state.lock().map_err(|_| AN_STATUS_FAULT)?;
      if state.hooks_installed {
        return Ok(());
      }
      let Some(adapter) = state.selected.clone() else {
        return Ok(());
      };
      state.hooks_installed = true;
      adapter
    };
    let result = catch_unwind(AssertUnwindSafe(|| adapter.install_hooks()));
    match result {
      Ok(Ok(())) => Ok(()),
      Ok(Err(status)) => {
        self.quarantine_selected(format!("selected adapter hook installation failed: status {status}"));
        Err(status)
      }
      Err(_) => {
        self.quarantine_selected(String::from("selected adapter panicked during hook installation"));
        Err(AN_STATUS_FAULT)
      }
    }
  }

  fn quarantine_selected(&self, diagnostic: String) {
    let selected = if let Ok(mut state) = self.state.lock() {
      let selected = state.selected.take();
      let providers = state
        .interfaces
        .iter()
        .filter(|(key, _)| !state.common.contains_key(*key))
        .map(|(_, publication)| publication.provider.clone())
        .collect::<Vec<_>>();
      state.retired_providers.extend(providers);
      state.interfaces = state.common.clone();
      selected
    } else {
      None
    };
    if let Some(selected) = selected {
      self.deactivate_and_retain(selected);
      self.bump_capability_revision();
    }
    self.record(diagnostic);
  }

  #[allow(dead_code)]
  fn disable_selected_inner(&self) {
    let old = if let Ok(mut state) = self.state.lock() {
      let old = state.selected.take();
      let retired = state
        .interfaces
        .iter()
        .filter(|(name, _)| !state.common.contains_key(*name))
        .map(|(_, publication)| publication.provider.clone())
        .collect::<Vec<_>>();
      state.retired_providers.extend(retired);
      state.interfaces = state.common.clone();
      old
    } else {
      None
    };
    if let Some(old) = old {
      self.deactivate_and_retain(old);
      self.bump_capability_revision();
    }
  }
}

fn adapter_identity(adapter: &Arc<dyn ActiveAdapter>) -> Result<BuildIdentity, ()> {
  catch_unwind(AssertUnwindSafe(|| adapter.identity().clone())).map_err(|_| ())
}

fn validate_namespace(namespace: &str, major: u32) -> Result<InterfaceKey, String> {
  let id = GameId::new(namespace).map_err(|_| "published an invalid interface namespace".to_string())?;
  if id.as_str() == "common" ||
    id.as_str().starts_with("common.") ||
    id.as_str() == "ui" ||
    id.as_str().starts_with("ui.")
  {
    return Err(format!("published reserved namespace {namespace}"));
  }
  Ok(InterfaceKey {
    namespace: id.as_str().to_string(),
    major
  })
}

fn common_publications(sessions: Arc<dyn SessionRuntimeAccess>) -> HashMap<InterfaceKey, Published> {
  let common_sessions: Arc<dyn SessionAccess> = sessions.clone();
  let mut common = HashMap::new();
  if let Some(publication) = crate::plugins::plugin_messages_interface_publication() {
    common.insert(
      InterfaceKey {
        namespace: publication.namespace,
        major: publication.major
      },
      Published::common(publication.provider)
    );
  }
  let publication = crate::plugins::ui_actions_interface_publication();
  common.insert(
    InterfaceKey {
      namespace: publication.namespace,
      major: publication.major
    },
    Published::common(publication.provider)
  );
  common.insert(
    InterfaceKey {
      namespace: "common.runtime".to_string(),
      major: ABI_MAJOR
    },
    Published::common(Arc::new(RuntimeProvider {
      sessions: sessions.clone()
    }))
  );
  common.insert(
    InterfaceKey {
      namespace: "common.memory".to_string(),
      major: ABI_MAJOR
    },
    Published::common(Arc::new(StaticProvider {
      sessions: common_sessions.clone(),
      pointer: (&crate::plugins::common_api::MEMORY_TABLE as *const AnMemoryV1) as usize
    }))
  );
  common.insert(
    InterfaceKey {
      namespace: "common.scan".to_string(),
      major: ABI_MAJOR
    },
    Published::common(Arc::new(StaticProvider {
      sessions: common_sessions.clone(),
      pointer: (&crate::plugins::common_api::SCAN_TABLE as *const AnScanV1) as usize
    }))
  );
  common.insert(
    InterfaceKey {
      namespace: "common.lifecycle".to_string(),
      major: andromeda_abi::lifecycle::LIFECYCLE_ABI_MAJOR
    },
    Published::common(Arc::new(StaticProvider {
      sessions: common_sessions.clone(),
      pointer: LifecycleRuntime::new().bridge().table() as *const _ as usize
    }))
  );
  common.insert(
    InterfaceKey {
      namespace: "ui.immediate".to_string(),
      major: ABI_MAJOR
    },
    Published::common(Arc::new(StaticProvider {
      sessions: common_sessions,
      pointer: (&crate::ui::plugin_api::TABLE as *const AnUiV1) as usize
    }))
  );
  common
}

struct RuntimeProvider {
  sessions: Arc<dyn SessionRuntimeAccess>
}

impl InterfaceProvider for RuntimeProvider {
  fn resolve(&self, context: *mut c_void) -> Result<InterfaceTable, AnStatus> {
    let pointer = self.sessions.runtime(context)?;
    unsafe { InterfaceTable::from_raw(pointer.cast()) }
  }
}

struct StaticProvider {
  sessions: Arc<dyn andromeda_common::adapters::SessionAccess>,
  pointer: usize
}

impl InterfaceProvider for StaticProvider {
  fn resolve(&self, context: *mut c_void) -> Result<InterfaceTable, AnStatus> {
    self.sessions.validate(context)?;
    unsafe { InterfaceTable::from_raw(self.pointer as *const c_void) }
  }
}

pub(crate) fn initialize(
  observation: ProcessObservation,
  services: AdapterServices,
  factories: Vec<Arc<dyn AdapterFactory>>,
  sessions: Arc<dyn SessionRuntimeAccess>
) -> Arc<AdapterRegistry> {
  let registry = GLOBAL
    .get_or_init(|| {
      Arc::new(AdapterRegistry::new(
        common_publications(sessions),
        Some(crate::host_publication::production())
      ))
    })
    .clone();
  if INITIALIZED.set(()).is_err() {
    registry.record("duplicate production adapter initialization ignored".to_string());
    return registry;
  }
  registry.register_factories(factories);
  registry.select(&observation, &services);
  registry
}

pub(crate) fn query_interface(
  context: *mut c_void,
  name: &str,
  requested_major: u32,
  min_minor: u32,
  min_size: u32
) -> Result<*const c_void, AnStatus> {
  let registry = GLOBAL
    .get_or_init(|| {
      Arc::new(AdapterRegistry::new(
        common_publications(crate::plugins::session_runtime_access()),
        Some(crate::host_publication::production())
      ))
    })
    .clone();
  registry.query(context, name, requested_major, min_minor, min_size)
}

#[allow(dead_code)]
pub(crate) fn disable_selected() {
  if let Some(registry) = GLOBAL.get() {
    registry.disable_selected_inner();
  }
}

pub(crate) fn install_selected_hooks() -> Result<(), AnStatus> {
  GLOBAL
    .get()
    .map_or(Ok(()), |registry| registry.install_selected_hooks_inner())
}

pub(crate) fn selected_version() -> Option<String> {
  GLOBAL
    .get()
    .and_then(|registry| registry.selected())
    .and_then(|adapter| adapter_identity(&adapter).ok().map(|identity| identity.version))
}

pub(crate) fn event_drain() -> Option<andromeda_common::adapters::SharedEventDrain> {
  GLOBAL
    .get()
    .and_then(|registry| registry.selected())
    .and_then(|adapter| adapter.event_drain())
}

pub(crate) fn optional_attachment() -> Option<SharedOptionalSessionAttachment> {
  GLOBAL.get().and_then(|registry| registry.optional_attachment())
}

pub(crate) fn matches_requirements(fingerprint: Option<&str>, requirements: Option<&[GameRequirement]>) -> bool {
  GLOBAL.get().map_or(
    fingerprint.is_none() && requirements.map_or(true, |items| items.is_empty()),
    |registry| registry.matches(fingerprint, requirements)
  )
}

#[cfg(test)]
pub(crate) fn install_test_factory(
  factory: Arc<dyn AdapterFactory>,
  observation: ProcessObservation,
  services: AdapterServices,
  sessions: Arc<dyn SessionRuntimeAccess>
) {
  let registry = GLOBAL
    .get_or_init(|| Arc::new(AdapterRegistry::new(common_publications(sessions), None)))
    .clone();
  // Test factories are local fixtures. They must not advance the
  // process-resident lifecycle publication coordinator.
  if let Ok(mut state) = registry.state.lock() {
    state.publication = None;
  }
  disable_selected();
  registry.register_factories(vec![factory]);
  registry.select(&observation, &services);
}

#[cfg(test)]
pub(crate) fn reset_for_test() {
  if let Some(registry) = GLOBAL.get() {
    disable_selected();
    if let Ok(mut state) = registry.state.lock() {
      state.factories.clear();
      state.hooks_installed = false;
    }
  }
}

#[allow(dead_code)]
fn _identity_for_diagnostics(identity: &BuildIdentity) -> (&GameId, &str) {
  (&identity.game_id, identity.version.as_str())
}

#[cfg(test)]
mod tests {
  use super::*;
  use andromeda_common::adapters::{InterfacePublication, SessionAccess, UiRequest, UiRequestSink};
  use andromeda_common::services::CommonServices;
  use std::sync::atomic::{AtomicU32, Ordering};

  struct NoopSession;

  impl SessionAccess for NoopSession {
    fn validate(&self, _context: *mut c_void) -> Result<u64, AnStatus> {
      Ok(1)
    }
  }

  struct NoopUi;

  impl UiRequestSink for NoopUi {
    fn request(&self, _request: UiRequest) {}
  }

  struct FakeAdapter {
    identity: BuildIdentity,
    deactivations: Arc<AtomicU32>,
    hooks: Arc<AtomicU32>
  }

  impl ActiveAdapter for FakeAdapter {
    fn identity(&self) -> &BuildIdentity {
      &self.identity
    }

    fn matches_requirement(&self, requirement: &GameRequirement) -> bool {
      requirement
        .game_id
        .as_ref()
        .is_none_or(|id| id == &self.identity.game_id)
    }

    fn interfaces(&self) -> Vec<InterfacePublication> {
      Vec::new()
    }

    fn deactivate(&self) {
      self.deactivations.fetch_add(1, Ordering::Relaxed);
    }

    fn install_hooks(&self) -> Result<(), AnStatus> {
      self.hooks.fetch_add(1, Ordering::Relaxed);
      Ok(())
    }
  }

  struct FakeFactory {
    id: GameId,
    adapter: Arc<dyn ActiveAdapter>
  }

  impl AdapterFactory for FakeFactory {
    fn id(&self) -> &GameId {
      &self.id
    }

    fn prepare(&self, _observation: &ProcessObservation, _services: &AdapterServices) -> ProbeResult {
      ProbeResult::Verified(self.adapter.clone())
    }
  }

  #[test]
  fn conflicting_verified_candidates_are_rejected_in_either_order() {
    for reverse in [false, true] {
      let first_id = GameId::new("fixture.first").unwrap();
      let second_id = GameId::new("fixture.second").unwrap();
      let first_deactivations = Arc::new(AtomicU32::new(0));
      let second_deactivations = Arc::new(AtomicU32::new(0));
      let first: Arc<dyn AdapterFactory> = Arc::new(FakeFactory {
        id: first_id.clone(),
        adapter: Arc::new(FakeAdapter {
          identity: BuildIdentity {
            game_id: first_id.clone(),
            version: String::from("1"),
            fingerprint: String::from("a")
          },
          deactivations: first_deactivations.clone(),
          hooks: Arc::new(AtomicU32::new(0))
        })
      });
      let second: Arc<dyn AdapterFactory> = Arc::new(FakeFactory {
        id: second_id.clone(),
        adapter: Arc::new(FakeAdapter {
          identity: BuildIdentity {
            game_id: second_id.clone(),
            version: String::from("1"),
            fingerprint: String::from("b")
          },
          deactivations: second_deactivations.clone(),
          hooks: Arc::new(AtomicU32::new(0))
        })
      });
      let registry = AdapterRegistry::new(HashMap::new(), None);
      registry.register_factories(if reverse { vec![second, first] } else { vec![first, second] });
      let services = AdapterServices::new(CommonServices::new(), Arc::new(NoopSession), Arc::new(NoopUi));
      registry.select(
        &ProcessObservation {
          executable_name: String::from("fixture.exe"),
          architecture: String::from("amd64"),
          fingerprint: None,
          version_hint: None
        },
        &services
      );
      let state = registry.state.lock().unwrap();
      assert!(state.selected.is_none());
      assert_eq!(state.retired_adapters.len(), 2);
      assert_eq!(first_deactivations.load(Ordering::Relaxed), 1);
      assert_eq!(second_deactivations.load(Ordering::Relaxed), 1);
    }
  }

  #[test]
  fn selected_hooks_are_called_after_selection_without_holding_registry_state() {
    let id = GameId::new("fixture.hooks").unwrap();
    let hooks = Arc::new(AtomicU32::new(0));
    let adapter: Arc<dyn ActiveAdapter> = Arc::new(FakeAdapter {
      identity: BuildIdentity {
        game_id: id.clone(),
        version: String::from("1"),
        fingerprint: String::from("fixture")
      },
      deactivations: Arc::new(AtomicU32::new(0)),
      hooks: hooks.clone()
    });
    let registry = AdapterRegistry::new(HashMap::new(), None);
    registry.register_factories(vec![Arc::new(FakeFactory { id, adapter })]);
    let services = AdapterServices::new(CommonServices::new(), Arc::new(NoopSession), Arc::new(NoopUi));
    registry.select(
      &ProcessObservation {
        executable_name: String::from("fixture.exe"),
        architecture: String::from("amd64"),
        fingerprint: None,
        version_hint: None
      },
      &services
    );
    assert_eq!(registry.state.lock().unwrap().capability_revision, 0);
    assert_eq!(registry.install_selected_hooks_inner(), Ok(()));
    assert_eq!(registry.install_selected_hooks_inner(), Ok(()));
    assert_eq!(hooks.load(Ordering::Relaxed), 1);
  }
}
