//! FFXIV adapter composition.
//!
//! The adapter owns the exact-build native runtime. Generated FFXIV API types
//! remain the native surface; this module only composes identity and the
//! selective chat hook.

use andromeda_abi::AN_STATUS_NOT_READY;
use andromeda_common::adapters::{
  ActiveAdapter, AdapterFactory, AdapterServices, BuildIdentity, GameId, GameRequirement, InterfacePublication,
  ProbeResult, ProcessObservation, UiRequestSink
};
use andromeda_common::commands::CommandService;
use andromeda_common::services::HookGroup;
#[cfg(test)]
use andromeda_common::services::{CommonServices, RetainedModuleHandle};
use andromeda_native::support::Admission;
use std::sync::{
  Arc, Mutex,
  atomic::{AtomicBool, Ordering}
};
#[cfg(test)]
use std::sync::{OnceLock, Weak};

use crate::{
  chat, native_interface_owner,
  native_runtime::FfxivNativeRuntime,
  registry::{
    FFXIV_EXE, GameRegistry, HookDiagnosticReason, hook_diagnostic_context, read_game_version, report_hook_failure
  }
};
use andromeda_common::native_api::NativeInterfaceOwner;

pub(crate) const GAME_API_SESSION_ID: u64 = u64::MAX;

struct FfxivAdapter {
  identity: BuildIdentity,
  registry: Mutex<GameRegistry>,
  runtime: Arc<FfxivNativeRuntime<'static>>,
  native_owner: Arc<NativeInterfaceOwner>,
  events: Arc<crate::events::Producer>,
  client_state: Arc<crate::events::delivery::Service>,
  condition: Arc<crate::events::condition_delivery::Service>,
  framework: Arc<andromeda_common::framework::FrameworkService>,
  interception: Arc<andromeda_common::interception::InterceptionService>,
  lifecycle: Arc<andromeda_common::object_lifecycle::ObjectLifecycleService>,
  commands: Arc<CommandService>,
  event_services: Arc<andromeda_common::adapters::EventDrainGroup>,
  chat_group: HookGroup,
  active: Arc<AtomicBool>,
  ui: Arc<dyn UiRequestSink>
}

impl FfxivAdapter {
  fn new(
    registry: GameRegistry,
    runtime: Arc<FfxivNativeRuntime<'static>>,
    services: &AdapterServices
  ) -> Result<Arc<Self>, andromeda_abi::AnStatus> {
    let observed = registry.observed_identity().cloned().ok_or(AN_STATUS_NOT_READY)?;
    let identity = BuildIdentity {
      game_id: GameId::new("game.ffxiv").map_err(|_| andromeda_abi::AN_STATUS_FAULT)?,
      version: observed.version,
      fingerprint: observed.sha256.iter().map(|byte| format!("{byte:02x}")).collect()
    };
    let chat_group = HookGroup::new().map_err(|_| andromeda_abi::AN_STATUS_FAULT)?;
    let native_owner = native_interface_owner(Arc::clone(&runtime), services.memory.clone(), services.sessions.clone())
      .map_err(|_| andromeda_abi::AN_STATUS_FAULT)?;
    let events = crate::events::Producer::new(Arc::clone(&runtime))?;
    let client_state = crate::events::delivery::Service::new(
      Arc::clone(&events.stream),
      events.callbacks.clone(),
      services.sessions.clone()
    )?;
    let condition = crate::events::condition_delivery::Service::new(
      Arc::clone(&events.condition_stream),
      events.callbacks.clone(),
      services.sessions.clone()
    )?;
    let framework =
      andromeda_common::framework::FrameworkService::new(events.callbacks.clone(), services.sessions.clone())?;
    events.attach_framework(framework.clone())?;
    let interception = andromeda_common::interception::InterceptionService::new(
      &[andromeda_common::interception::InterceptionOperation {
        id: andromeda_ffxiv_api::interception::CLASS_CHANGE_PRESENTATION,
        payload_size: 4,
        capabilities: andromeda_abi::interception::MUTATE_PRE | andromeda_abi::interception::CAN_SUPPRESS
      }],
      events.callbacks.clone(),
      services.sessions.clone()
    )?;
    events.attach_interception(interception.clone())?;
    let lifecycle = andromeda_common::object_lifecycle::ObjectLifecycleService::new(
      &crate::events::lifecycle::OPERATIONS,
      events.callbacks.clone(),
      services.sessions.clone()
    )?;
    events.attach_lifecycle(lifecycle.clone())?;
    let commands = CommandService::new(Admission::new(), services.sessions.clone())?;
    let event_services = Arc::new(andromeda_common::adapters::EventDrainGroup::new(vec![
      commands.clone(),
      client_state.clone(),
      condition.clone(),
      framework.clone(),
      interception.clone(),
      lifecycle.clone(),
    ]));
    let adapter = Arc::new(Self {
      identity,
      registry: Mutex::new(registry),
      runtime,
      native_owner,
      events,
      client_state,
      condition,
      framework,
      interception,
      lifecycle,
      commands: commands.clone(),
      event_services,
      chat_group,
      active: Arc::new(AtomicBool::new(true)),
      ui: services.ui.clone()
    });
    #[cfg(test)]
    record_test_runtime(&adapter.runtime);
    #[cfg(test)]
    record_test_chat_group(&adapter.chat_group);
    Ok(adapter)
  }
}

