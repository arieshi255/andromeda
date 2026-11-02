//! Optional FFXIV native ingress. No plugin callbacks or native pointers in events.
#[cfg(all(test, target_arch = "x86_64", target_os = "windows"))]
mod addon_fixture;
mod addon_initialization;
mod addon_routes;
#[cfg(all(test, target_arch = "x86_64", target_os = "windows"))]
mod agent_fixture;
mod agent_routes;
pub(crate) mod condition_delivery;
pub(crate) mod condition_stream;
pub(crate) mod delivery;
mod dispatch;
#[cfg(all(test, target_arch = "x86_64", target_os = "windows"))]
mod example_fixture;
#[cfg(all(test, target_arch = "x86_64", target_os = "windows"))]
mod idle_fixture;
#[cfg(all(test, target_arch = "x86_64", target_os = "windows"))]
mod integration_tests;
#[cfg(all(test, target_arch = "x86_64", target_os = "windows"))]
mod interception_fixture;
pub(crate) mod lifecycle;
#[cfg(all(test, target_arch = "x86_64", target_os = "windows"))]
mod lifecycle_binding_fixture;
#[cfg(all(test, target_arch = "x86_64", target_os = "windows"))]
mod lifecycle_fixture;
pub(crate) mod native;
mod presentation;
pub(crate) mod stream;

use crate::native_runtime::FfxivNativeRuntime;
use andromeda_abi::{AN_STATUS_FAULT, AnStatus};
use andromeda_common::services::{HookAccess, HookGroup, InstalledHook, MinHookBackend, PublishError, install_binding};
use andromeda_ffxiv_api::native::{
  application::network::{LogoutCallbackInterface, logout_callback_interface_members::LogoutParams},
  binding_metadata::{self, Binding_aaf5ef350894 as LogoutBinding, Binding_c55cdb79d3f0, Binding_d5f3462815a7},
  client::system::framework::Framework,
  event_bindings::{
    AgentByIdBinding, FrameworkInstanceBinding, FrameworkTickBinding, FrameworkTickFn, metadata::EVENT_ENTRIES
  },
  hook_bindings::application::network::logout_callback_interface::on_logout_aaf5ef3508Fn as LogoutFn,
  support::{Binding, BindingProfile, NativeProvider}
};
use std::sync::{
  Arc, LazyLock, OnceLock,
  atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering}
};

static NEXT_CONDITION_OWNER: AtomicU64 = AtomicU64::new(1);

/// Internal execution profile only. The frozen canonical catalog and C table
/// stay 2,831. The accepted f4f PrintMessage candidate is a separately
/// provenanced execution supplement; it does not relabel or alter canonical
/// f155 provenance or the canonical binding count.
pub(crate) fn binding_profile() -> &'static BindingProfile {
  static PROFILE: LazyLock<BindingProfile> = LazyLock::new(|| {
    let mut entries = binding_metadata::PINNED_PROFILE_ENTRIES.to_vec();
    entries.extend_from_slice(EVENT_ENTRIES);
    entries.extend_from_slice(andromeda_ffxiv_api::native::lifecycle_bindings::metadata::LIFECYCLE_ENTRIES);
    entries.extend_from_slice(andromeda_ffxiv_api::native::addon_initialization::ADDON_INITIALIZATION_ENTRIES);
    // User-approved authoritative candidate supplement (IR f4f1...). Keep it
    // outside the generated canonical profile/catalog (IR f155...).
    entries.extend_from_slice(andromeda_ffxiv_api::native::chat_candidate::CANDIDATE_ENTRIES);
    BindingProfile::new(
      binding_metadata::PINNED_PROFILE_ID,
      Box::leak(entries.into_boxed_slice())
    )
  });
  &PROFILE
}

struct TickHandler {
  owner: Arc<Producer>,
  access: HookAccess<FrameworkTickFn>
}
struct LogoutHandler {
  owner: Arc<Producer>,
  access: HookAccess<LogoutFn>
}
static TICK: OnceLock<Arc<TickHandler>> = OnceLock::new();
static LOGOUT: OnceLock<Arc<LogoutHandler>> = OnceLock::new();

fn sample_login(stream: &stream::Stream, epoch: Option<u64>, any_condition: bool, local_player: bool) {
  let Some(epoch) = epoch else { return };
  stream.sample(epoch, any_condition, local_player);
}

