//! Adapter-owned capture for `PacketDispatcher.HandleContentsFinderNotificationPacket`.
//!
//! This lane copies the fixed native packet before forwarding to the original
//! function.  It publishes only the ready state and the non-zero content
//! finder condition id; no native pointer or sheet object escapes the detour.

use std::sync::{Arc, Mutex, OnceLock};

use andromeda_abi::notifications::AnNotificationKindV1;
use andromeda_common::{notifications::NotificationService, services::HookGroup};

use crate::native_runtime::FfxivNativeRuntime;

pub(crate) const FFXIV_NOTIFICATION_NAMESPACE: u32 = 0x4658_4956;
pub(crate) const FFXIV_NOTIFICATION_KIND_DUTY_READY: u32 = 2;

#[derive(Debug, Eq, PartialEq)]
pub(crate) enum InstallOutcome {
  Absent,
  Installed,
  Local(String),
  Global(String)
}

const PACKET_SIZE: usize = 0x28;
const QUEUE_STATE_OFFSET: usize = 0;
const CONTENT_FINDER_CONDITION_ID_OFFSET: usize = 0x1c;
const READY_QUEUE_STATE: u8 = 3;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DutyReadyCapture {
  content_finder_condition_id: u32
}

fn capture_packet_bytes(bytes: &[u8; PACKET_SIZE]) -> Option<DutyReadyCapture> {
  if bytes[QUEUE_STATE_OFFSET] != READY_QUEUE_STATE {
    return None;
  }
  let id = u16::from_le_bytes([
    bytes[CONTENT_FINDER_CONDITION_ID_OFFSET],
    bytes[CONTENT_FINDER_CONDITION_ID_OFFSET + 1]
  ]);
  (id != 0).then_some(DutyReadyCapture {
    content_finder_condition_id: u32::from(id)
  })
}