impl ActiveAdapter for FfxivAdapter {
  fn identity(&self) -> &BuildIdentity {
    &self.identity
  }

  fn matches_requirement(&self, requirement: &GameRequirement) -> bool {
    requirement
      .game_id
      .as_ref()
      .is_none_or(|id| id == &self.identity.game_id) &&
      requirement
        .version
        .as_ref()
        .is_none_or(|version| version == &self.identity.version) &&
      requirement
        .fingerprint
        .as_ref()
        .is_none_or(|fingerprint| fingerprint == &self.identity.fingerprint)
  }

  fn interfaces(&self) -> Vec<InterfacePublication> {
    vec![
      self.native_owner.publication("game.ffxiv.native", 1),
      InterfacePublication {
        namespace: andromeda_ffxiv_api::client_state::CLIENT_STATE_NAMESPACE.to_owned(),
        major: 1,
        provider: self.client_state.clone()
      },
      InterfacePublication {
        namespace: andromeda_abi::framework::FRAMEWORK_NAMESPACE.to_owned(),
        major: 1,
        provider: self.framework.clone()
      },
      InterfacePublication {
        namespace: andromeda_abi::interception::INTERCEPTION_NAMESPACE.to_owned(),
        major: 1,
        provider: self.interception.clone()
      },
      InterfacePublication {
        namespace: andromeda_abi::object_lifecycle::OBJECT_LIFECYCLE_NAMESPACE.into(),
        major: 1,
        provider: self.lifecycle.clone()
      },
      self.commands.interface_publication(),
      InterfacePublication {
        namespace: andromeda_ffxiv_api::condition::CONDITION_NAMESPACE.to_owned(),
        major: 1,
        provider: self.condition.clone()
      },
    ]
  }

  fn event_drain(&self) -> Option<andromeda_common::adapters::SharedEventDrain> {
    Some(self.event_services.clone())
  }

  fn deactivate(&self) {
    self.events.deactivate();
    self.chat_group.cancel();
    self.active.store(false, Ordering::Release);
    // Retire the published C owner before closing the factory runtime. Both
    // gates are non-blocking; admitted calls retain their endpoint/runtime
    // arcs until they return.
    self.native_owner.deactivate();
    let _ = self.runtime.deactivate();
    chat::deactivate_chat_hooks();
  }

  fn install_hooks(&self) -> Result<(), andromeda_abi::AnStatus> {
    if !self.active.load(Ordering::Acquire) || !self.runtime.is_active() {
      return Err(AN_STATUS_NOT_READY);
    }
    // Snapshot the target while holding the registry mutex, then perform all
    // native work after the guard is dropped. The runtime owns the same
    // retained generation and is checked again at this hook boundary.
    let target = self
      .registry
      .lock()
      .map_err(|_| {
        report_hook_failure(
          "registry_lock_or_target",
          hook_diagnostic_context(&self.runtime, None),
          HookDiagnosticReason::Status(AN_STATUS_NOT_READY)
        )
      })?
      .verified_chat_target(Arc::clone(&self.runtime))
      .map_err(|status| {
        report_hook_failure(
          "registry_verified_target",
          hook_diagnostic_context(&self.runtime, None),
          HookDiagnosticReason::Status(status)
        )
      })?;
    if target.generation() != self.runtime.module().generation() ||
      target.base() != self.runtime.module().metadata().base
    {
      report_hook_failure(
        "target_generation_or_base",
        hook_diagnostic_context(&self.runtime, Some(target.address())),
        HookDiagnosticReason::TargetMetadataMismatch
      );
      return Err(AN_STATUS_NOT_READY);
    }
    target.revalidate()?;
    chat::try_install_verified_chat_hook(
      Ok(target),
      self.ui.clone(),
      self.commands.clone(),
      self.chat_group.clone()
    )
    .map(|_| ())
    .map_err(|_| andromeda_abi::AN_STATUS_FAULT)?;
    self.events.start()
  }
}