pub(crate) struct Producer {
  runtime: Arc<FfxivNativeRuntime<'static>>,
  pub stream: Arc<stream::Stream>,
  pub condition_stream: Arc<condition_stream::ConditionStream>,
  pub callbacks: andromeda_native::support::Admission,
  active: AtomicBool,
  started: AtomicBool,
  setup: AtomicU8,
  tick_group: HookGroup,
  logout_group: HookGroup,
  tick_hook: OnceLock<InstalledHook<FrameworkTickFn>>,
  logout_hook: OnceLock<InstalledHook<LogoutFn>>,
  framework: OnceLock<Arc<andromeda_common::framework::FrameworkService>>,
  presence_state: OnceLock<Arc<crate::presence_state::Service>>,
  presentation: OnceLock<Arc<presentation::Presentation>>,
  lifecycle: OnceLock<Arc<lifecycle::Lifecycle>>
}

impl Producer {
  pub fn new(runtime: Arc<FfxivNativeRuntime<'static>>) -> Result<Arc<Self>, AnStatus> {
    let condition_owner = NEXT_CONDITION_OWNER
      .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |value| {
        if value == 0 { None } else { value.checked_add(1) }
      })
      .map_err(|_| AN_STATUS_FAULT)?;
    if condition_owner == 0 {
      return Err(AN_STATUS_FAULT);
    }
    Ok(Arc::new(Self {
      runtime,
      stream: Arc::new(stream::Stream::new()),
      condition_stream: Arc::new(condition_stream::ConditionStream::new(condition_owner)),
      callbacks: andromeda_native::support::Admission::new(),
      active: AtomicBool::new(true),
      started: AtomicBool::new(false),
      setup: AtomicU8::new(0),
      tick_group: HookGroup::new().map_err(|_| AN_STATUS_FAULT)?,
      logout_group: HookGroup::new().map_err(|_| AN_STATUS_FAULT)?,
      tick_hook: OnceLock::new(),
      logout_hook: OnceLock::new(),
      framework: OnceLock::new(),
      presence_state: OnceLock::new(),
      presentation: OnceLock::new(),
      lifecycle: OnceLock::new()
    }))
  }

  pub fn attach_framework(
    &self,
    framework: Arc<andromeda_common::framework::FrameworkService>
  ) -> Result<(), AnStatus> {
    if self.started.load(Ordering::Acquire) {
      return Err(AN_STATUS_FAULT);
    }
    self.framework.set(framework).map_err(|_| AN_STATUS_FAULT)
  }

  pub fn attach_presence_state(&self, presence_state: Arc<crate::presence_state::Service>) -> Result<(), AnStatus> {
    if self.started.load(Ordering::Acquire) {
      return Err(AN_STATUS_FAULT);
    }
    self.presence_state.set(presence_state).map_err(|_| AN_STATUS_FAULT)
  }

  pub fn attach_interception(
    &self,
    service: Arc<andromeda_common::interception::InterceptionService>
  ) -> Result<(), AnStatus> {
    if self.started.load(Ordering::Acquire) {
      return Err(AN_STATUS_FAULT);
    }
    self
      .presentation
      .set(presentation::Presentation::new(self.runtime.clone(), service)?)
      .map_err(|_| AN_STATUS_FAULT)
  }

  pub fn attach_lifecycle(
    &self,
    service: Arc<andromeda_common::object_lifecycle::ObjectLifecycleService>
  ) -> Result<(), AnStatus> {
    if self.started.load(Ordering::Acquire) {
      return Err(AN_STATUS_FAULT);
    }
    self
      .lifecycle
      .set(lifecycle::Lifecycle::new(self.runtime.clone(), service)?)
      .map_err(|_| AN_STATUS_FAULT)
  }

  pub fn start(self: &Arc<Self>) -> Result<(), AnStatus> {
    // Fixture profiles explicitly opt in by carrying the event bindings. Do
    // not turn an arbitrary injected test catalog into a game-native provider.
    if self
      .runtime
      .provider()
      .binding_profile()
      .ok()
      .is_none_or(|p| p.entry(FrameworkInstanceBinding::SPEC.id).is_err())
    {
      return Ok(());
    }
    if self.started.swap(true, Ordering::AcqRel) {
      return Ok(());
    }
    let owner = Arc::clone(self);
    std::thread::Builder::new()
      .name("andromeda-ffxiv-events".into())
      .spawn(move || {
        // Data-only bootstrap: never invoke UI/agent getters from this worker.
        // Resolve the first tick's cold signatures before enabling its detour.
        // Otherwise several full-image scans run synchronously on the game
        // thread (and may wait for another cold scan's shared cache lock).
        if let Err(error) = owner.warm_signatures() {
          log::warn!("FFXIV event signature bootstrap failed: {error}");
          owner.deactivate();
          return;
        }
        while owner.active.load(Ordering::Acquire) && owner.runtime.is_active() {
          match owner.install_tick() {
            Ok(true) => return,
            Ok(false) => std::thread::sleep(std::time::Duration::from_millis(50)),
            Err(error) => {
              log::warn!("FFXIV event bootstrap failed: {error}");
              owner.deactivate();
              return;
            }
          }
        }
      })
      .map_err(|_| {
        self.deactivate();
        AN_STATUS_FAULT
      })?;
    Ok(())
  }

  fn warm_signatures(&self) -> Result<(), String> {
    let context = self.runtime.context().map_err(|e| format!("{e:?}"))?;
    // Direct hook preparation resolves code without a receiver or a game call.
    // Static preparation reads data only; these prepared values are dropped
    // here. Actual ticks reacquire/revalidate all native pointers and targets.
    context
      .prepare_hook::<AgentByIdBinding>(None)
      .map_err(|e| format!("{e:?}"))?;
    context
      .prepare_data::<Binding_c55cdb79d3f0>()
      .map_err(|e| format!("{e:?}"))?;
    context
      .prepare_data::<Binding_d5f3462815a7>()
      .map_err(|e| format!("{e:?}"))?;
    if let Some(lifecycle) = self.lifecycle.get() {
      lifecycle.install_initialization()?;
    }
    Ok(())
  }

  fn install_tick(self: &Arc<Self>) -> Result<bool, String> {
    let context = self.runtime.context().map_err(|e| format!("{e:?}"))?;
    let Some(framework) = (unsafe { Framework::instance_5798e28e92(&context) }).map_err(|e| format!("{e:?}"))? else {
      return Ok(false);
    };
    let prepared = context
      .prepare_hook::<FrameworkTickBinding>(Some(framework.address()))
      .map_err(|e| format!("{e:?}"))?;
    let installed = unsafe {
      install_binding::<FrameworkTickBinding, _, _, _, _>(
        &self.tick_group,
        &prepared,
        &context,
        self.runtime.module().clone(),
        Arc::new(MinHookBackend::<FrameworkTickFn>::new()),
        Arc::clone(self),
        tick_detour,
        |access| {
          Arc::new(TickHandler {
            owner: Arc::clone(self),
            access
          })
        },
        |handler| TICK.set(handler).map_err(|_| PublishError)
      )
    }
    .map_err(|e| format!("{e:?}"))?;
    self
      .tick_hook
      .set(installed)
      .map_err(|_| "tick hook already retained".to_owned())?;
    if !self.active.load(Ordering::Acquire) {
      self.deactivate();
    }
    Ok(true)
  }

  unsafe fn framework_tick(self: &Arc<Self>, this: *mut Framework) {
    let Ok(context) = self.runtime.context() else {
      self.deactivate();
      return;
    };
    // Capture the client-state epoch before any native reads. A logout callback
    // may run between the condition and local-player samples; the captured
    // epoch then rejects the stale login attempt in Stream::sample.
    let sample_epoch = self.stream.epoch();
    let condition_flags = match unsafe { native::condition_sample(&context) } {
      Ok(Some(flags)) => {
        if !self.condition_stream.observe_complete(flags.into()) {
          self.deactivate();
          return;
        }
        Some(flags)
      }
      Ok(None) => {
        if !self.condition_stream.observe_missing() {
          self.deactivate();
          return;
        }
        None
      }
      Err(_) => {
        self.deactivate();
        return;
      }
    };
    let already_setup = self.setup.load(Ordering::Acquire) == 2;
    if self
      .setup
      .compare_exchange(0, 1, Ordering::AcqRel, Ordering::Acquire)
      .is_ok()
    {
      let epoch = self.stream.epoch();
      match unsafe { native::lobby(this, &context) } {
        Ok(Some(lobby)) => {
          let result = (|| {
            if let Some(lifecycle) = self.lifecycle.get() {
              unsafe { lifecycle.install(lobby.ui, lobby.agents) }?;
            }
            if let Some(presentation) = self.presentation.get() {
              unsafe { presentation.install(lobby.ui) }?;
            }
            let prepared = context
              .prepare_hook::<LogoutBinding>(Some(lobby.logout as u64))
              .map_err(|e| format!("{e:?}"))?;
            let installed = unsafe {
              install_binding::<LogoutBinding, _, _, _, _>(
                &self.logout_group,
                &prepared,
                &context,
                self.runtime.module().clone(),
                Arc::new(MinHookBackend::<LogoutFn>::new()),
                Arc::clone(self),
                logout_detour,
                |access| {
                  Arc::new(LogoutHandler {
                    owner: Arc::clone(self),
                    access
                  })
                },
                |handler| LOGOUT.set(handler).map_err(|_| PublishError)
              )
            }
            .map_err(|e| format!("{e:?}"))?;
            self
              .logout_hook
              .set(installed)
              .map_err(|_| "logout hook already retained".to_owned())?;
            Ok::<(), String>(())
          })();
          if let Err(error) = result {
            log::warn!("FFXIV event hook setup failed: {error}");
            self.deactivate();
            return;
          }
          if !self.active.load(Ordering::Acquire) {
            self.deactivate();
            return;
          }
          if let Some(epoch) = epoch {
            self.stream.baseline(epoch, lobby.logged_in);
          }
          self.setup.store(2, Ordering::Release);
        }
        Ok(None) => self.setup.store(0, Ordering::Release),
        Err(error) => {
          log::warn!("FFXIV lobby acquisition failed: {error:?}");
          self.deactivate();
          return;
        }
      }
    }
    if self.setup.load(Ordering::Acquire) != 2 {
      return;
    }
    if already_setup {
      if let Some(lifecycle) = self.lifecycle.get() {
        if let Err(error) = unsafe { lifecycle.on_tick(this) } {
          log::warn!("FFXIV agent route refresh failed: {error}");
          self.deactivate();
          return;
        }
      }
    }
    let Some(condition_flags) = condition_flags else {
      if let (Some(presence), Some(epoch)) = (self.presence_state.get(), sample_epoch) {
        presence.clear_sample(epoch);
      }
      return;
    };
    if let Some(presence) = self.presence_state.get() {
      // Fence the native read window against logout. The final epoch and
      // admission check in Service::sample prevents a stale callback from
      // resurrecting a logged-out character.
      if let Some(sample_epoch) = sample_epoch {
        if presence.begin_sample(sample_epoch) {
          match unsafe { native::lobby(this, &context) } {
            Ok(Some(lobby)) => match unsafe { native::presence_sample(&context, &lobby, condition_flags) } {
              Ok(Some(sample)) if context.ensure_live().is_ok() => presence.sample(sample_epoch, sample),
              _ => presence.clear_sample(sample_epoch)
            },
            _ => {
              // Missing optional native projections make this sample unknown;
              // they do not tear down unrelated event routes.
              presence.clear_sample(sample_epoch);
            }
          }
        }
      }
    }
    match unsafe { native::local_player_sample(&context) } {
      Ok(Some(local)) => sample_login(
        &self.stream,
        sample_epoch,
        condition_flags.into_iter().any(|flag| flag != 0),
        local
      ),
      Ok(None) => {}
      Err(_) => self.deactivate()
    }
  }

  unsafe fn on_logout(&self, parameters: *mut LogoutParams) {
    let Ok(context) = self.runtime.context() else {
      self.deactivate();
      return;
    };
    let Ok(_admission) = context.provider().acquire_admission() else {
      self.deactivate();
      return;
    };
    let copied = if parameters.is_null() {
      None
    } else {
      let mut bytes = [0; 8];
      self
        .runtime
        .provider()
        .read_exact(parameters as u64, &mut bytes)
        .ok()
        .map(|_| {
          (
            i32::from_le_bytes(bytes[..4].try_into().unwrap()),
            i32::from_le_bytes(bytes[4..].try_into().unwrap())
          )
        })
    };
    self.stream.logout(copied);
    if let Some(presence) = self.presence_state.get() {
      presence.logout();
    }
  }

  pub fn deactivate(&self) {
    self.active.store(false, Ordering::Release);
    self.callbacks.close();
    self.stream.close();
    self.condition_stream.close();
    if let Some(presence) = self.presence_state.get() {
      presence.deactivate();
    }
    if let Some(lifecycle) = self.lifecycle.get() {
      lifecycle.deactivate();
    }
    if let Some(presentation) = self.presentation.get() {
      presentation.deactivate();
    }
    self.tick_group.cancel();
    self.logout_group.cancel();
    if let Some(hook) = self.logout_hook.get() {
      let _ = hook.teardown();
    }
    if let Some(hook) = self.tick_hook.get() {
      let _ = hook.teardown();
    }
  }
}

