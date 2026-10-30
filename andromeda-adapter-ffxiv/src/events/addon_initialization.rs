//! Enroll constructed addons before the shared native Initialize can call Setup.
use super::addon_routes::AddonRoutes;
use andromeda_common::services::{HookAccess, HookGroup, InstalledHook, MinHookBackend, PublishError, install_binding};
use andromeda_ffxiv_api::native::{
  addon_initialization::Binding_b7d2467b214c as Table, binding_metadata::Binding_b1b8f47102d5 as Initialize,
  component::gui::AtkUnitBase, hook_bindings::component::gui::atk_unit_base::initialize_b1b8f47102Fn as InitializeFn,
  support::NativeProvider
};
use std::sync::{Arc, OnceLock};
struct Handler {
  access: HookAccess<InitializeFn>,
  owner: Arc<Initialization>
}
static INITIALIZE: OnceLock<Arc<Handler>> = OnceLock::new();
pub(super) struct Initialization {
  routes: Arc<AddonRoutes>,
  group: HookGroup,
  installed: OnceLock<InstalledHook<InitializeFn>>
}
impl Initialization {
  pub fn new(routes: Arc<AddonRoutes>) -> Result<Arc<Self>, String> {
    Ok(Arc::new(Self {
      routes,
      group: HookGroup::new().map_err(|e| format!("{e:?}"))?,
      installed: OnceLock::new()
    }))
  }
  /// Data/code resolution only; no receiver or native game getter on the worker.
  pub fn install(self: &Arc<Self>) -> Result<(), String> {
    if self.installed.get().is_some() {
      return Ok(());
    }
    let c = self.routes.runtime.context().map_err(|e| format!("{e:?}"))?;
    let prepared = c
      .prepare_table_hook::<Initialize, Table>()
      .map_err(|e| format!("{e:?}"))?;
    let installed = unsafe {
      install_binding::<Initialize, _, _, _, _>(
        &self.group,
        &prepared,
        &c,
        self.routes.runtime.module().clone(),
        Arc::new(MinHookBackend::<InitializeFn>::new()),
        self.clone(),
        initialize,
        |access| {
          Arc::new(Handler {
            access,
            owner: self.clone()
          })
        },
        |handler| INITIALIZE.set(handler).map_err(|_| PublishError)
      )
    }
    .map_err(|e| format!("{e:?}"))?;
    self
      .installed
      .set(installed)
      .map_err(|_| "addon Initialize hook already retained".to_string())?;
    if self.group.is_cancelled() {
      self.deactivate();
    }
    Ok(())
  }
  pub fn deactivate(&self) {
    self.group.cancel();
    if let Some(h) = self.installed.get() {
      let _ = h.teardown();
    }
  }
}
unsafe extern "win64" fn initialize(this: *mut AtkUnitBase) {
  let Some(handler) = INITIALIZE.get() else {
    return;
  };
  let Some(lease) = handler.access.enter() else {
    return;
  };
  let original = lease.original();
  if !lease.policy_allowed() || this.is_null() || !handler.owner.routes.interested() {
    unsafe { original(this) };
    return;
  }
  let Ok(c) = handler.owner.routes.runtime.context() else {
    unsafe { original(this) };
    return;
  };
  let Ok(_admission) = c.provider().acquire_admission() else {
    unsafe { original(this) };
    return;
  };
  if let Err(error) = unsafe { handler.owner.routes.install_one(&c, this as u64) } {
    log::warn!("FFXIV addon initialization enrollment failed: {error}");
  }
  // No name/id is needed until a lifecycle operation actually runs. The native
  // original may initialize those fields before dispatching its first OnSetup.
  unsafe { original(this) };
}