pub(crate) struct FfxivFactory {
  id: GameId,
  catalog: &'static [crate::profiles::BuildProfile],
  #[cfg(test)]
  module_locator: Option<
    Arc<
      dyn Fn(&CommonServices, u64) -> Result<(andromeda_abi::AnModuleV1, RetainedModuleHandle), andromeda_abi::AnStatus>
        + Send
        + Sync
    >
  >
}

impl AdapterFactory for FfxivFactory {
  fn id(&self) -> &GameId {
    &self.id
  }

  fn prepare(&self, observation: &ProcessObservation, services: &AdapterServices) -> ProbeResult {
    self.prepare_with_version_reader(observation, services, read_game_version)
  }
}

impl FfxivFactory {
  pub(crate) fn prepare_with_version_reader<F>(
    &self,
    observation: &ProcessObservation,
    services: &AdapterServices,
    version_reader: F
  ) -> ProbeResult
  where
    F: FnOnce() -> Option<String>
  {
    if !observation.executable_name.eq_ignore_ascii_case(FFXIV_EXE) {
      return ProbeResult::Unsupported;
    }
    if observation.architecture != "amd64" {
      return ProbeResult::Failed {
        diagnostic: format!("FFXIV adapter rejected architecture {}", observation.architecture)
      };
    }
    let Some(version) = version_reader() else {
      return ProbeResult::Candidate {
        diagnostic: String::from("FFXIV adapter version file was unavailable")
      };
    };
    let registry = match self.prepare_registry(services, &version) {
      Ok(registry) => registry,
      Err(status) => {
        return ProbeResult::Candidate {
          diagnostic: format!("FFXIV adapter unavailable during reviewed catalog selection: status {status}")
        };
      }
    };
    let Some(profile) = registry.selected_profile() else {
      return ProbeResult::Candidate {
        diagnostic: String::from("FFXIV adapter selected no reviewed profile")
      };
    };
    let Some(module) = registry.module().cloned() else {
      return ProbeResult::Candidate {
        diagnostic: String::from("FFXIV adapter selected no retained module lease")
      };
    };
    let Some(fingerprint) = registry.fingerprint() else {
      return ProbeResult::Candidate {
        diagnostic: String::from("FFXIV adapter selected no module fingerprint")
      };
    };
    #[cfg(test)]
    let authorization = match FfxivNativeRuntime::select_test_catalog(self.catalog, &fingerprint) {
      Ok(capability) => capability,
      Err(error) => {
        return ProbeResult::Candidate {
          diagnostic: format!("FFXIV adapter rejected test catalog profile: {error:?}")
        };
      }
    };
    #[cfg(not(test))]
    let authorization = match FfxivNativeRuntime::select_reviewed(&fingerprint) {
      Ok(capability) => capability,
      Err(error) => {
        return ProbeResult::Candidate {
          diagnostic: format!("FFXIV adapter rejected reviewed profile: {error:?}")
        };
      }
    };
    let runtime = match FfxivNativeRuntime::new(
      services.memory.clone(),
      GAME_API_SESSION_ID,
      module,
      &fingerprint,
      authorization
    ) {
      Ok(runtime) => Arc::new(runtime),
      Err(error) => {
        return ProbeResult::Candidate {
          diagnostic: format!(
            "FFXIV native runtime construction failed for {}: {error:?}",
            profile.fingerprint.target.module
          )
        };
      }
    };
    match FfxivAdapter::new(registry, runtime, services) {
      Ok(adapter) => ProbeResult::Verified(adapter),
      Err(status) => ProbeResult::Failed {
        diagnostic: format!("FFXIV adapter identity construction failed with status {status}")
      }
    }
  }