unsafe extern "win64" fn tick_detour(this: *mut Framework) -> u8 {
  let Some(handler) = TICK.get() else { return 0 };
  let Some(lease) = handler.access.enter() else { return 0 };
  unsafe {
    dispatch::tick(
      lease.original(),
      this,
      lease.policy_allowed() && handler.owner.active.load(Ordering::Acquire),
      || {
        handler.owner.framework_tick(this);
        if let Some(framework) = handler.owner.framework.get() {
          // The real native Tick caller supplies affinity. This does not depend
          // on login/lobby readiness and never runs on the bootstrap worker.
          let _ = framework.tick();
        }
      }
    )
  }
}

unsafe extern "win64" fn logout_detour(this: *mut LogoutCallbackInterface, parameters: *mut LogoutParams) {
  let Some(handler) = LOGOUT.get() else { return };
  let Some(lease) = handler.access.enter() else { return };
  unsafe {
    dispatch::logout(
      lease.original(),
      this,
      parameters,
      lease.policy_allowed() && handler.owner.active.load(Ordering::Acquire),
      || {
        handler.owner.on_logout(parameters);
      }
    )
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn approved_candidate_is_admitted_only_to_execution_supplement() {
    let exact = crate::profiles::ffxiv_identity(crate::profiles::REVIEWED_IMAGE_SHA256);
    let selected = crate::profiles::select_profile(crate::profiles::reviewed_production_profiles(), &exact)
      .expect("the reviewed exact fingerprint must select the accepted profile");
    assert!(selected.selectable);
    assert!(!selected.test_only);

    let wrong = crate::profiles::ffxiv_identity([0xa5; 32]);
    assert!(crate::profiles::select_profile(crate::profiles::reviewed_production_profiles(), &wrong).is_err());

    let canonical = &andromeda_ffxiv_api::native::binding_metadata::PINNED_BINDING_PROFILE;
    let candidate_id = andromeda_ffxiv_api::native::chat_candidate::ID_bbac454dc957;
    assert!(
      canonical.entry(candidate_id).is_err(),
      "canonical profile remains candidate-free"
    );
    assert_eq!(
      andromeda_ffxiv_api::native::binding_metadata::PINNED_PROFILE_ENTRIES.len(),
      andromeda_ffxiv_api::native::bindings::FROZEN_BINDING_COUNT
    );

    let execution_entry = binding_profile()
      .entry(candidate_id)
      .expect("approved execution supplement entry");
    assert!(execution_entry.compatible_with(&andromeda_ffxiv_api::native::chat_candidate::SPEC_bbac454dc957));
    assert!(binding_profile().validate().is_ok());
  }

  #[test]
  fn login_sample_epoch_fence_rejects_forced_logout_gap() {
    let normal = stream::Stream::new();
    normal.baseline(0, false);
    sample_login(&normal, normal.epoch(), true, true);
    assert_eq!(normal.snapshot().state, stream::ClientState::LoggedIn);
    assert_eq!(normal.snapshot().sequence, 1);

    let fenced = stream::Stream::new();
    fenced.baseline(0, false);
    let captured_epoch = fenced.epoch();
    fenced.logout(None);
    sample_login(&fenced, captured_epoch, true, true);
    assert_eq!(fenced.snapshot().state, stream::ClientState::LoggedOut);
    assert_eq!(fenced.snapshot().sequence, 1);

    // Deliberately disabling the fence by reading the post-logout epoch would
    // fabricate a second, stale login from the same Framework callback gap.
    let unfenced = stream::Stream::new();
    unfenced.baseline(0, false);
    unfenced.logout(None);
    sample_login(&unfenced, unfenced.epoch(), true, true);
    assert_eq!(unfenced.snapshot().state, stream::ClientState::LoggedIn);
    assert_eq!(unfenced.snapshot().sequence, 2);
  }
}
