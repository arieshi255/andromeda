//! Concrete addon methods over reusable resident vtable/scoped lifecycle services.
use super::lifecycle::read;
use crate::native_runtime::FfxivNativeRuntime;
use andromeda_abi::object_lifecycle::{PRE_ONLY, RECEIVER_POST, RECEIVER_PRE};
use andromeda_common::{
  object_lifecycle::{LifecycleObject, ObjectLifecycleOperation, ObjectLifecycleService},
  services::{
    HookFn,
    virtual_tables::{self, prepare_slot}
  }
};
#[cfg(test)]
use andromeda_ffxiv_api::native::support::{Binding, BindingId};
use andromeda_ffxiv_api::{
  native::{
    binding_metadata::{
      Binding_0f4d33940035 as Setup, Binding_1b5c86c313cb as Update, Binding_007d01a8e9e5 as Finalize,
      Binding_9c96b961b88e as Over, Binding_10a553b57b8b as Requested, Binding_59c5b4594529 as Close,
      Binding_648f5ffb8a3e as Hide, Binding_6304efde2e7d as FocusChanged, Binding_716523193b2f as Out,
      Binding_43515859568f as Refresh, Binding_a395fd1c7abf as Focus, Binding_df762109f5b2 as Move,
      Binding_e3de768ee37e as Show, Binding_f8badcf1e6ef as Open, Binding_f29b3bfa3588 as Draw
    },
    component::gui::{
      AtkEventListener, AtkUnitBase, AtkUnitList, AtkUnitManager, AtkValue, NumberArrayData, StringArrayData
    },
    lifecycle_bindings::metadata::Binding_7d5cf48eaa6a as Receive,
    support::{Admission, HookBinding, NativeExecutionContext, NativeProvider}
  },
  object_lifecycle::*
};
use std::sync::Arc;
type Function<B> = <B as HookBinding>::Function;
const fn operation(id: u64, payload_size: u32, pre_only: bool) -> ObjectLifecycleOperation {
  ObjectLifecycleOperation {
    id,
    payload_size,
    capabilities: if pre_only {
      RECEIVER_PRE | PRE_ONLY
    } else {
      RECEIVER_PRE | RECEIVER_POST
    }
  }
}
pub(super) const OPERATIONS: [ObjectLifecycleOperation; 16] = [
  operation(ADDON_SETUP, 16, false),
  operation(ADDON_UPDATE, 4, false),
  operation(ADDON_DRAW, 0, false),
  operation(ADDON_FINALIZE, 0, true),
  operation(ADDON_REQUESTED_UPDATE, 16, false),
  operation(ADDON_REFRESH, 16, false),
  operation(ADDON_RECEIVE_EVENT, 24, false),
  operation(ADDON_OPEN, 8, false),
  operation(ADDON_CLOSE, 4, false),
  operation(ADDON_SHOW, 8, false),
  operation(ADDON_HIDE, 8, false),
  operation(ADDON_MOVE, 0, false),
  operation(ADDON_MOUSE_OVER, 0, false),
  operation(ADDON_MOUSE_OUT, 0, false),
  operation(ADDON_FOCUS, 0, false),
  operation(ADDON_FOCUS_CHANGED, 1, false)
];
#[cfg(test)]
pub(super) const FROZEN_IDS: [BindingId; 15] = [
  Setup::SPEC.id,
  Update::SPEC.id,
  Draw::SPEC.id,
  Finalize::SPEC.id,
  Requested::SPEC.id,
  Refresh::SPEC.id,
  Open::SPEC.id,
  Close::SPEC.id,
  Show::SPEC.id,
  Hide::SPEC.id,
  Move::SPEC.id,
  Over::SPEC.id,
  Out::SPEC.id,
  Focus::SPEC.id,
  FocusChanged::SPEC.id
];
pub(super) struct AddonRoutes {
  pub runtime: Arc<FfxivNativeRuntime<'static>>,
  pub service: Arc<ObjectLifecycleService>,
  pub gate: Admission
}
#[repr(align(8))]
struct Payload<const N: usize>([u8; N]);
impl AddonRoutes {
  pub fn interested(&self) -> bool {
    OPERATIONS.iter().any(|op| self.service.has_interest(op.id))
  }
  pub unsafe fn install_manager<P: NativeProvider>(
    self: &Arc<Self>,
    c: &NativeExecutionContext<'_, P>,
    manager: u64
  ) -> Result<(), String> {
    let _admission = c.provider().acquire_admission().map_err(|e| format!("{e:?}"))?;
    let list = manager + AtkUnitManager::ALL_LOADED_UNITS_LIST_OFFSET as u64;
    let count =
      u16::from_le_bytes(read::<_, 2>(c, list + AtkUnitList::COUNT_OFFSET as u64).map_err(|e| format!("{e:?}"))?)
        as usize;
    if count > 256 {
      return Err("addon list count exceeds source capacity".into());
    }
    let entries = read::<_, 2048>(c, list + AtkUnitList::_ENTRIES_OFFSET as u64).map_err(|e| format!("{e:?}"))?;
    for entry in entries.chunks_exact(8).take(count) {
      let receiver = u64::from_le_bytes(entry.try_into().unwrap());
      if receiver != 0 {
        unsafe { self.install_one(c, receiver) }?;
      }
    }
    Ok(())
  }
  pub unsafe fn install_one<P: NativeProvider>(
    self: &Arc<Self>,
    c: &NativeExecutionContext<'_, P>,
    receiver: u64
  ) -> Result<(), String> {
    if let Some(table) = unsafe { virtual_tables::lookup(receiver) } {
      if table.owner::<Self>().is_some_and(|owner| Arc::ptr_eq(&owner, self)) {
        return Ok(());
      }
      return Err("addon has a foreign owned table".into());
    }
    let slots = vec![
      prepare_slot::<Setup, _>(c, receiver, setup),
      prepare_slot::<Update, _>(c, receiver, update),
      prepare_slot::<Draw, _>(c, receiver, draw),
      prepare_slot::<Finalize, _>(c, receiver, finalize),
      prepare_slot::<Requested, _>(c, receiver, requested),
      prepare_slot::<Refresh, _>(c, receiver, refresh),
      prepare_slot::<Receive, _>(c, receiver, receive),
      prepare_slot::<Open, _>(c, receiver, open),
      prepare_slot::<Close, _>(c, receiver, close),
      prepare_slot::<Show, _>(c, receiver, show),
      prepare_slot::<Hide, _>(c, receiver, hide),
      prepare_slot::<Move, _>(c, receiver, on_move),
      prepare_slot::<Over, _>(c, receiver, over),
      prepare_slot::<Out, _>(c, receiver, out),
      prepare_slot::<Focus, _>(c, receiver, focus),
      prepare_slot::<FocusChanged, _>(c, receiver, focus_changed),
    ]
    .into_iter()
    .collect::<Result<Vec<_>, _>>()
    .map_err(|e| format!("{e:?}"))?;
    unsafe {
      virtual_tables::install(
        c,
        receiver,
        200,
        slots,
        self.clone(),
        self.gate.clone(),
        self.runtime.module().clone()
      )
    }
    .map_err(|e| format!("{e:?}"))?;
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
  let table = unsafe { virtual_tables::lookup(receiver) }.expect("resident addon table");
  let original = unsafe { table.original::<F>(slot) };
  let owner = table.owner::<AddonRoutes>().expect("addon table owner");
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
  let Ok(name) = read::<_, 32>(&c, receiver + AtkUnitBase::_NAME_OFFSET as u64) else {
    return call(original, payload);
  };
  let Ok(id) = read::<_, 2>(&c, receiver + AtkUnitBase::ID_OFFSET as u64) else {
    return call(original, payload);
  };
  let length = name.iter().position(|b| *b == 0).unwrap_or(32);
  // Name/ID are owned snapshots. Finalizer may invalidate the receiver page;
  // PRE_ONLY makes the shared driver return without a POST receiver/payload view.
  unsafe {
    owner.service.invoke(
      op,
      LifecycleObject {
        receiver: receiver as *mut _,
        id: u16::from_le_bytes(id) as u64,
        name: &name[..length]
      },
      payload,
      |p| call(original, p)
    )
  }
}
macro_rules! void_route {
  ($name:ident,$binding:ty,$slot:expr,$op:expr) => {
    unsafe extern "win64" fn $name(this: *mut AtkUnitBase) {
      unsafe { route::<Function<$binding>, _>(this as u64, $slot, $op, &mut [], |f, _| f(this)) }
    }
  };
}
void_route!(draw, Draw, 44, ADDON_DRAW);
void_route!(finalize, Finalize, 42, ADDON_FINALIZE);
void_route!(on_move, Move, 20, ADDON_MOVE);
void_route!(over, Over, 62, ADDON_MOUSE_OVER);
void_route!(out, Out, 63, ADDON_MOUSE_OUT);
void_route!(focus, Focus, 37, ADDON_FOCUS);
unsafe extern "win64" fn update(this: *mut AtkUnitBase, delta: f32) {
  let mut p = Payload(delta.to_le_bytes());
  unsafe { route::<Function<Update>, _>(this as u64, 43, ADDON_UPDATE, &mut p.0, |f, _| f(this, delta)) }
}
unsafe extern "win64" fn setup(this: *mut AtkUnitBase, count: u32, values: *mut AtkValue) {
  let mut p = AnFfxivAddonRefreshV1 {
    values: values.cast(),
    value_count: count,
    result: 0,
    reserved: [0; 3]
  };
  let p = unsafe { std::slice::from_raw_parts_mut((&mut p as *mut AnFfxivAddonRefreshV1).cast::<u8>(), 16) };
  unsafe { route::<Function<Setup>, _>(this as u64, 49, ADDON_SETUP, p, |f, _| f(this, count, values)) }
}
unsafe extern "win64" fn refresh(this: *mut AtkUnitBase, count: u32, values: *mut AtkValue) -> u8 {
  let mut p = AnFfxivAddonRefreshV1 {
    values: values.cast(),
    value_count: count,
    result: 0,
    reserved: [0; 3]
  };
  let p = unsafe { std::slice::from_raw_parts_mut((&mut p as *mut AnFfxivAddonRefreshV1).cast::<u8>(), 16) };
  unsafe {
    route::<Function<Refresh>, _>(this as u64, 51, ADDON_REFRESH, p, |f, p| {
      let result = f(this, count, values);
      p[12] = result;
      result
    })
  }
}
unsafe extern "win64" fn requested(
  this: *mut AtkUnitBase,
  numbers: *mut *mut NumberArrayData,
  strings: *mut *mut StringArrayData
) {
  let mut p = AnFfxivAddonRequestedUpdateV1 {
    number_arrays: numbers.cast(),
    string_arrays: strings.cast()
  };
  let p = unsafe { std::slice::from_raw_parts_mut((&mut p as *mut AnFfxivAddonRequestedUpdateV1).cast::<u8>(), 16) };
  unsafe {
    route::<Function<Requested>, _>(this as u64, 52, ADDON_REQUESTED_UPDATE, p, |f, _| {
      f(this, numbers, strings)
    })
  }
}
unsafe extern "win64" fn receive(
  this: *mut AtkEventListener,
  event_type: u8,
  event_param: u32,
  event: *mut std::ffi::c_void,
  data: *mut std::ffi::c_void
) {
  let mut p = AnFfxivAddonReceiveV1 {
    event,
    event_data: data,
    event_type,
    event_param: event_param as i32,
    reserved: [0; 3]
  };
  let p = unsafe { std::slice::from_raw_parts_mut((&mut p as *mut AnFfxivAddonReceiveV1).cast::<u8>(), 24) };
  unsafe {
    route::<Function<Receive>, _>(this as u64, 2, ADDON_RECEIVE_EVENT, p, |f, _| {
      f(this, event_type, event_param, event, data)
    })
  }
}
unsafe extern "win64" fn open(this: *mut AtkUnitBase, depth: u32) -> u8 {
  let mut p = Payload([0; 8]);
  p.0[..4].copy_from_slice(&depth.to_le_bytes());
  unsafe {
    route::<Function<Open>, _>(this as u64, 3, ADDON_OPEN, &mut p.0, |f, p| {
      let result = f(this, depth);
      p[4] = result;
      result
    })
  }
}
unsafe extern "win64" fn close(this: *mut AtkUnitBase, fire: u8) -> u8 {
  let mut p = Payload([fire, 0, 0, 0]);
  unsafe {
    route::<Function<Close>, _>(this as u64, 4, ADDON_CLOSE, &mut p.0, |f, p| {
      let result = f(this, fire);
      p[1] = result;
      result
    })
  }
}
unsafe extern "win64" fn show(this: *mut AtkUnitBase, silence: u8, flags: u32) {
  let mut p = Payload([0; 8]);
  p.0[..4].copy_from_slice(&flags.to_le_bytes());
  p.0[4] = silence;
  unsafe { route::<Function<Show>, _>(this as u64, 5, ADDON_SHOW, &mut p.0, |f, _| f(this, silence, flags)) }
}
unsafe extern "win64" fn hide(this: *mut AtkUnitBase, unknown: u8, callback: u8, flags: u32) {
  let mut p = Payload([0; 8]);
  p.0[..4].copy_from_slice(&flags.to_le_bytes());
  p.0[4] = unknown;
  p.0[5] = callback;
  unsafe {
    route::<Function<Hide>, _>(this as u64, 6, ADDON_HIDE, &mut p.0, |f, _| {
      f(this, unknown, callback, flags)
    })
  }
}
unsafe extern "win64" fn focus_changed(this: *mut AtkUnitBase, focused: u8) {
  unsafe {
    route::<Function<FocusChanged>, _>(this as u64, 59, ADDON_FOCUS_CHANGED, &mut [focused], |f, _| {
      f(this, focused)
    })
  }
}
