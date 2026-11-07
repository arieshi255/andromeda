//! Adapter-owned capture for the candidate `RaptureLogModule.PrintMessage` hook.
//!
//! This lane is deliberately separate from [`crate::chat`].  The native
//! callback is only a producer of bounded, copied opaque SeString bytes; it
//! does not infer player/world/HQ data and never calls a plugin or sheet API.

use std::{
  cell::Cell,
  ffi::c_void,
  panic::{AssertUnwindSafe, catch_unwind},
  sync::atomic::{AtomicBool, Ordering},
  sync::{Arc, Mutex, OnceLock}
};

use andromeda_abi::{
  AnStatus,
  chat::{
    AN_CHAT_ENCODING_OPAQUE_SESTRING, AN_CHAT_KIND_PRESENCE_VALUE, AN_CHAT_KIND_PROVENANCE_ADAPTER,
    AN_ENRICHED_CHAT_PRESENCE_MESSAGE, AN_ENRICHED_CHAT_PRESENCE_SENDER, AnEnrichedChatKindV1
  }
};
use andromeda_common::{
  adapters::{InterfaceProvider, InterfaceTable},
  chat::EnrichedChatService,
  services::{HookAccess, HookGroup, InstallError, InstalledHook, MinHookBackend, PublishError, install}
};
use andromeda_ffxiv_api::native::{
  chat_candidate::{Binding_bbac454dc957, Binding_bbac454dc957Fn},
  client::ui::misc::RaptureLogModule
};
use andromeda_native::support::{AdmissionGuard, NativeProvider};
use windows::Win32::System::{Diagnostics::Debug::ReadProcessMemory, Threading::GetCurrentProcess};

use crate::registry::{TargetResolution, VerifiedChatTarget};

const UTF8_STRING_HEADER_SIZE: usize = 0x20;
const MAX_UTF8_STRING_BYTES: usize = 16 * 1024;
/// FFXIV-owned numeric namespace for `LogInfo.Value & 0x7f` kinds.
pub(crate) const FFXIV_CHAT_KIND_NAMESPACE: u32 = 0x4658_4956;

static REGISTRATIONS: OnceLock<Mutex<Vec<Arc<IncomingRegistration>>>> = OnceLock::new();
static ORIGINAL: OnceLock<Binding_bbac454dc957Fn> = OnceLock::new();

thread_local! {
  static REENTRY: Cell<bool> = const { Cell::new(false) };
}

/// Stable provider published during adapter selection.  The host snapshots
/// interface providers before install_hooks; until the candidate hook is
/// actually installed, resolve must not expose a usable enriched table.
pub(crate) struct EnrichedChatInterface {
  service: Arc<EnrichedChatService>,
  installed: AtomicBool
}

impl EnrichedChatInterface {
  pub(crate) fn new(service: Arc<EnrichedChatService>) -> Arc<Self> {
    Arc::new(Self {
      service,
      installed: AtomicBool::new(false)
    })
  }

  pub(crate) fn mark_installed(&self) {
    self.installed.store(true, Ordering::Release);
  }

  pub(crate) fn deactivate(&self) {
    self.installed.store(false, Ordering::Release);
  }
}

impl InterfaceProvider for EnrichedChatInterface {
  fn resolve(&self, context: *mut c_void) -> Result<InterfaceTable, AnStatus> {
    if !self.installed.load(Ordering::Acquire) {
      return Err(andromeda_abi::AN_STATUS_NOT_FOUND);
    }
    self.service.resolve(context)
  }
}

#[derive(Debug, Eq, PartialEq)]
pub(crate) enum InstallOutcome {
  Absent,
  Installed,
  Local(String),
  Global(String)
}

#[derive(Debug)]
enum InstallFailure {
  Local(String),
  Global(String)
}