  fn prepare_registry(
    &self,
    services: &AdapterServices,
    version: &str
  ) -> Result<GameRegistry, andromeda_abi::AnStatus> {
    #[cfg(test)]
    {
      return GameRegistry::from_services_with_locator(
        services.memory.clone(),
        GAME_API_SESSION_ID,
        version,
        self.catalog,
        self.module_locator.as_deref()
      );
    }
    #[cfg(not(test))]
    {
      GameRegistry::from_services_with_catalog(services.memory.clone(), GAME_API_SESSION_ID, version, self.catalog)
    }
  }
}

pub fn factory() -> Arc<dyn AdapterFactory> {
  Arc::new(FfxivFactory {
    id: GameId::new("game.ffxiv").expect("static FFXIV adapter ID"),
    catalog: crate::profiles::reviewed_production_profiles(),
    #[cfg(test)]
    module_locator: None
  })
}

#[cfg(test)]
pub(crate) fn factory_with_test_catalog(
  catalog: &'static [crate::profiles::BuildProfile],
  module_locator: Option<
    Arc<
      dyn Fn(&CommonServices, u64) -> Result<(andromeda_abi::AnModuleV1, RetainedModuleHandle), andromeda_abi::AnStatus>
        + Send
        + Sync
    >
  >
) -> Arc<FfxivFactory> {
  Arc::new(FfxivFactory {
    id: GameId::new("game.ffxiv").expect("static FFXIV adapter ID"),
    catalog,
    module_locator
  })
}

#[cfg(test)]
static TEST_RUNTIME: OnceLock<Mutex<Weak<FfxivNativeRuntime<'static>>>> = OnceLock::new();
#[cfg(test)]
static TEST_CHAT_GROUP: OnceLock<Mutex<Option<HookGroup>>> = OnceLock::new();

#[cfg(test)]
fn record_test_runtime(runtime: &Arc<FfxivNativeRuntime<'static>>) {
  let slot = TEST_RUNTIME.get_or_init(|| Mutex::new(Weak::new()));
  *slot.lock().expect("test runtime slot") = Arc::downgrade(runtime);
}

#[cfg(test)]
fn record_test_chat_group(group: &HookGroup) {
  let slot = TEST_CHAT_GROUP.get_or_init(|| Mutex::new(None));
  *slot.lock().expect("test chat group slot") = Some(group.clone());
}

/// Return the runtime owned by the adapter most recently constructed by the
/// real factory. This test-only witness deliberately upgrades the weak link;
/// it never constructs or downcasts a replacement runtime.
#[cfg(test)]
pub(crate) fn test_runtime() -> Option<Arc<FfxivNativeRuntime<'static>>> {
  TEST_RUNTIME
    .get()
    .and_then(|slot| slot.lock().ok().and_then(|runtime| runtime.upgrade()))
}

#[cfg(test)]
pub(crate) fn test_chat_group() -> Option<HookGroup> {
  TEST_CHAT_GROUP
    .get()
    .and_then(|slot| slot.lock().ok().and_then(|group| group.clone()))
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::ffi::c_void;

  struct NoopSession;
  impl andromeda_common::adapters::SessionAccess for NoopSession {
    fn validate(&self, _: *mut c_void) -> Result<u64, andromeda_abi::AnStatus> {
      Ok(1)
    }
  }
  struct NoopUi;
  impl UiRequestSink for NoopUi {
    fn request(&self, _: andromeda_common::adapters::UiRequest) {}
  }

  #[test]
  fn unknown_executable_is_rejected_before_version_access() {
    let services = AdapterServices::new(CommonServices::new(), Arc::new(NoopSession), Arc::new(NoopUi));
    let factory = FfxivFactory {
      id: GameId::new("game.ffxiv").unwrap(),
      catalog: crate::profiles::reviewed_production_profiles(),
      module_locator: None
    };
    let reads = std::sync::atomic::AtomicUsize::new(0);
    let observation = ProcessObservation {
      executable_name: String::from("unknown.exe"),
      architecture: String::from("amd64"),
      fingerprint: None,
      version_hint: None
    };
    assert!(matches!(
      factory.prepare_with_version_reader(&observation, &services, || {
        reads.fetch_add(1, Ordering::AcqRel);
        Some(String::from("unused"))
      }),
      ProbeResult::Unsupported
    ));
    assert_eq!(reads.load(Ordering::Acquire), 0);
  }
}
