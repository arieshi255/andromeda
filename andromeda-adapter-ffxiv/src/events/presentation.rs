//! One genuine game-specific source for the generic interception service.
use crate::native_runtime::FfxivNativeRuntime;
use andromeda_abi::{AN_STATUS_FAULT, AnStatus};
use andromeda_common::{
  interception::InterceptionService,
  services::{HookAccess, HookGroup, InstalledHook, MinHookBackend, PublishError, install_binding}
};
use andromeda_ffxiv_api::{
  interception::CLASS_CHANGE_PRESENTATION,
  native::{
    binding_metadata::Binding_1f8ee159737b as ClassChangeBinding, client::ui::UIModuleInterface,
    hook_bindings::client::ui::ui_module_interface::show_text_class_change_1f8ee15973Fn as ClassChangeFn,
    support::NativeProvider
  }
};
use std::sync::{Arc, OnceLock};

struct Handler {
  access: HookAccess<ClassChangeFn>,
  service: Arc<InterceptionService>,
  runtime: Arc<FfxivNativeRuntime<'static>>
}
static CLASS_CHANGE: OnceLock<Arc<Handler>> = OnceLock::new();
pub(super) struct Presentation {
  runtime: Arc<FfxivNativeRuntime<'static>>,
  service: Arc<InterceptionService>,
  group: HookGroup,
  installed: OnceLock<InstalledHook<ClassChangeFn>>
}
impl Presentation {
  pub fn new(
    runtime: Arc<FfxivNativeRuntime<'static>>,
    service: Arc<InterceptionService>
  ) -> Result<Arc<Self>, AnStatus> {
    Ok(Arc::new(Self {
      runtime,
      service,
      group: HookGroup::new().map_err(|_| AN_STATUS_FAULT)?,
      installed: OnceLock::new()
    }))
  }
  pub unsafe fn install(self: &Arc<Self>, receiver: *mut UIModuleInterface) -> Result<(), String> {
    if self.installed.get().is_some() {
      return Ok(());
    }
    let context = self.runtime.context().map_err(|e| format!("{e:?}"))?;
    let prepared = context
      .prepare_hook::<ClassChangeBinding>(Some(receiver as u64))
      .map_err(|e| format!("{e:?}"))?;
    let installed = unsafe {
      install_binding::<ClassChangeBinding, _, _, _, _>(
        &self.group,
        &prepared,
        &context,
        self.runtime.module().clone(),
        Arc::new(MinHookBackend::<ClassChangeFn>::new()),
        self.clone(),
        detour,
        |access| {
          Arc::new(Handler {
            access,
            service: self.service.clone(),
            runtime: self.runtime.clone()
          })
        },
        |handler| CLASS_CHANGE.set(handler).map_err(|_| PublishError)
      )
    }
    .map_err(|e| format!("{e:?}"))?;
    self
      .installed
      .set(installed)
      .map_err(|_| "presentation hook already retained".to_string())?;
    if self.group.is_cancelled() {
      self.deactivate();
    }
    Ok(())
  }
  pub fn deactivate(&self) {
    self.group.cancel();
    if let Some(hook) = self.installed.get() {
      let _ = hook.teardown();
    }
  }
}
unsafe extern "win64" fn detour(this: *mut UIModuleInterface, class_job_id: u32) {
  let Some(handler) = CLASS_CHANGE.get() else {
    return;
  };
  let Some(lease) = handler.access.enter() else {
    return;
  };
  let original = lease.original();
  if !lease.policy_allowed() {
    unsafe { original(this, class_job_id) };
    return;
  }
  // Hook/trampoline retention is not execution authorization. Recheck the
  // selected runtime and provider admission on this native callback, even if
  // no framework tick has yet observed runtime revocation and closed the owner.
  let Ok(context) = handler.runtime.context() else {
    unsafe { original(this, class_job_id) };
    return;
  };
  let Ok(_admission) = context.provider().acquire_admission() else {
    unsafe { original(this, class_job_id) };
    return;
  };
  let mut bytes = class_job_id.to_le_bytes();
  unsafe {
    handler
      .service
      .invoke(CLASS_CHANGE_PRESENTATION, &mut bytes, |payload| {
        let job = u32::from_le_bytes(payload.try_into().expect("fixed presentation payload"));
        original(this, job);
      })
  };
}