pub(crate) fn try_install(
  target: TargetResolution,
  service: Arc<EnrichedChatService>,
  group: HookGroup
) -> InstallOutcome {
  match target {
    TargetResolution::Absent => InstallOutcome::Absent,
    TargetResolution::Global(status) => InstallOutcome::Global(format!(
      "candidate FFXIV incoming chat target authority unavailable: status {status}"
    )),
    TargetResolution::Ready(target) => match unsafe { install_target(target, service, group) } {
      Ok(true) => InstallOutcome::Installed,
      Ok(false) => InstallOutcome::Absent,
      Err(InstallFailure::Local(error)) => InstallOutcome::Local(error),
      Err(InstallFailure::Global(error)) => InstallOutcome::Global(error)
    }
  }
}

pub(crate) fn deactivate() {
  let Some(registrations) = REGISTRATIONS.get() else {
    return;
  };
  let snapshot = match registrations.lock() {
    Ok(registrations) => registrations.clone(),
    Err(_) => {
      log::error!("FFXIV incoming chat registry was poisoned during deactivation; retained owners remain resident");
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

unsafe fn install_target(
  target: VerifiedChatTarget,
  service: Arc<EnrichedChatService>,
  group: HookGroup
) -> Result<bool, InstallFailure> {
  if target.address() == 0 || target.base() == 0 || target.size() == 0 || target.generation() == 0 {
    return Err(InstallFailure::Global(String::from(
      "candidate FFXIV incoming chat target metadata is invalid"
    )));
  }
  target
    .revalidate()
    .map_err(|_| InstallFailure::Global(String::from("candidate FFXIV incoming chat target is stale")))?;
  let runtime = target.runtime().ok_or_else(|| {
    InstallFailure::Global(String::from(
      "candidate FFXIV incoming chat target has no runtime owner"
    ))
  })?;
  let prepared = target.prepared_hook().ok_or_else(|| {
    InstallFailure::Global(String::from(
      "candidate FFXIV incoming chat target has no prepared hook"
    ))
  })?;
  let context = runtime
    .context()
    .map_err(|_| InstallFailure::Global(String::from("FFXIV incoming chat runtime context is inactive")))?;
  let registrations = REGISTRATIONS.get_or_init(|| Mutex::new(Vec::new()));
  {
    let current = registrations
      .lock()
      .map_err(|_| InstallFailure::Global(String::from("FFXIV incoming chat registry was poisoned")))?;
    match registration_decision(
      &current,
      target.address(),
      target.base(),
      target.size(),
      target.generation()
    ) {
      Ok(true) => return Ok(false),
      Ok(false) => {}
      Err(error) => return Err(InstallFailure::Global(error.to_owned()))
    }
  }
  let registration = Arc::new(IncomingRegistration {
    target: target.address(),
    base: target.base(),
    size: target.size(),
    generation: target.generation(),
    group: group.clone(),
    handler: OnceLock::new(),
    installed: OnceLock::new()
  });
  let registration_for_state = Arc::clone(&registration);
  let runtime_for_state = runtime.clone();
  let installed = unsafe {
    install::<_, _, _, _, _, Binding_bbac454dc957>(
      &group,
      &prepared,
      &context,
      target.module().cloned().ok_or_else(|| {
        InstallFailure::Global(String::from("candidate FFXIV incoming chat target has no module lease"))
      })?,
      Arc::new(MinHookBackend::<Binding_bbac454dc957Fn>::new()),
      runtime.clone(),
      incoming_chat_detour,
      move |access| {
        let original = access
          .enter()
          .map(|lease| lease.original())
          .expect("published incoming chat hook must retain its original trampoline");
        let original_ready = remember_original(original).is_ok();
        Arc::new(IncomingHandler {
          original,
          original_ready,
          service,
          runtime: runtime_for_state,
          registration: Some(registration_for_state.clone()),
          access: Some(access),
          active: Arc::new(AtomicBool::new(true))
        })
      },
      {
        let registration = Arc::clone(&registration);
        move |handler: Arc<IncomingHandler>| {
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
      registration
        .installed
        .set(installed)
        .map_err(|_| InstallFailure::Global(String::from("FFXIV incoming chat hook owner was already published")))?;
      if registration.group.is_cancelled() {
        if let Some(installed) = registration.installed.get() {
          installed.cancel();
        }
        return Err(InstallFailure::Local(String::from(
          "FFXIV incoming chat hook was cancelled during enable"
        )));
      }
      Ok(true)
    }
    Err(error) => {
      registration.group.cancel();
      if let Some(handler) = registration.handler.get() {
        handler.active.store(false, Ordering::Release);
      }
      Err(map_install_error(error))
    }
  }
}

fn map_install_error<BE: std::fmt::Debug, PE: std::fmt::Debug>(error: InstallError<BE, PE>) -> InstallFailure {
  match error {
    InstallError::Cancelled => InstallFailure::Local(String::from("incoming chat hook installation was cancelled")),
    InstallError::CreateNoChange(_) => InstallFailure::Local(String::from("incoming chat backend made no change")),
    InstallError::Enable(_) => InstallFailure::Local(String::from("incoming chat backend enable failed")),
    InstallError::Context(error) => InstallFailure::Global(format!("incoming chat hook context failed: {error:?}")),
    InstallError::ModuleMismatch |
    InstallError::TargetConflict |
    InstallError::GroupContextConflict |
    InstallError::ReservationExhausted |
    InstallError::CreateUncertain(_) |
    InstallError::Publish(_) |
    InstallError::PublishPanicked |
    InstallError::Revalidation(_) => {
      InstallFailure::Global(format!("incoming chat hook installation failed: {error:?}"))
    }
  }
}

fn registration_decision(
  current: &[Arc<IncomingRegistration>],
  address: u64,
  base: u64,
  size: u64,
  generation: u64
) -> Result<bool, &'static str> {
  if let Some(registration) = current.iter().find(|registration| !registration.group.is_cancelled()) {
    if registration.target == address &&
      registration.base == base &&
      registration.size == size &&
      registration.generation == generation
    {
      return Ok(true);
    }
    return Err("a different candidate FFXIV incoming chat generation is already registered");
  }
  if current.iter().any(|registration| registration.group.is_cancelled()) {
    return Err("a failed-resident FFXIV incoming chat registration blocks replacement");
  }
  if !current.is_empty() {
    return Err("a retained FFXIV incoming chat registration blocks replacement");
  }
  Ok(false)
}

fn remember_original(original: Binding_bbac454dc957Fn) -> Result<(), &'static str> {
  match ORIGINAL.get() {
    Some(existing) if *existing as usize != original as usize => {
      Err("a different incoming chat original trampoline is already retained")
    }
    Some(_) => Ok(()),
    None => ORIGINAL
      .set(original)
      .map_err(|_| "incoming chat original trampoline publication raced")
  }
}

struct IncomingRegistration {
  target: u64,
  base: u64,
  size: u64,
  generation: u64,
  group: HookGroup,
  handler: OnceLock<Arc<IncomingHandler>>,
  installed: OnceLock<InstalledHook<Binding_bbac454dc957Fn>>
}

struct IncomingHandler {
  original: Binding_bbac454dc957Fn,
  original_ready: bool,
  service: Arc<EnrichedChatService>,
  runtime: Arc<crate::native_runtime::FfxivNativeRuntime<'static>>,
  registration: Option<Arc<IncomingRegistration>>,
  access: Option<HookAccess<Binding_bbac454dc957Fn>>,
  active: Arc<AtomicBool>
}

unsafe extern "win64" fn incoming_chat_detour(
  receiver: *mut RaptureLogModule,
  log_info: u16,
  sender: *mut c_void,
  message: *mut c_void,
  timestamp_bits: u32,
  silent: u8
) -> u32 {
  let Some(registrations) = REGISTRATIONS.get() else {
    return unsafe { call_original_retained(receiver, log_info, sender, message, timestamp_bits, silent) };
  };
  let Ok(handler) = registrations.lock().map(|registrations| {
    registrations.iter().find_map(|registration| {
      let handler = registration.handler.get()?.clone();
      (handler.active.load(Ordering::Acquire) || registration.group.is_cancelled()).then_some(handler)
    })
  }) else {
    return unsafe { call_original_retained(receiver, log_info, sender, message, timestamp_bits, silent) };
  };
  let Some(handler) = handler else {
    return unsafe { call_original_retained(receiver, log_info, sender, message, timestamp_bits, silent) };
  };
  unsafe { dispatch(&handler, receiver, log_info, sender, message, timestamp_bits, silent) }
}

unsafe fn dispatch(
  handler: &IncomingHandler,
  receiver: *mut RaptureLogModule,
  log_info: u16,
  sender: *mut c_void,
  message: *mut c_void,
  timestamp_bits: u32,
  silent: u8
) -> u32 {
  let (lease, original, access_failed) = if let Some(access) = handler.access.as_ref() {
    match access.enter() {
      Some(lease) => {
        let original = lease.original();
        (Some(lease), original, false)
      }
      None if handler.original_ready && handler.registration.is_some() => (None, handler.original, true),
      None => stop_without_original()
    }
  } else {
    stop_without_original()
  };

  let reentry = ReentryGuard::enter();
  // Acquire the runtime gate before touching either native string or the
  // original. The guard intentionally remains alive through the original and
  // the post-original publication decision.
  let runtime_admission = handler.acquire_runtime_admission();
  let capture = if runtime_admission.is_some() &&
    !reentry.was_reentrant() &&
    handler.active.load(Ordering::Acquire) &&
    !access_failed &&
    lease.as_ref().is_none_or(|lease| lease.policy_allowed())
  {
    catch_unwind(AssertUnwindSafe(|| copy_utf8_pair(sender, message)))
      .ok()
      .flatten()
  } else {
    None
  };
  // The original is called exactly once, with every carrier untouched.
  let result = unsafe { (original)(receiver, log_info, sender, message, timestamp_bits, silent) };
  let group_allowed = handler
    .registration
    .as_ref()
    .is_none_or(|registration| !registration.group.is_cancelled());
  if runtime_admission.is_none() ||
    capture.is_none() ||
    reentry.was_reentrant() ||
    access_failed ||
    !handler.active.load(Ordering::Acquire) ||
    !group_allowed ||
    !handler.runtime.is_active() ||
    !lease.as_ref().is_none_or(|lease| lease.policy_allowed())
  {
    return result;
  }
  let Some((sender_bytes, message_bytes)) = capture else {
    return result;
  };
  let publish = || {
    if handler
      .registration
      .as_ref()
      .is_some_and(|registration| registration.group.is_cancelled()) ||
      !handler.active.load(Ordering::Acquire) ||
      !handler.runtime.is_active()
    {
      return false;
    }
    let kind = AnEnrichedChatKindV1 {
      namespace: FFXIV_CHAT_KIND_NAMESPACE,
      value: u32::from(log_info & 0x7f),
      provenance: AN_CHAT_KIND_PROVENANCE_ADAPTER,
      presence: AN_CHAT_KIND_PRESENCE_VALUE
    };
    handler
      .service
      .publish(
        kind,
        AN_ENRICHED_CHAT_PRESENCE_SENDER | AN_ENRICHED_CHAT_PRESENCE_MESSAGE,
        AN_CHAT_ENCODING_OPAQUE_SESTRING,
        &sender_bytes,
        AN_CHAT_ENCODING_OPAQUE_SESTRING,
        &message_bytes
      )
      .is_ok()
  };
  let _ = catch_unwind(AssertUnwindSafe(|| publish())).unwrap_or(false);
  result
}

impl IncomingHandler {
  fn acquire_runtime_admission(&self) -> Option<AdmissionGuard> {
    let Ok(context) = self.runtime.context() else {
      return None;
    };
    context.provider().acquire_admission().ok()
  }
}

struct ReentryGuard {
  was_reentrant: bool
}

impl ReentryGuard {
  fn enter() -> Self {
    let was_reentrant = REENTRY.with(|state| {
      let previous = state.get();
      state.set(true);
      previous
    });
    Self { was_reentrant }
  }

  fn was_reentrant(&self) -> bool {
    self.was_reentrant
  }
}

impl Drop for ReentryGuard {
  fn drop(&mut self) {
    REENTRY.with(|state| state.set(self.was_reentrant));
  }
}

fn stop_without_original() -> ! {
  log::error!("FFXIV incoming chat detour lost its retained original trampoline; stopping");
  std::process::abort()
}

unsafe fn call_original_retained(
  receiver: *mut RaptureLogModule,
  log_info: u16,
  sender: *mut c_void,
  message: *mut c_void,
  timestamp_bits: u32,
  silent: u8
) -> u32 {
  let Some(original) = ORIGINAL.get().copied() else {
    stop_without_original();
  };
  unsafe { original(receiver, log_info, sender, message, timestamp_bits, silent) }
}

struct Utf8Descriptor {
  string_ptr: u64,
  payload_len: usize
}

fn read_utf8_descriptor(address: *mut c_void) -> Option<Utf8Descriptor> {
  if address.is_null() {
    return None;
  }
  let mut header = [0u8; UTF8_STRING_HEADER_SIZE];
  if !unsafe { read_current(address as u64, &mut header) } {
    return None;
  }
  let string_ptr = u64::from_le_bytes(header[0..8].try_into().ok()?);
  let buffer_size = i64::from_le_bytes(header[8..16].try_into().ok()?);
  let buffer_used = i64::from_le_bytes(header[16..24].try_into().ok()?);
  let string_length = i64::from_le_bytes(header[24..32].try_into().ok()?);
  if string_ptr == 0 ||
    buffer_size < 1 ||
    buffer_used < 1 ||
    string_length < 0 ||
    buffer_used > buffer_size ||
    string_length > buffer_used ||
    string_length != buffer_used - 1
  {
    return None;
  }
  let capacity = usize::try_from(buffer_size).ok()?;
  let used = usize::try_from(buffer_used).ok()?;
  let payload_len = used.checked_sub(1)?;
  if capacity < used ||
    string_ptr.checked_add(payload_len as u64).is_none() ||
    string_ptr.checked_add(used as u64).is_none()
  {
    return None;
  }
  Some(Utf8Descriptor {
    string_ptr,
    payload_len
  })
}

fn copy_utf8_pair(sender: *mut c_void, message: *mut c_void) -> Option<(Vec<u8>, Vec<u8>)> {
  let sender = read_utf8_descriptor(sender)?;
  let message = read_utf8_descriptor(message)?;
  if sender.payload_len.checked_add(message.payload_len)? > MAX_UTF8_STRING_BYTES {
    return None;
  }
  let mut sender_bytes = vec![0u8; sender.payload_len];
  let mut message_bytes = vec![0u8; message.payload_len];
  if !sender_bytes.is_empty() && !unsafe { read_current(sender.string_ptr, &mut sender_bytes) } {
    return None;
  }
  if !message_bytes.is_empty() && !unsafe { read_current(message.string_ptr, &mut message_bytes) } {
    return None;
  }
  let mut sender_terminator = [0u8; 1];
  let mut message_terminator = [0u8; 1];
  if !unsafe {
    read_current(
      sender.string_ptr.checked_add(sender.payload_len as u64)?,
      &mut sender_terminator
    )
  } || !unsafe {
    read_current(
      message.string_ptr.checked_add(message.payload_len as u64)?,
      &mut message_terminator
    )
  } || sender_terminator[0] != 0 ||
    message_terminator[0] != 0
  {
    return None;
  }
  Some((sender_bytes, message_bytes))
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
