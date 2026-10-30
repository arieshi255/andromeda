//! FFXIV sources; lifecycle dispatch and virtual-table ownership stay generic.
use super::addon_routes::AddonRoutes;
use super::agent_routes::AgentRoutes;
use crate::native_runtime::FfxivNativeRuntime;
use andromeda_abi::{
  AN_STATUS_FAULT, AnStatus,
  object_lifecycle::{RECEIVER_POST, RECEIVER_PRE}
};
use andromeda_common::{
  object_lifecycle::{LifecycleObject, ObjectLifecycleOperation, ObjectLifecycleService},
  services::{HookAccess, HookGroup, InstalledHook, MinHookBackend, PublishError, install_binding}
};
use andromeda_ffxiv_api::{
  native::{
    binding_metadata::Binding_9050f3def796 as RefreshBinding,
    client::ui::{UIModuleInterface, agent::AgentModule},
    component::gui::{AtkModule, AtkUnitBase, AtkUnitManager, AtkValue},
    hook_bindings::component::gui::atk_unit_manager::refresh_addon_9050f3def7Fn as RefreshFn,
    support::{Admission, ContextError, NativeExecutionContext, NativeProvider}
  },
  object_lifecycle::*
};
use std::sync::{Arc, LazyLock, OnceLock};
pub(crate) static OPERATIONS: LazyLock<Vec<ObjectLifecycleOperation>> = LazyLock::new(|| {
  super::addon_routes::OPERATIONS
    .into_iter()
    .chain(AGENT_OPERATIONS)
    .collect()
});
const AGENT_OPERATIONS: [ObjectLifecycleOperation; 8] = [
  ObjectLifecycleOperation {
    id: AGENT_SHOW,
    payload_size: 0,
    capabilities: RECEIVER_PRE | RECEIVER_POST
  },
  ObjectLifecycleOperation {
    id: AGENT_HIDE,
    payload_size: 0,
    capabilities: RECEIVER_PRE | RECEIVER_POST
  },
  ObjectLifecycleOperation {
    id: AGENT_UPDATE,
    payload_size: 4,
    capabilities: RECEIVER_PRE | RECEIVER_POST
  },
  ObjectLifecycleOperation {
    id: AGENT_RECEIVE_EVENT,
    payload_size: 40,
    capabilities: RECEIVER_PRE | RECEIVER_POST
  },
  ObjectLifecycleOperation {
    id: AGENT_RECEIVE_EVENT_WITH_RESULT,
    payload_size: 40,
    capabilities: RECEIVER_PRE | RECEIVER_POST
  },
  ObjectLifecycleOperation {
    id: AGENT_LEVEL_CHANGE,
    payload_size: 4,
    capabilities: RECEIVER_PRE | RECEIVER_POST
  },
  ObjectLifecycleOperation {
    id: AGENT_CLASS_JOB_CHANGE,
    payload_size: 1,
    capabilities: RECEIVER_PRE | RECEIVER_POST
  },
  ObjectLifecycleOperation {
    id: AGENT_GAME_EVENT,
    payload_size: 4,
    capabilities: RECEIVER_PRE | RECEIVER_POST
  }
];
struct Handler {
  access: HookAccess<RefreshFn>,
  owner: Arc<Lifecycle>
}
static REFRESH: OnceLock<Arc<Handler>> = OnceLock::new();
pub(super) struct Lifecycle {
  runtime: Arc<FfxivNativeRuntime<'static>>,
  service: Arc<ObjectLifecycleService>,
  group: HookGroup,
  refresh: OnceLock<InstalledHook<RefreshFn>>,
  agents: Arc<AgentRoutes>,
  addons: Arc<AddonRoutes>,
  initialization: Arc<super::addon_initialization::Initialization>
}
pub(super) fn read<P: NativeProvider, const N: usize>(
  c: &NativeExecutionContext<'_, P>,
  address: u64
) -> Result<[u8; N], ContextError> {
  let mut bytes = [0; N];
  c.provider().read_exact(address, &mut bytes)?;
  Ok(bytes)
}
impl Lifecycle {
  pub fn new(
    runtime: Arc<FfxivNativeRuntime<'static>>,
    service: Arc<ObjectLifecycleService>
  ) -> Result<Arc<Self>, AnStatus> {
    let agents = Arc::new(AgentRoutes {
      runtime: runtime.clone(),
      service: service.clone(),
      gate: Admission::new()
    });
    let addons = Arc::new(AddonRoutes {
      runtime: runtime.clone(),
      service: service.clone(),
      gate: Admission::new()
    });
    let initialization =
      super::addon_initialization::Initialization::new(addons.clone()).map_err(|_| AN_STATUS_FAULT)?;
    Ok(Arc::new(Self {
      runtime,
      service,
      group: HookGroup::new().map_err(|_| AN_STATUS_FAULT)?,
      refresh: OnceLock::new(),
      agents,
      addons,
      initialization
    }))
  }
  pub unsafe fn install(self: &Arc<Self>, ui: *mut UIModuleInterface, module: *mut AgentModule) -> Result<(), String> {
    let addon_interest = self.addons.interested();
    let agent_interest = AGENT_OPERATIONS.iter().any(|op| self.service.has_interest(op.id));
    if !addon_interest && !agent_interest {
      return Ok(());
    }
    let c = self.runtime.context().map_err(|e| format!("{e:?}"))?;
    let atk = if addon_interest {
      unsafe { UIModuleInterface::get_rapture_atk_module_319d284805(ui, &c) }.map_err(|e| format!("{e:?}"))?
    } else {
      std::ptr::null_mut()
    };
    if addon_interest && !atk.is_null() {
      // Authoritative offset0 AtkModule inheritance, not a new Rapture layout.
      let manager = u64::from_le_bytes(
        read::<_, 8>(&c, atk as u64 + AtkModule::ATK_UNIT_MANAGER_OFFSET as u64).map_err(|e| format!("{e:?}"))?
      );
      if manager != 0 {
        if self.refresh.get().is_none() {
          let prepared = c
            .prepare_hook::<RefreshBinding>(Some(manager))
            .map_err(|e| format!("{e:?}"))?;
          let hook = unsafe {
            install_binding::<RefreshBinding, _, _, _, _>(
              &self.group,
              &prepared,
              &c,
              self.runtime.module().clone(),
              Arc::new(MinHookBackend::<RefreshFn>::new()),
              self.clone(),
              refresh,
              |access| {
                Arc::new(Handler {
                  access,
                  owner: self.clone()
                })
              },
              |h| REFRESH.set(h).map_err(|_| PublishError)
            )
          }
          .map_err(|e| format!("{e:?}"))?;
          self
            .refresh
            .set(hook)
            .map_err(|_| "refresh already retained".to_string())?;
        }
        unsafe { self.addons.install_manager(&c, manager) }?;
      }
    }
    if agent_interest && !module.is_null() {
      unsafe { self.agents.install(module) }?;
    }
    if self.group.is_cancelled() {
      self.deactivate();
    }
    Ok(())
  }
  pub unsafe fn on_tick(
    self: &Arc<Self>,
    framework: *mut andromeda_ffxiv_api::native::client::system::framework::Framework
  ) -> Result<(), String> {
    if !self.service.has_any_interest() {
      return Ok(());
    }
    let c = self.runtime.context().map_err(|e| format!("{e:?}"))?;
    let ui = u64::from_le_bytes(
      read::<_, 8>(
        &c,
        framework as u64 + andromeda_ffxiv_api::native::event_bindings::projections::FRAMEWORK_UI_MODULE_OFFSET as u64
      )
      .map_err(|e| format!("{e:?}"))?
    );
    if ui == 0 {
      return Ok(());
    }
    let module = if AGENT_OPERATIONS.iter().any(|op| self.service.has_interest(op.id)) {
      unsafe { UIModuleInterface::get_agent_module_84451f1ff7(ui as *mut _, &c) }.map_err(|e| format!("{e:?}"))?
    } else {
      std::ptr::null_mut()
    };
    unsafe { self.install(ui as *mut _, module) }?;
    Ok(())
  }
  pub fn deactivate(&self) {
    self.agents.gate.close();
    self.addons.gate.close();
    self.initialization.deactivate();
    self.group.cancel();
    if let Some(h) = self.refresh.get() {
      let _ = h.teardown();
    }
  }
  pub fn install_initialization(&self) -> Result<(), String> {
    self.initialization.install()
  }
}
unsafe extern "win64" fn refresh(
  this: *mut AtkUnitManager,
  addon: *mut AtkUnitBase,
  count: u32,
  values: *mut AtkValue
) -> u8 {
  let Some(h) = REFRESH.get() else {
    return 0;
  };
  let Some(lease) = h.access.enter() else {
    return 0;
  };
  let original = lease.original();
  if !h.owner.addons.interested() {
    return h.owner.service.original_only(ADDON_REFRESH, addon.cast(), || unsafe {
      original(this, addon, count, values)
    });
  }
  if !lease.policy_allowed() || addon.is_null() {
    return unsafe { original(this, addon, count, values) };
  }
  let Ok(c) = h.owner.runtime.context() else {
    return unsafe { original(this, addon, count, values) };
  };
  let Ok(_admission) = c.provider().acquire_admission() else {
    return unsafe { original(this, addon, count, values) };
  };
  if let Err(error) = unsafe { h.owner.addons.install_one(&c, addon as u64) } {
    log::warn!("FFXIV addon refresh discovery failed: {error}");
    return unsafe { original(this, addon, count, values) };
  }
  if !h.owner.service.has_interest(ADDON_REFRESH) {
    return h.owner.service.original_only(ADDON_REFRESH, addon.cast(), || unsafe {
      original(this, addon, count, values)
    });
  }
  let Ok(name) = read::<_, 32>(&c, addon as u64 + AtkUnitBase::_NAME_OFFSET as u64) else {
    return unsafe { original(this, addon, count, values) };
  };
  let Ok(id) = read::<_, 2>(&c, addon as u64 + AtkUnitBase::ID_OFFSET as u64) else {
    return unsafe { original(this, addon, count, values) };
  };
  let length = name.iter().position(|b| *b == 0).unwrap_or(name.len());
  let mut payload = AnFfxivAddonRefreshV1 {
    values: values.cast(),
    value_count: count,
    result: 0,
    reserved: [0; 3]
  };
  let bytes = unsafe { std::slice::from_raw_parts_mut((&mut payload as *mut AnFfxivAddonRefreshV1).cast::<u8>(), 16) };
  unsafe {
    h.owner.service.invoke(
      ADDON_REFRESH,
      LifecycleObject {
        receiver: addon.cast(),
        id: u16::from_le_bytes(id) as u64,
        name: &name[..length]
      },
      bytes,
      |bytes| {
        let result = original(this, addon, count, values);
        bytes[12] = result;
        result
      }
    )
  }
}
