//! Optional FFXIV native ingress. No plugin callbacks or native pointers in events.
pub(crate) mod delivery;
mod dispatch;
#[cfg(all(test, target_arch = "x86_64", target_os = "windows"))]
mod example_fixture;
#[cfg(all(test, target_arch = "x86_64", target_os = "windows"))]
mod integration_tests;
mod native;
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
  atomic::{AtomicBool, AtomicU8, Ordering}
};

/// Internal execution profile only. The frozen catalog and C table stay 2,831.
pub(crate) fn binding_profile() -> &'static BindingProfile {
  static PROFILE: LazyLock<BindingProfile> = LazyLock::new(|| {
    let mut entries = binding_metadata::PINNED_PROFILE_ENTRIES.to_vec();
    entries.extend_from_slice(EVENT_ENTRIES);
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

pub(crate) struct Producer {
  runtime: Arc<FfxivNativeRuntime<'static>>,
  pub stream: Arc<stream::Stream>,
  pub callbacks: andromeda_native::support::Admission,
  active: AtomicBool,
  started: AtomicBool,
  setup: AtomicU8,
  tick_group: HookGroup,
  logout_group: HookGroup,
  tick_hook: OnceLock<InstalledHook<FrameworkTickFn>>,
  logout_hook: OnceLock<InstalledHook<LogoutFn>>
}

impl Producer {
  pub fn new(runtime: Arc<FfxivNativeRuntime<'static>>) -> Result<Arc<Self>, AnStatus> {
    Ok(Arc::new(Self {
      runtime,
      stream: Arc::new(stream::Stream::new()),
      callbacks: andromeda_native::support::Admission::new(),
      active: AtomicBool::new(true),
      started: AtomicBool::new(false),
      setup: AtomicU8::new(0),
      tick_group: HookGroup::new().map_err(|_| AN_STATUS_FAULT)?,
      logout_group: HookGroup::new().map_err(|_| AN_STATUS_FAULT)?,
      tick_hook: OnceLock::new(),
      logout_hook: OnceLock::new()
    }))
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
    if self
      .setup
      .compare_exchange(0, 1, Ordering::AcqRel, Ordering::Acquire)
      .is_ok()
    {
      let epoch = self.stream.epoch();
      match unsafe { native::lobby(this, &context) } {
        Ok(Some(lobby)) => {
          let result = (|| {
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
            log::warn!("FFXIV logout setup failed: {error}");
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
    let Some(epoch) = self.stream.epoch() else { return };
    match unsafe { native::login_sample(&context) } {
      Ok(Some((conditions, local))) => self.stream.sample(epoch, conditions, local),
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
  }

  pub fn deactivate(&self) {
    self.active.store(false, Ordering::Release);
    self.callbacks.close();
    self.stream.close();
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