fn notification_kind() -> AnNotificationKindV1 {
  AnNotificationKindV1 {
    namespace: FFXIV_NOTIFICATION_NAMESPACE,
    value: FFXIV_NOTIFICATION_KIND_DUTY_READY,
    presence: andromeda_abi::notifications::AN_NOTIFICATION_KIND_PRESENCE_VALUE,
    reserved: 0
  }
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
mod native {
  use super::*;
  use andromeda_common::services::{
    HookAccess, InstallError, InstalledHook, MinHookBackend, PublishError, install_binding
  };
  use andromeda_ffxiv_api::native::{
    binding_metadata::Binding_f619f72999f5, client::game::network::ContentsFinderNotificationPacket,
    hook_bindings::client::network::packet_dispatcher::Binding_f619f72999f5Fn
  };
  use andromeda_native::support::{AdmissionGuard, BindingError, ContextError, NativeProvider};
  use std::ffi::c_void;
  use std::sync::atomic::{AtomicBool, Ordering};
  use windows::Win32::System::{Diagnostics::Debug::ReadProcessMemory, Threading::GetCurrentProcess};

  static REGISTRATIONS: OnceLock<Mutex<Vec<Arc<DutyRegistration>>>> = OnceLock::new();
  static ORIGINAL: OnceLock<Binding_f619f72999f5Fn> = OnceLock::new();

  pub(crate) fn try_install(
    runtime: Arc<FfxivNativeRuntime<'static>>,
    service: Arc<NotificationService>,
    group: HookGroup
  ) -> InstallOutcome {
    let registrations = REGISTRATIONS.get_or_init(|| Mutex::new(Vec::new()));
    {
      let current = match registrations.lock() {
        Ok(current) => current,
        Err(_) => return InstallOutcome::Global(String::from("FFXIV duty-ready registry was poisoned"))
      };
      if current.iter().any(|registration| !registration.group.is_cancelled()) {
        return InstallOutcome::Local(String::from("a live FFXIV duty-ready route is already installed"));
      }
      if !current.is_empty() {
        return InstallOutcome::Global(String::from(
          "a failed-resident FFXIV duty-ready registration blocks replacement"
        ));
      }
    }

    let context = match runtime.context() {
      Ok(context) => context,
      Err(error) => return InstallOutcome::Global(format!("FFXIV duty-ready runtime context is inactive: {error:?}"))
    };
    let prepared = match context.prepare_hook::<Binding_f619f72999f5>(None) {
      Ok(prepared) => prepared,
      Err(ContextError::Binding(BindingError::MissingProfileEntry | BindingError::MissingEntry)) => {
        return InstallOutcome::Absent;
      }
      Err(error) => return InstallOutcome::Global(format!("FFXIV duty-ready hook preparation failed: {error:?}"))
    };
    let registration = Arc::new(DutyRegistration {
      group: group.clone(),
      handler: OnceLock::new(),
      installed: OnceLock::new()
    });
    let registration_for_state = Arc::clone(&registration);
    let runtime_for_state = Arc::clone(&runtime);
    let installed = unsafe {
      install_binding::<Binding_f619f72999f5, _, _, _, _>(
        &group,
        &prepared,
        &context,
        runtime.module().clone(),
        Arc::new(MinHookBackend::<Binding_f619f72999f5Fn>::new()),
        Arc::clone(&runtime),
        duty_ready_detour,
        move |access| {
          let (original, original_ready) = match access.enter() {
            Some(lease) => {
              let original = lease.original();
              (original, remember_original(original).is_ok())
            }
            None => panic!("published FFXIV duty-ready hook has no original trampoline")
          };
          Arc::new(DutyHandler {
            original,
            original_ready,
            runtime: runtime_for_state,
            service,
            registration: Arc::clone(&registration_for_state),
            access,
            active: AtomicBool::new(true)
          })
        },
        {
          let registration = Arc::clone(&registration);
          move |handler: Arc<DutyHandler>| {
            if !handler.original_ready {
              return Err(PublishError);
            }
            registration
              .handler
              .set(handler)
              .map_err(|_| PublishError)
              .and_then(|_| {
                registrations
                  .lock()
                  .map_err(|_| PublishError)?
                  .push(Arc::clone(&registration));
                Ok(())
              })
          }
        }
      )
    };
    match installed {
      Ok(installed) => {
        if registration.installed.set(installed).is_err() {
          return InstallOutcome::Global(String::from("FFXIV duty-ready hook owner was already published"));
        }
        if registration.group.is_cancelled() {
          if let Some(installed) = registration.installed.get() {
            installed.cancel();
          }
          return InstallOutcome::Local(String::from("FFXIV duty-ready hook was cancelled during enable"));
        }
        InstallOutcome::Installed
      }
      Err(error) => {
        registration.group.cancel();
        if let Some(handler) = registration.handler.get() {
          handler.active.store(false, Ordering::Release);
        }
        map_install_error(error)
      }
    }
  }

  fn map_install_error<BE: std::fmt::Debug, PE: std::fmt::Debug>(error: InstallError<BE, PE>) -> InstallOutcome {
    match error {
      InstallError::Cancelled => InstallOutcome::Local(String::from("duty-ready hook installation was cancelled")),
      InstallError::CreateNoChange(_) => InstallOutcome::Local(String::from("duty-ready backend made no change")),
      InstallError::Enable(_) => InstallOutcome::Local(String::from("duty-ready backend enable failed")),
      InstallError::Context(error) => InstallOutcome::Global(format!("duty-ready hook context failed: {error:?}")),
      InstallError::ModuleMismatch |
      InstallError::TargetConflict |
      InstallError::GroupContextConflict |
      InstallError::ReservationExhausted |
      InstallError::CreateUncertain(_) |
      InstallError::Publish(_) |
      InstallError::PublishPanicked |
      InstallError::Revalidation(_) => InstallOutcome::Global(format!("duty-ready hook installation failed: {error:?}"))
    }
  }

  pub(crate) fn deactivate() {
    let Some(registrations) = REGISTRATIONS.get() else {
      return;
    };
    let snapshot = match registrations.lock().map(|registrations| registrations.clone()) {
      Ok(snapshot) => snapshot,
      Err(_) => {
        log::error!("FFXIV duty-ready registry was poisoned during deactivation; retained owners remain resident");
        return;
      }
    };
    for registration in snapshot {
      registration.group.cancel();
      if let Some(handler) = registration.handler.get() {
        handler.active.store(false, Ordering::Release);
      }
      if let Some(installed) = registration.installed.get() {
        installed.cancel();
      }
    }
  }

  struct DutyRegistration {
    group: HookGroup,
    handler: OnceLock<Arc<DutyHandler>>,
    installed: OnceLock<InstalledHook<Binding_f619f72999f5Fn>>
  }

  struct DutyHandler {
    original: Binding_f619f72999f5Fn,
    original_ready: bool,
    runtime: Arc<FfxivNativeRuntime<'static>>,
    service: Arc<NotificationService>,
    registration: Arc<DutyRegistration>,
    access: HookAccess<Binding_f619f72999f5Fn>,
    active: AtomicBool
  }

  unsafe extern "win64" fn duty_ready_detour(packet: *mut ContentsFinderNotificationPacket) {
    let Some(registrations) = REGISTRATIONS.get() else {
      return unsafe { call_original_retained(packet) };
    };
    let Ok(handler) = registrations.lock().map(|registrations| {
      registrations.iter().find_map(|registration| {
        let handler = registration.handler.get()?.clone();
        (handler.active.load(Ordering::Acquire) || registration.group.is_cancelled()).then_some(handler)
      })
    }) else {
      return unsafe { call_original_retained(packet) };
    };
    let Some(handler) = handler else {
      return unsafe { call_original_retained(packet) };
    };
    unsafe { dispatch(&handler, packet) }
  }

  unsafe fn dispatch(handler: &DutyHandler, packet: *mut ContentsFinderNotificationPacket) {
    let (lease, original, access_failed) = match handler.access.enter() {
      Some(lease) => {
        let original = lease.original();
        (Some(lease), original, false)
      }
      None if handler.original_ready => (None, handler.original, true),
      None => stop_without_original()
    };
    let runtime_admission = acquire_runtime_admission(handler);
    let capture = if runtime_admission.is_some() &&
      handler.active.load(Ordering::Acquire) &&
      !access_failed &&
      lease.as_ref().is_none_or(|lease| lease.policy_allowed())
    {
      capture_packet(packet)
    } else {
      None
    };

    // The original is called exactly once, with the original pointer.
    unsafe { (original)(packet) };

    if runtime_admission.is_none() ||
      capture.is_none() ||
      access_failed ||
      !handler.active.load(Ordering::Acquire) ||
      handler.registration.group.is_cancelled() ||
      !handler.runtime.is_active() ||
      !lease.as_ref().is_none_or(|lease| lease.policy_allowed())
    {
      return;
    }
    let Some(capture) = capture else {
      return;
    };
    let _ = handler
      .service
      .publish(notification_kind(), capture.content_finder_condition_id, None);
  }

  fn acquire_runtime_admission(handler: &DutyHandler) -> Option<AdmissionGuard> {
    let context = handler.runtime.context().ok()?;
    context.provider().acquire_admission().ok()
  }

  fn capture_packet(packet: *mut ContentsFinderNotificationPacket) -> Option<DutyReadyCapture> {
    if packet.is_null() {
      return None;
    }
    let mut bytes = [0u8; PACKET_SIZE];
    if !unsafe { read_current(packet as u64, &mut bytes) } {
      return None;
    }
    capture_packet_bytes(&bytes)
  }

  unsafe fn read_current(address: u64, output: &mut [u8]) -> bool {
    if address == 0 || output.is_empty() {
      return false;
    }
    let mut read = 0usize;
    unsafe {
      ReadProcessMemory(
        GetCurrentProcess(),
        address as *const c_void,
        output.as_mut_ptr() as *mut c_void,
        output.len(),
        Some(&mut read)
      )
      .is_ok() &&
        read == output.len()
    }
  }

  fn remember_original(original: Binding_f619f72999f5Fn) -> Result<(), &'static str> {
    match ORIGINAL.get() {
      Some(existing) if *existing as usize != original as usize => {
        Err("a different FFXIV duty-ready original trampoline is already retained")
      }
      Some(_) => Ok(()),
      None => ORIGINAL
        .set(original)
        .map_err(|_| "FFXIV duty-ready original trampoline publication raced")
    }
  }

  unsafe fn call_original_retained(packet: *mut ContentsFinderNotificationPacket) {
    let Some(original) = ORIGINAL.get().copied() else {
      stop_without_original();
    };
    unsafe { original(packet) }
  }

  fn stop_without_original() -> ! {
    log::error!("FFXIV duty-ready detour lost its retained original trampoline; stopping");
    std::process::abort()
  }
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub(crate) use native::{deactivate, try_install};

#[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
pub(crate) fn try_install(
  _runtime: Arc<FfxivNativeRuntime<'static>>,
  _service: Arc<NotificationService>,
  _group: HookGroup
) -> InstallOutcome {
  InstallOutcome::Absent
}

#[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
pub(crate) fn deactivate() {}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn ready_packet_maps_id_without_retaining_packet() {
    let mut bytes = [0u8; PACKET_SIZE];
    bytes[QUEUE_STATE_OFFSET] = READY_QUEUE_STATE;
    bytes[CONTENT_FINDER_CONDITION_ID_OFFSET..CONTENT_FINDER_CONDITION_ID_OFFSET + 2]
      .copy_from_slice(&0x1234u16.to_le_bytes());

    assert_eq!(
      capture_packet_bytes(&bytes),
      Some(DutyReadyCapture {
        content_finder_condition_id: 0x1234
      })
    );
  }

  #[test]
  fn non_ready_or_zero_id_is_not_published() {
    let mut bytes = [0u8; PACKET_SIZE];
    bytes[CONTENT_FINDER_CONDITION_ID_OFFSET..CONTENT_FINDER_CONDITION_ID_OFFSET + 2]
      .copy_from_slice(&1u16.to_le_bytes());
    assert_eq!(capture_packet_bytes(&bytes), None);

    bytes[QUEUE_STATE_OFFSET] = READY_QUEUE_STATE;
    bytes[CONTENT_FINDER_CONDITION_ID_OFFSET..CONTENT_FINDER_CONDITION_ID_OFFSET + 2].fill(0);
    assert_eq!(capture_packet_bytes(&bytes), None);
  }

  #[test]
  fn notification_kind_is_stable() {
    assert_eq!(
      notification_kind(),
      AnNotificationKindV1 {
        namespace: 0x4658_4956,
        value: 2,
        presence: andromeda_abi::notifications::AN_NOTIFICATION_KIND_PRESENCE_VALUE,
        reserved: 0
      }
    );
  }
}
