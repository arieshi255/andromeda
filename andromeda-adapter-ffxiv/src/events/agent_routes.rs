//! Agent override routing; lifetime/admission and table ownership are generic.
use super::lifecycle::read;
use crate::native_runtime::FfxivNativeRuntime;
use andromeda_common::{
  object_lifecycle::{LifecycleObject, ObjectLifecycleService},
  services::{
    HookFn,
    virtual_tables::{self, prepare_slot}
  }
};
use andromeda_ffxiv_api::native::lifecycle_bindings::{
  hooks::Binding_a307cf494866Fn as GameEventFn, metadata::Binding_a307cf494866 as GameEvent
};
use andromeda_ffxiv_api::{
  native::{
    binding_metadata::{
      Binding_0c9a9c1605f0 as Hide, Binding_8efd28160c46 as Update, Binding_374cf77926ba as Level,
      Binding_483bc17aed59 as Show, Binding_47971156325d as Class, Binding_ddb6b8b77bf0 as Receive,
      Binding_f4558cc479a0 as ReceiveResult
    },
    client::ui::{
      UIModuleInterface,
      agent::{AgentInterface, AgentModule}
    },
    component::gui::{AtkValue, atk_module_interface_members::AtkEventInterface},
    hook_bindings::{
      bindings_044::{
        Binding_0c9a9c1605f0Fn as HideFn, Binding_8efd28160c46Fn as UpdateFn, Binding_374cf77926baFn as LevelFn,
        Binding_483bc17aed59Fn as ShowFn, Binding_47971156325dFn as ClassFn
      },
      bindings_072::{Binding_ddb6b8b77bf0Fn as ReceiveFn, Binding_f4558cc479a0Fn as ReceiveResultFn}
    },
    support::{Admission, NativeProvider}
  },
  object_lifecycle::*
};
use std::sync::Arc;
pub(super) struct AgentRoutes {
  pub runtime: Arc<FfxivNativeRuntime<'static>>,
  pub service: Arc<ObjectLifecycleService>,
  pub gate: Admission
}
#[repr(align(8))]
struct Payload<const N: usize>([u8; N]);
impl AgentRoutes {
  pub unsafe fn install(self: &Arc<Self>, module: *mut AgentModule) -> Result<(), String> {
    let c = self.runtime.context().map_err(|e| format!("{e:?}"))?;
    let _admission = c.provider().acquire_admission().map_err(|e| format!("{e:?}"))?;
    let entries = read::<_, 4072>(&c, module as u64 + std::mem::offset_of!(AgentModule, _agents) as u64)
      .map_err(|e| format!("{e:?}"))?;
    for entry in entries.chunks_exact(8) {
      let receiver = u64::from_le_bytes(entry.try_into().unwrap());
      if receiver == 0 {
        continue;
      }
      if let Some(table) = unsafe { virtual_tables::lookup(receiver) } {
        if table.owner::<Self>().is_some_and(|owner| Arc::ptr_eq(&owner, self)) {
          continue;
        }
        return Err("agent has a foreign owned routing table".into());
      }
      let slots = vec![
        prepare_slot::<Receive, _>(&c, receiver, receive),
        prepare_slot::<ReceiveResult, _>(&c, receiver, receive_result),
        prepare_slot::<Show, _>(&c, receiver, show),
        prepare_slot::<Hide, _>(&c, receiver, hide),
        prepare_slot::<Update, _>(&c, receiver, update),
        prepare_slot::<Level, _>(&c, receiver, level),
        prepare_slot::<Class, _>(&c, receiver, class),
        prepare_slot::<GameEvent, _>(&c, receiver, game_event),
      ]
      .into_iter()
      .collect::<Result<Vec<_>, _>>()
      .map_err(|e| format!("{e:?}"))?;
      unsafe {
        virtual_tables::install(
          &c,
          receiver,
          60,
          slots,
          self.clone(),
          self.gate.clone(),
          self.runtime.module().clone()
        )
      }
      .map_err(|e| format!("{e:?}"))?;
    }
    Ok(())
  }
}
unsafe fn route<F: HookFn, R>(
  receiver: u64,
  slot: usize,
  op: u64,
  payload: &mut [u8],
  call: impl FnOnce(F, &mut [u8]) -> R
) -> R {
  // Published routed pointers and their owners are process-resident. Changing
  // a native object's vptr concurrently with invocation violates caller rules;
  // arbitrary foreign shadow replacement is not an established coexistence path.
  let table = unsafe { virtual_tables::lookup(receiver) }.expect("resident agent table");
  let original = unsafe { table.original::<F>(slot) };
  let owner = table.owner::<AgentRoutes>().expect("agent table owner");
  if !owner.service.has_interest(op) {
    return owner
      .service
      .original_only(op, receiver as *mut _, || call(original, payload));
  }
  let Ok(_lease) = table.admit() else {
    return call(original, payload);
  };
  let Ok(c) = owner.runtime.context() else {
    return call(original, payload);
  };
  let Ok(_admission) = c.provider().acquire_admission() else {
    return call(original, payload);
  };
  let id = (|| {
    let ui = u64::from_le_bytes(read::<_, 8>(&c, receiver + AgentInterface::UI_MODULE_INTERFACE_OFFSET as u64).ok()?);
    if ui == 0 {
      return None;
    }
    let module = unsafe { UIModuleInterface::get_agent_module_84451f1ff7(ui as *mut _, &c) }.ok()?;
    if module.is_null() {
      return None;
    }
    let entries = read::<_, 4072>(&c, module as u64 + std::mem::offset_of!(AgentModule, _agents) as u64).ok()?;
    entries
      .chunks_exact(8)
      .position(|b| u64::from_le_bytes(b.try_into().unwrap()) == receiver)
      .map(|id| id as u64)
  })();
  let Some(id) = id else {
    return call(original, payload);
  };
  unsafe {
    owner.service.invoke(
      op,
      LifecycleObject {
        receiver: receiver as *mut _,
        id,
        name: &[]
      },
      payload,
      |p| call(original, p)
    )
  }
}
unsafe extern "win64" fn show(this: *mut AgentInterface) {
  unsafe { route::<ShowFn, _>(this as u64, 3, AGENT_SHOW, &mut [], |f, _| f(this)) }
}
unsafe extern "win64" fn hide(this: *mut AgentInterface) {
  unsafe { route::<HideFn, _>(this as u64, 5, AGENT_HIDE, &mut [], |f, _| f(this)) }
}
unsafe extern "win64" fn update(this: *mut AgentInterface, frame: u32) {
  let mut p = Payload(frame.to_le_bytes());
  unsafe { route::<UpdateFn, _>(this as u64, 7, AGENT_UPDATE, &mut p.0, |f, _| f(this, frame)) }
}
unsafe extern "win64" fn level(this: *mut AgentInterface, job: u8, level: u16) {
  let mut p = Payload([job, 0, level as u8, (level >> 8) as u8]);
  unsafe {
    route::<LevelFn, _>(this as u64, 11, AGENT_LEVEL_CHANGE, &mut p.0, |f, _| {
      f(this, job, level)
    })
  }
}
unsafe extern "win64" fn class(this: *mut AgentInterface, job: u8) {
  unsafe { route::<ClassFn, _>(this as u64, 12, AGENT_CLASS_JOB_CHANGE, &mut [job], |f, _| f(this, job)) }
}
unsafe extern "win64" fn game_event(this: *mut AgentInterface, event: u32) {
  let mut p = Payload(event.to_le_bytes());
  unsafe { route::<GameEventFn, _>(this as u64, 10, AGENT_GAME_EVENT, &mut p.0, |f, _| f(this, event)) }
}
unsafe extern "win64" fn receive(
  this: *mut AtkEventInterface,
  return_value: *mut AtkValue,
  values: *mut AtkValue,
  count: u32,
  kind: u64
) -> *mut AtkValue {
  unsafe {
    receive_impl::<ReceiveFn>(this, return_value, values, count, kind, 0, AGENT_RECEIVE_EVENT, |f| {
      f(this, return_value, values, count, kind)
    })
  }
}
unsafe extern "win64" fn receive_result(
  this: *mut AtkEventInterface,
  return_value: *mut AtkValue,
  values: *mut AtkValue,
  count: u32,
  kind: u64
) -> *mut AtkValue {
  unsafe {
    receive_impl::<ReceiveResultFn>(
      this,
      return_value,
      values,
      count,
      kind,
      1,
      AGENT_RECEIVE_EVENT_WITH_RESULT,
      |f| f(this, return_value, values, count, kind)
    )
  }
}
unsafe fn receive_impl<F: HookFn>(
  this: *mut AtkEventInterface,
  ret: *mut AtkValue,
  values: *mut AtkValue,
  count: u32,
  kind: u64,
  slot: usize,
  op: u64,
  call: impl FnOnce(F) -> *mut AtkValue
) -> *mut AtkValue {
  let mut payload = AnFfxivAgentReceiveV1 {
    return_value: ret.cast(),
    values: values.cast(),
    event_kind: kind,
    value_count: count,
    reserved: 0,
    result: std::ptr::null_mut()
  };
  let bytes = unsafe { std::slice::from_raw_parts_mut((&mut payload as *mut AnFfxivAgentReceiveV1).cast::<u8>(), 40) };
  unsafe {
    route::<F, _>(this as u64, slot, op, bytes, |f, p| {
      let result = call(f);
      p[32..40].copy_from_slice(&(result as u64).to_le_bytes());
      result
    })
  }
}
