//! Verified FFXIV chat hook owned by the optional adapter.
mod families;
use families::{Access as ChatAccess, Installed as ChatInstalled, Original as ChatOriginal};

use std::{
  cell::Cell,
  ffi::c_void,
  panic::{AssertUnwindSafe, catch_unwind},
  sync::atomic::{AtomicBool, Ordering},
  sync::{Arc, Mutex, OnceLock}
};

use andromeda_abi::AnStatus;
use andromeda_common::adapters::{UiRequest, UiRequestSink};
use andromeda_common::commands::{CommandDispatchOutcome, CommandService};
#[cfg(test)]
use andromeda_common::services::{CreateError, HookBackend};
use andromeda_common::services::{
  HookAccess, HookCreationBackend, HookFn, HookGroup, InstallError, InstalledHook, MinHookBackend, PublishError,
  install, install_binding
};
use andromeda_ffxiv_api::native::bindings::{
  ShellCommandsTryInvokeDebugCommandBinding, ShellCommandsTryInvokeDebugCommandFn
};
use andromeda_ffxiv_api::native::client::system::string::Utf8String;
use andromeda_ffxiv_api::native::client::ui::UIModule;
use andromeda_ffxiv_api::native::component::shell::ShellCommands;
use andromeda_native::support::{ContextError, HookBinding, NativeProvider};
use windows::Win32::System::{Diagnostics::Debug::ReadProcessMemory, Threading::GetCurrentProcess};

use crate::registry::VerifiedChatTarget;

const MAX_COMMAND_PAYLOAD: usize = 4096;
const UTF8_STRING_HEADER_SIZE: usize = 0x20;

type ChatCommandFn = ShellCommandsTryInvokeDebugCommandFn;

/// A one-shot test-only backend override. The production path still selects
/// MinHook; tests can replace that typed backend for one install attempt and
/// therefore exercise the complete adapter installer without mutating a
/// native target or loading a fixture DLL.
#[cfg(test)]
#[derive(Clone, Copy)]
pub(crate) enum TestChatBackendFailure {
  CreateNoChange
}

#[cfg(test)]
static TEST_CHAT_BACKEND: OnceLock<Mutex<Option<TestChatBackendFailure>>> = OnceLock::new();

#[cfg(test)]
pub(crate) fn arm_test_chat_backend(failure: TestChatBackendFailure) {
  let slot = TEST_CHAT_BACKEND.get_or_init(|| Mutex::new(None));
  let mut slot = slot.lock().expect("test chat backend slot");
  assert!(slot.replace(failure).is_none(), "test chat backend is already armed");
}

#[cfg(test)]
fn take_test_chat_backend() -> Option<TestChatBackendFailure> {
  TEST_CHAT_BACKEND
    .get()
    .and_then(|slot| slot.lock().ok().and_then(|mut slot| slot.take()))
}

#[cfg(test)]
#[derive(Debug)]
#[allow(dead_code)]
enum TestChatBackendError {
  Controlled,
  MinHook(min_hook_rs::HookError)
}

#[cfg(test)]
struct TestChatBackend {
  failure: Option<TestChatBackendFailure>,
  min_hook: MinHookBackend<ChatCommandFn>
}

#[cfg(test)]
impl HookBackend for TestChatBackend {
  type Trampoline = ChatCommandFn;
  type Error = TestChatBackendError;

  fn disable(&self, target: u64) -> Result<(), Self::Error> {
    self.min_hook.disable(target).map_err(TestChatBackendError::MinHook)
  }

  fn remove(&self, target: u64) -> Result<(), Self::Error> {
    self.min_hook.remove(target).map_err(TestChatBackendError::MinHook)
  }
}

#[cfg(test)]
impl HookCreationBackend<ChatCommandFn> for TestChatBackend {
  unsafe fn create_disabled(
    &self,
    target: u64,
    detour: ChatCommandFn
  ) -> Result<ChatCommandFn, CreateError<Self::Error>> {
    if matches!(self.failure, Some(TestChatBackendFailure::CreateNoChange)) {
      return Err(CreateError::NoChange(TestChatBackendError::Controlled));
    }
    unsafe { self.min_hook.create_disabled(target, detour) }.map_err(|error| match error {
      CreateError::NoChange(error) => CreateError::NoChange(TestChatBackendError::MinHook(error)),
      CreateError::Uncertain(error) => CreateError::Uncertain(TestChatBackendError::MinHook(error))
    })
  }

  fn enable(&self, target: u64) -> Result<(), Self::Error> {
    self.min_hook.enable(target).map_err(TestChatBackendError::MinHook)
  }
}

#[cfg(test)]
fn chat_backend() -> Arc<TestChatBackend> {
  Arc::new(TestChatBackend {
    failure: take_test_chat_backend(),
    min_hook: MinHookBackend::new()
  })
}

#[cfg(not(test))]
fn chat_backend() -> Arc<MinHookBackend<ChatCommandFn>> {
  Arc::new(MinHookBackend::new())
}

/// The registry is only an ownership/admission snapshot.  Native operations
/// are always performed after this mutex has been dropped.
static CHAT_REGISTRATIONS: OnceLock<Mutex<Vec<Arc<ChatRegistration>>>> = OnceLock::new();
/// The detour is only enabled after this retained trampoline has been captured.
/// It is deliberately independent of the handler registry so registry failure
/// cannot turn an installed detour into a fabricated result.
static CHAT_ORIGINAL: OnceLock<ChatOriginal> = OnceLock::new();

thread_local! {
  static CHAT_REENTRY: Cell<bool> = const { Cell::new(false) };
}

pub(crate) fn try_install_verified_chat_hook(
  target: Result<VerifiedChatTarget, AnStatus>,
  ui: Arc<dyn UiRequestSink>,
  commands: Arc<CommandService>,
  group: HookGroup
) -> Result<bool, ChatInstallFailure> {
  install_decision(target, |target| unsafe { install_target(target, ui, commands, group) })
}

#[derive(Debug, Eq, PartialEq)]
pub(crate) enum ChatInstallFailure {
  /// The selected adapter remains valid, but this route cannot be published.
  Local(ChatRouteFailure),
  /// The target or shared native authority is no longer trustworthy.
  Global(ChatGlobalFailure)
}

#[derive(Debug, Eq, PartialEq)]
pub(crate) enum ChatRouteFailure {
  BackendCreateNoChange,
  BackendEnable,
  Cancelled
}

#[derive(Debug, Eq, PartialEq)]
pub(crate) enum ChatGlobalFailure {
  InvalidTargetMetadata,
  StaleMetadata,
  MissingRuntime,
  MissingPreparedHook,
  MissingModule,
  RuntimeContext,
  HookContext(ContextError),
  ModuleMismatch,
  TargetConflict,
  GroupContextConflict,
  ReservationExhausted,
  BackendCreateUncertain,
  HandlerPublication,
  Revalidation(ContextError),
  UnclassifiedPanic
}

impl ChatInstallFailure {
  pub(crate) fn is_local(&self) -> bool {
    matches!(self, Self::Local(_))
  }
}

/// Deactivate all generation-owned chat registrations.  The registry keeps
/// the handler allocations alive so a callback which won the admission race
/// can finish against its retained trampoline and module lease.
pub(crate) fn deactivate_chat_hooks() {
  let Some(registrations) = CHAT_REGISTRATIONS.get() else {
    return;
  };
  let snapshot = match registrations.lock() {
    Ok(registrations) => registrations.clone(),
    Err(_) => {
      log::error!("FFXIV chat hook registry was poisoned during deactivation; retained owners remain resident");
      return;
    }
  };
  // The registry guard is intentionally gone before cancellation or teardown.
  for registration in snapshot {
    registration.group.cancel();
    if let Some(handler) = registration.handler.get() {
      handler.active.store(false, Ordering::Release);
    }
    if let Some(installed) = registration.installed.get() {
      // Cancellation is callback-safe.  Do not disable/remove the native
      // backend from this path: deactivation may be requested reentrantly by
      // the original callback, and the failed-resident owner must remain live.
      installed.cancel();
    }
  }
}

fn install_decision<F>(target: Result<VerifiedChatTarget, AnStatus>, installer: F) -> Result<bool, ChatInstallFailure>
where
  F: FnOnce(VerifiedChatTarget) -> Result<bool, ChatInstallFailure>
{
  match target {
    Ok(target) => installer(target),
    Err(status) if status == andromeda_abi::AN_STATUS_NOT_READY => Ok(false),
    Err(_) => Err(ChatInstallFailure::Global(ChatGlobalFailure::RuntimeContext))
  }
}

unsafe fn install_target(
  target: VerifiedChatTarget,
  ui: Arc<dyn UiRequestSink>,
  commands: Arc<CommandService>,
  group: HookGroup
) -> Result<bool, ChatInstallFailure> {
  let runtime = target
    .runtime()
    .ok_or(ChatInstallFailure::Global(ChatGlobalFailure::MissingRuntime))?;
  match runtime.selected_families().implementation() {
    crate::profiles::NativeImplementation::Pinned => unsafe {
      install_family::<ShellCommandsTryInvokeDebugCommandBinding, _>(
        target,
        ui,
        commands,
        group,
        chat_backend(),
        chat_command_detour
      )
    },
    crate::profiles::NativeImplementation::Recovered33 { .. } => unsafe {
      install_family::<andromeda_ffxiv_api::native::recovered33::binding_metadata::Binding_fba0b11602ba, _>(
        target,
        ui,
        commands,
        group,
        Arc::new(MinHookBackend::new()),
        recovered33_detour
      )
    }
  }
}

unsafe fn install_family<B, C>(
  target: VerifiedChatTarget,
  ui: Arc<dyn UiRequestSink>,
  commands: Arc<CommandService>,
  group: HookGroup,
  backend: Arc<C>,
  detour: B::Function
) -> Result<bool, ChatInstallFailure>
where
  B: HookBinding,
  B::Function: HookFn,
  C: HookCreationBackend<B::Function>,
  ChatAccess: From<HookAccess<B::Function>>,
  ChatInstalled: From<InstalledHook<B::Function>>
{
  if target.address() == 0 || target.base() == 0 || target.size() == 0 || target.generation() == 0 {
    return Err(ChatInstallFailure::Global(ChatGlobalFailure::InvalidTargetMetadata));
  }
  target
    .revalidate()
    .map_err(|_| ChatInstallFailure::Global(ChatGlobalFailure::StaleMetadata))?;
  let runtime = target
    .runtime()
    .ok_or(ChatInstallFailure::Global(ChatGlobalFailure::MissingRuntime))?;
  let handler_runtime = runtime.clone();
  let prepared = target
    .prepared_hook()
    .ok_or(ChatInstallFailure::Global(ChatGlobalFailure::MissingPreparedHook))?;
  let context = runtime
    .context()
    .map_err(|_| ChatInstallFailure::Global(ChatGlobalFailure::RuntimeContext))?;
  let registrations = CHAT_REGISTRATIONS.get_or_init(|| Mutex::new(Vec::new()));
  {
    let current = registrations
      .lock()
      .map_err(|_| ChatInstallFailure::Global(ChatGlobalFailure::TargetConflict))?;
    match registration_decision(
      &current,
      target.address(),
      target.base(),
      target.size(),
      target.generation()
    ) {
      Ok(true) => return Ok(true),
      Ok(false) => {}
      Err(_) => return Err(ChatInstallFailure::Global(ChatGlobalFailure::TargetConflict))
    }
  }
  let registration = Arc::new(ChatRegistration {
    target: target.address(),
    base: target.base(),
    size: target.size(),
    generation: target.generation(),
    group: group.clone(),
    handler: OnceLock::new(),
    installed: OnceLock::new()
  });
  let registration_for_state = Arc::clone(&registration);
  let installed = unsafe {
    install_binding::<B, _, _, _, _>(
      &group,
      &prepared,
      &context,
      target
        .module()
        .cloned()
        .ok_or(ChatInstallFailure::Global(ChatGlobalFailure::MissingModule))?,
      backend,
      runtime.clone(),
      detour,
      move |access| {
        let access = ChatAccess::from(access);
        let original = access
          .enter()
          .map(|lease| lease.original())
          .expect("published chat hook must retain its original trampoline");
        let original_ready = remember_original(original).is_ok();
        Arc::new(ChatHandler {
          original,
          original_ready,
          ui,
          commands,
          admission: Arc::new(FfxivChatRuntimeAdmission {
            runtime: handler_runtime.clone()
          }),
          registration: Some(registration_for_state.clone()),
          access: Some(access),
          active: Arc::new(AtomicBool::new(true)),
          #[cfg(test)]
          test_access_failed: false
        })
      },
      {
        let registration = Arc::clone(&registration);
        move |handler: Arc<ChatHandler>| {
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
        .set(ChatInstalled::from(installed))
        .map_err(|_| ChatInstallFailure::Global(ChatGlobalFailure::TargetConflict))?;
      if registration.group.is_cancelled() {
        if let Some(installed) = registration.installed.get() {
          installed.cancel();
        }
        return Err(ChatInstallFailure::Local(ChatRouteFailure::Cancelled));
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

fn map_install_error<BE, PE>(error: InstallError<BE, PE>) -> ChatInstallFailure {
  match error {
    InstallError::Context(error) => ChatInstallFailure::Global(ChatGlobalFailure::HookContext(error)),
    InstallError::ModuleMismatch => ChatInstallFailure::Global(ChatGlobalFailure::ModuleMismatch),
    InstallError::TargetConflict => ChatInstallFailure::Global(ChatGlobalFailure::TargetConflict),
    InstallError::GroupContextConflict => ChatInstallFailure::Global(ChatGlobalFailure::GroupContextConflict),
    InstallError::ReservationExhausted => ChatInstallFailure::Global(ChatGlobalFailure::ReservationExhausted),
    InstallError::Cancelled => ChatInstallFailure::Local(ChatRouteFailure::Cancelled),
    InstallError::CreateNoChange(_) => ChatInstallFailure::Local(ChatRouteFailure::BackendCreateNoChange),
    InstallError::CreateUncertain(_) => ChatInstallFailure::Global(ChatGlobalFailure::BackendCreateUncertain),
    InstallError::Publish(_) => ChatInstallFailure::Global(ChatGlobalFailure::HandlerPublication),
    InstallError::PublishPanicked => ChatInstallFailure::Global(ChatGlobalFailure::UnclassifiedPanic),
    InstallError::Enable(_) => ChatInstallFailure::Local(ChatRouteFailure::BackendEnable),
    InstallError::Revalidation(error) => ChatInstallFailure::Global(ChatGlobalFailure::Revalidation(error))
  }
}

fn registration_decision(
  current: &[Arc<ChatRegistration>],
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
    return Err("a different verified FFXIV chat generation is already registered");
  }
  if current.iter().any(|registration| registration.group.is_cancelled()) {
    return Err("a failed-resident FFXIV chat registration blocks replacement");
  }
  if !current.is_empty() {
    return Err("a retained FFXIV chat registration blocks replacement");
  }
  Ok(false)
}

fn remember_original(original: ChatOriginal) -> Result<(), &'static str> {
  match CHAT_ORIGINAL.get() {
    Some(existing) if !existing.same(original) => Err("a different chat original trampoline is already retained"),
    Some(_) => Ok(()),
    None => CHAT_ORIGINAL
      .set(original)
      .map_err(|_| "chat original trampoline publication raced")
  }
}

unsafe fn call_original(original: ChatOriginal, this: *mut c_void, message: *const c_void, ui: *mut c_void) -> i32 {
  unsafe { original.call(this, message, ui) }
}

unsafe fn call_retained_original(this: *mut c_void, message: *const c_void, ui: *mut c_void) -> i32 {
  let Some(original) = CHAT_ORIGINAL.get().copied() else {
    log::error!("installed FFXIV chat detour has no retained original trampoline; stopping");
    std::process::abort();
  };
  unsafe { call_original(original, this, message, ui) }
}

fn stop_without_chat_original() -> ! {
  log::error!("FFXIV chat detour lost its retained original trampoline; stopping");
  std::process::abort()
}

struct ChatRegistration {
  target: u64,
  base: u64,
  size: u64,
  generation: u64,
  group: HookGroup,
  handler: OnceLock<Arc<ChatHandler>>,
  installed: OnceLock<ChatInstalled>
}

struct ChatHandler {
  original: ChatOriginal,
  original_ready: bool,
  ui: Arc<dyn UiRequestSink>,
  commands: Arc<CommandService>,
  admission: Arc<dyn ChatRuntimeAdmission>,
  // The registration retains InstalledHook, whose failed-resident owner keeps
  // the trampoline alive even when HookAccess cannot produce a lease.
  registration: Option<Arc<ChatRegistration>>,
  access: Option<ChatAccess>,
  active: Arc<AtomicBool>,
  #[cfg(test)]
  test_access_failed: bool
}

trait ChatRuntimeAdmission: Send + Sync {
  fn with_admission(&self, callback: &mut dyn FnMut() -> bool) -> bool;
}

struct FfxivChatRuntimeAdmission {
  runtime: Arc<crate::native_runtime::FfxivNativeRuntime<'static>>
}

impl ChatRuntimeAdmission for FfxivChatRuntimeAdmission {
  fn with_admission(&self, callback: &mut dyn FnMut() -> bool) -> bool {
    let Ok(context) = self.runtime.context() else {
      return false;
    };
    let Ok(_admission) = context.provider().acquire_admission() else {
      return false;
    };
    callback()
  }
}

unsafe extern "win64" fn chat_command_detour(
  this: *mut ShellCommands,
  message: *mut Utf8String,
  ui: *mut UIModule
) -> i32 {
  unsafe { dispatch_selected(this.cast(), message.cast_const().cast(), ui.cast()) }
}

unsafe extern "win64" fn recovered33_detour(
  this: *mut andromeda_ffxiv_api::native::recovered33::client::component::shell::ShellCommandsPrefix,
  message: *mut andromeda_ffxiv_api::native::recovered33::client::client::system::string::Utf8String,
  ui: *mut c_void
) -> i32 {
  unsafe { dispatch_selected(this.cast(), message.cast_const().cast(), ui) }
}

unsafe fn dispatch_selected(this: *mut c_void, message: *const c_void, ui: *mut c_void) -> i32 {
  let Some(registrations) = CHAT_REGISTRATIONS.get() else {
    return unsafe { call_retained_original(this, message, ui) };
  };
  let Ok(handler) = registrations.lock().map(|registrations| {
    registrations.iter().find_map(|registration| {
      let handler = registration.handler.get()?.clone();
      (handler.active.load(Ordering::Acquire) || registration.group.is_cancelled()).then_some(handler)
    })
  }) else {
    return unsafe { call_retained_original(this, message, ui) };
  };
  let Some(handler) = handler else {
    return unsafe { call_retained_original(this, message, ui) };
  };
  unsafe { dispatch_chat_command(&handler, this, message, ui) }
}

unsafe fn dispatch_chat_command(
  handler: &ChatHandler,
  this: *mut c_void,
  message: *const c_void,
  ui: *mut c_void
) -> i32 {
  let (lease, original, access_failed) = if let Some(access) = handler.access.as_ref() {
    match access.enter() {
      Some(lease) => {
        let original = lease.original();
        (Some(lease), original, false)
      }
      None if handler.original_ready && handler.registration.is_some() => (None, handler.original, true),
      None => stop_without_chat_original()
    }
  } else {
    #[cfg(test)]
    {
      if handler.test_access_failed {
        if !handler.original_ready {
          stop_without_chat_original();
        }
        (None, handler.original, true)
      } else {
        (None, handler.original, false)
      }
    }
    #[cfg(not(test))]
    {
      stop_without_chat_original()
    }
  };
  let guard = ChatReentryGuard::enter();
  let result = unsafe { call_original(original, this, message, ui) };
  if guard.was_reentrant() || result != -1 || access_failed {
    return result;
  }
  if !handler.active.load(Ordering::Acquire) || !lease.as_ref().is_none_or(|lease| lease.policy_allowed()) {
    return result;
  }
  let mut callback = || dispatch_post_original(handler, message);
  let handled = handler.admission.with_admission(&mut callback);
  if handled { 0 } else { result }
}

fn dispatch_post_original(handler: &ChatHandler, message: *const c_void) -> bool {
  catch_unwind(AssertUnwindSafe(|| unsafe {
    let Some(command) = parse_command(message) else {
      return false;
    };
    if command.token == "andromeda" {
      handler.ui.request(UiRequest::OpenMainWindow);
      true
    } else {
      matches!(
        handler.commands.dispatch_normalized(&command.token, &command.arguments),
        CommandDispatchOutcome::Consumed
      )
    }
  }))
  .unwrap_or(false)
}

struct ChatReentryGuard {
  was_reentrant: bool
}

impl ChatReentryGuard {
  fn enter() -> Self {
    let was_reentrant = CHAT_REENTRY.with(|state| {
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

impl Drop for ChatReentryGuard {
  fn drop(&mut self) {
    CHAT_REENTRY.with(|state| state.set(self.was_reentrant));
  }
}

struct ParsedCommand {
  token: String,
  arguments: String
}

unsafe fn parse_command(message: *const c_void) -> Option<ParsedCommand> {
  if message.is_null() {
    return None;
  }
  let mut header = [0u8; UTF8_STRING_HEADER_SIZE];
  if !unsafe { read_current(message as u64, &mut header) } {
    return None;
  }
  let string_ptr = u64::from_le_bytes(header[0..8].try_into().unwrap());
  let buffer_size = i64::from_le_bytes(header[8..16].try_into().unwrap());
  let buffer_used = i64::from_le_bytes(header[16..24].try_into().unwrap());
  if string_ptr == 0 || buffer_size < 1 || buffer_used < 1 || buffer_used > buffer_size {
    return None;
  }
  let Ok(buffer_used) = usize::try_from(buffer_used) else {
    return None;
  };
  if buffer_used > MAX_COMMAND_PAYLOAD + 1 {
    return None;
  }
  let mut bytes = [0u8; MAX_COMMAND_PAYLOAD + 1];
  if !unsafe { read_current(string_ptr, &mut bytes[..buffer_used]) } || bytes[buffer_used - 1] != 0 {
    return None;
  }
  let payload = &bytes[..buffer_used - 1];
  if payload
    .iter()
    .any(|byte| *byte == 0 || *byte == b'\r' || *byte == b'\n') ||
    std::str::from_utf8(payload).is_err()
  {
    return None;
  }
  if payload.first().copied() != Some(b'/') {
    return None;
  }
  let token_end = payload[1..]
    .iter()
    .position(|byte| matches!(*byte, b' ' | b'\t'))
    .map_or(payload.len(), |offset| offset + 1);
  let token = &payload[1..token_end];
  if token.is_empty() || token.len() > andromeda_abi::commands::COMMANDS_MAX_TOKEN_LEN {
    return None;
  }
  if token
    .iter()
    .any(|byte| !byte.is_ascii_alphanumeric() && *byte != b'_' && *byte != b'-')
  {
    return None;
  }
  let token = token.iter().map(|byte| byte.to_ascii_lowercase()).collect::<Vec<_>>();
  let token = String::from_utf8(token).ok()?;
  let arguments = if token_end == payload.len() {
    String::new()
  } else {
    std::str::from_utf8(&payload[token_end + 1..]).ok()?.to_owned()
  };
  Some(ParsedCommand { token, arguments })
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

#[cfg(test)]
mod tests {
  use super::*;
  use andromeda_abi::{
    AN_OK, AnStr,
    commands::{AnCommandInvocationV1, AnCommandsV1}
  };
  use andromeda_common::adapters::SessionAccess;
  use andromeda_common::services::{CommonServices, CreateError, HookBackend, HookCreationBackend};
  use andromeda_ffxiv_api::native::bindings::{
    SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_ENTRY, SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_IR_SHA256,
    SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_SOURCE_COMMIT, SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_SOURCE_MEMBER,
    SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_SPEC
  };
  use andromeda_native::support::{
    AbiContract, Admission, Binding, BindingEntry, BindingId, BindingKind, BindingProfile, BindingRoute, BindingSpec,
    CallingConvention, DirectRoute, HiddenReturn, LayoutContract, ModuleIdentity, NativeExecutionContext,
    NativeProvider, ProviderError, Signature, TargetDomain, ValueCarrier
  };
  use std::sync::{
    Arc, Mutex,
    atomic::{AtomicI32, AtomicUsize, Ordering}
  };

  static MOCK_RESULT: AtomicI32 = AtomicI32::new(-1);
  static MOCK_CALLS: AtomicUsize = AtomicUsize::new(0);
  static MOCK_THIS: AtomicUsize = AtomicUsize::new(0);
  static MOCK_MESSAGE: AtomicUsize = AtomicUsize::new(0);
  static MOCK_UI: AtomicUsize = AtomicUsize::new(0);
  static MOCK_NEST: AtomicUsize = AtomicUsize::new(0);
  static MOCK_NEST_RESULT: AtomicI32 = AtomicI32::new(0);
  static MOCK_HANDLER: AtomicUsize = AtomicUsize::new(0);
  static MOCK_CANCEL_GROUP: Mutex<Option<HookGroup>> = Mutex::new(None);
  static TEST_LOCK: Mutex<()> = Mutex::new(());
  static TEST_COMMANDS: OnceLock<Arc<CommandService>> = OnceLock::new();

  struct TestUi(AtomicUsize);

  struct TestSessions;
  impl SessionAccess for TestSessions {
    fn validate(&self, _: *mut c_void) -> Result<u64, AnStatus> {
      Ok(1)
    }
  }

  fn test_commands() -> Arc<CommandService> {
    TEST_COMMANDS
      .get_or_init(|| CommandService::new(andromeda_native::support::Admission::new(), Arc::new(TestSessions)).unwrap())
      .clone()
  }

  struct TestRuntimeAdmission {
    gate: Admission
  }

  impl ChatRuntimeAdmission for TestRuntimeAdmission {
    fn with_admission(&self, callback: &mut dyn FnMut() -> bool) -> bool {
      let Ok(_guard) = self.gate.admit() else {
        return false;
      };
      callback()
    }
  }

  fn test_admission() -> Arc<TestRuntimeAdmission> {
    Arc::new(TestRuntimeAdmission { gate: Admission::new() })
  }

  struct CommandCapture {
    token: Mutex<Vec<u8>>,
    arguments: Mutex<Vec<u8>>,
    thread: Mutex<Option<std::thread::ThreadId>>
  }

  unsafe extern "C" fn capture_command(userdata: *mut c_void, invocation: *const AnCommandInvocationV1) -> AnStatus {
    let capture = unsafe { &*(userdata as *const CommandCapture) };
    let invocation = unsafe { &*invocation };
    let token = unsafe { std::slice::from_raw_parts(invocation.token.ptr, invocation.token.len as usize) };
    let arguments = unsafe { std::slice::from_raw_parts(invocation.arguments.ptr, invocation.arguments.len as usize) };
    *capture.token.lock().unwrap() = token.to_vec();
    *capture.arguments.lock().unwrap() = arguments.to_vec();
    *capture.thread.lock().unwrap() = Some(std::thread::current().id());
    AN_OK
  }

  const TEST_ABI: AbiContract = AbiContract::new(
    CallingConvention::Win64,
    andromeda_native::support::ReceiverPlacement::None,
    HiddenReturn::None,
    &[],
    ValueCarrier::Integer(32)
  );
  const TEST_ENTRY: BindingEntry = BindingEntry::new(
    BindingId::new("adapter.chat.tests", "Chat", "invoke", "() -> i32"),
    TEST_ABI,
    LayoutContract::new(701, 4, 4, 4),
    BindingRoute::Direct(DirectRoute {
      module_id: 701,
      signature: Signature::new(b"CHAT", b"\x01\x01\x01\x01"),
      domain: TargetDomain::MainExecutable
    })
  );
  static TEST_PROFILE: BindingProfile = BindingProfile::new(701, &[TEST_ENTRY]);

  struct TestMarker;
  impl Binding for TestMarker {
    const SPEC: BindingSpec = BindingSpec::new(TEST_ENTRY.id, BindingKind::Direct, TEST_ENTRY.abi, TEST_ENTRY.layout);
  }

  struct TestProvider {
    identity: ModuleIdentity,
    generation: u64,
    target: u64,
    admission: Admission
  }

  impl NativeProvider for TestProvider {
    fn identity(&self) -> ModuleIdentity {
      self.identity
    }
    fn generation(&self) -> u64 {
      self.generation
    }
    fn read_exact(&self, _address: u64, _output: &mut [u8]) -> Result<(), ProviderError> {
      Ok(())
    }
    fn find_signature(&self, _signature: &Signature<'_>) -> Result<Vec<u64>, ProviderError> {
      Ok(vec![self.target])
    }
    fn is_readable(&self, _address: u64, _length: u64) -> bool {
      true
    }
    fn is_executable(&self, address: u64, _domain: TargetDomain) -> bool {
      address == self.target
    }
    fn binding_profile(&self) -> Result<&BindingProfile, ProviderError> {
      Ok(&TEST_PROFILE)
    }
    fn admit(&self) -> Result<andromeda_native::support::AdmissionGuard, ProviderError> {
      self.admission.admit().map_err(|_| ProviderError::Unavailable)
    }
  }

  struct TestBackend;
  impl HookBackend for TestBackend {
    type Trampoline = ChatCommandFn;
    type Error = &'static str;
    fn disable(&self, _target: u64) -> Result<(), Self::Error> {
      Ok(())
    }
    unsafe fn entry_quiescence(&self, _target: u64) -> Option<andromeda_native::lifecycle::EntryQuiescenceToken> {
      Some(unsafe { andromeda_native::lifecycle::EntryQuiescenceToken::from_backend_proof() })
    }
    fn remove(&self, _target: u64) -> Result<(), Self::Error> {
      Ok(())
    }
  }
  impl HookCreationBackend<ChatCommandFn> for TestBackend {
    unsafe fn create_disabled(
      &self,
      _target: u64,
      _detour: ChatCommandFn
    ) -> Result<ChatCommandFn, CreateError<Self::Error>> {
      Ok(mock_original)
    }
    fn enable(&self, _target: u64) -> Result<(), Self::Error> {
      Ok(())
    }
  }

  struct ReentrantUi {
    calls: AtomicUsize
  }

  impl UiRequestSink for ReentrantUi {
    fn request(&self, request: UiRequest) {
      if request == UiRequest::OpenMainWindow {
        self.calls.fetch_add(1, Ordering::AcqRel);
        deactivate_chat_hooks();
      }
    }
  }

  impl UiRequestSink for TestUi {
    fn request(&self, request: UiRequest) {
      if request == UiRequest::OpenMainWindow {
        self.0.fetch_add(1, Ordering::AcqRel);
      }
    }
  }

  unsafe extern "win64" fn mock_original(this: *mut ShellCommands, message: *mut Utf8String, ui: *mut UIModule) -> i32 {
    MOCK_CALLS.fetch_add(1, Ordering::AcqRel);
    MOCK_THIS.store(this as usize, Ordering::Release);
    MOCK_MESSAGE.store(message as usize, Ordering::Release);
    MOCK_UI.store(ui as usize, Ordering::Release);
    if MOCK_NEST.swap(0, Ordering::AcqRel) != 0 {
      let handler = MOCK_HANDLER.load(Ordering::Acquire) as *const ChatHandler;
      let nested = unsafe { dispatch_chat_command(&*handler, this.cast(), message.cast_const().cast(), ui.cast()) };
      MOCK_NEST_RESULT.store(nested, Ordering::Release);
    }
    if let Some(group) = MOCK_CANCEL_GROUP.lock().unwrap().take() {
      group.cancel();
    }
    MOCK_RESULT.load(Ordering::Acquire)
  }

  fn handler(ui: Arc<TestUi>, active: Arc<AtomicBool>) -> ChatHandler {
    handler_with_admission(ui, active, test_admission())
  }

  fn handler_with_admission(
    ui: Arc<TestUi>,
    active: Arc<AtomicBool>,
    admission: Arc<TestRuntimeAdmission>
  ) -> ChatHandler {
    ChatHandler {
      original: ChatOriginal::Pinned(mock_original),
      original_ready: true,
      ui,
      commands: test_commands(),
      admission,
      registration: None,
      access: None,
      active,
      test_access_failed: false
    }
  }

  #[test]
  fn canonical_raw_chat_abi_accepts_the_fixture_original() {
    let _original: ChatCommandFn = mock_original;
  }

  #[test]
  fn canonical_chat_binding_carries_spec_entry_and_source_provenance() {
    assert_eq!(
      SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_SPEC.id,
      SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_ENTRY.id
    );
    assert!(SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_SOURCE_MEMBER.contains("TryInvokeDebugCommand"));
    assert_eq!(SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_SOURCE_COMMIT.len(), 40);
    assert_eq!(SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_IR_SHA256.len(), 64);
  }

  #[test]
  fn callback_ui_deactivation_is_immediate_and_late_callback_is_original_only() {
    let _lock = TEST_LOCK.lock().unwrap();
    reset();
    let registrations = CHAT_REGISTRATIONS.get_or_init(|| Mutex::new(Vec::new()));
    registrations.lock().unwrap().clear();
    let group = HookGroup::new().unwrap();
    let registration = Arc::new(ChatRegistration {
      target: 0x1234,
      base: 0x1000,
      size: 0x2000,
      generation: 7,
      group,
      handler: OnceLock::new(),
      installed: OnceLock::new()
    });
    let ui = Arc::new(ReentrantUi {
      calls: AtomicUsize::new(0)
    });
    let handler = Arc::new(ChatHandler {
      original: ChatOriginal::Pinned(mock_original),
      original_ready: true,
      ui: ui.clone(),
      commands: test_commands(),
      admission: test_admission(),
      registration: None,
      access: None,
      active: Arc::new(AtomicBool::new(true)),
      test_access_failed: false
    });
    assert!(registration.handler.set(Arc::clone(&handler)).is_ok());
    registrations.lock().unwrap().push(Arc::clone(&registration));
    let (message, _payload) = make_message(b"/andromeda");
    assert_eq!(
      unsafe {
        chat_command_detour(
          std::ptr::null_mut(),
          message.as_ptr().cast_mut().cast(),
          std::ptr::null_mut()
        )
      },
      0
    );
    assert_eq!(ui.calls.load(Ordering::Acquire), 1);
    reset();
    assert_eq!(
      unsafe {
        chat_command_detour(
          std::ptr::null_mut(),
          message.as_ptr().cast_mut().cast(),
          std::ptr::null_mut()
        )
      },
      -1
    );
    assert_eq!(MOCK_CALLS.load(Ordering::Acquire), 1);
  }

  #[test]
  fn live_hook_lease_policy_is_reread_after_original_cancels_group() {
    let _lock = TEST_LOCK.lock().unwrap();
    reset();
    let services = CommonServices::new();
    let (metadata, module) = services.open_module_retained(901, "").unwrap();
    let provider = TestProvider {
      identity: ModuleIdentity {
        profile_id: TEST_PROFILE.profile_id,
        module_id: 701,
        image_base: metadata.base,
        image_size: metadata.size
      },
      generation: metadata.generation,
      target: metadata.base,
      admission: Admission::new()
    };
    let context = unsafe { NativeExecutionContext::new(&provider) };
    let prepared = context.prepare_hook::<TestMarker>(None).unwrap();
    let group = HookGroup::new().unwrap();
    *MOCK_CANCEL_GROUP.lock().unwrap() = Some(group.clone());
    let access_slot = Arc::new(Mutex::new(None::<HookAccess<ChatCommandFn>>));
    let access_for_state = Arc::clone(&access_slot);
    let installed = unsafe {
      install::<TestBackend, _, _, _, _, TestMarker>(
        &group,
        &prepared,
        &context,
        module,
        Arc::new(TestBackend),
        Arc::new(()),
        chat_command_detour,
        move |access| {
          *access_for_state.lock().unwrap() = Some(access.clone());
          Arc::new(())
        },
        |_| Ok(())
      )
    }
    .unwrap();
    let sink = Arc::new(TestUi(AtomicUsize::new(0)));
    let handler = handler(sink.clone(), Arc::new(AtomicBool::new(true)));
    let access = access_slot.lock().unwrap().take().unwrap();
    let handler = ChatHandler {
      access: Some(ChatAccess::from(access)),
      ..handler
    };
    let (message, _payload) = make_message(b"/andromeda");
    assert_eq!(
      unsafe {
        dispatch_chat_command(
          &handler,
          std::ptr::null_mut(),
          message.as_ptr().cast(),
          std::ptr::null_mut()
        )
      },
      -1
    );
    assert_eq!(MOCK_CALLS.load(Ordering::Acquire), 1);
    assert_eq!(sink.0.load(Ordering::Acquire), 0);
    drop(installed);
  }

  #[test]
  fn exact_generation_is_idempotent_but_second_generation_is_blocked() {
    let _lock = TEST_LOCK.lock().unwrap();
    let group = HookGroup::new().unwrap();
    let registration = Arc::new(ChatRegistration {
      target: 0x1234,
      base: 0x1000,
      size: 0x2000,
      generation: 7,
      group,
      handler: OnceLock::new(),
      installed: OnceLock::new()
    });
    assert_eq!(
      registration_decision(&[Arc::clone(&registration)], 0x1234, 0x1000, 0x2000, 7),
      Ok(true)
    );
    assert_eq!(
      registration_decision(&[registration], 0x1234, 0x1000, 0x2000, 8),
      Err("a different verified FFXIV chat generation is already registered")
    );
  }

  fn raw_message(payload: Vec<u8>, buffer_size: i64, buffer_used: i64) -> (Box<[u8; 0x20]>, Vec<u8>) {
    let pointer = payload.as_ptr() as u64;
    let mut message = Box::new([0u8; 0x20]);
    message[0..8].copy_from_slice(&pointer.to_le_bytes());
    message[8..16].copy_from_slice(&buffer_size.to_le_bytes());
    message[16..24].copy_from_slice(&buffer_used.to_le_bytes());
    message[24..32].copy_from_slice(&1i64.to_le_bytes());
    (message, payload)
  }

  fn make_message(command: &[u8]) -> (Box<[u8; 0x20]>, Vec<u8>) {
    let mut payload = command.to_vec();
    payload.push(0);
    raw_message(payload, command.len() as i64 + 1, command.len() as i64 + 1)
  }

  fn reset() {
    MOCK_RESULT.store(-1, Ordering::Release);
    MOCK_CALLS.store(0, Ordering::Release);
    MOCK_THIS.store(0, Ordering::Release);
    MOCK_MESSAGE.store(0, Ordering::Release);
    MOCK_UI.store(0, Ordering::Release);
    MOCK_NEST.store(0, Ordering::Release);
    MOCK_NEST_RESULT.store(0, Ordering::Release);
    MOCK_HANDLER.store(0, Ordering::Release);
    MOCK_CANCEL_GROUP.lock().unwrap().take();
  }

  fn assert_forwarded(
    handler: &ChatHandler,
    message: *const c_void,
    this: *mut c_void,
    ui: *mut c_void,
    sink: &TestUi
  ) {
    let result = unsafe { dispatch_chat_command(handler, this, message, ui) };
    assert_eq!(result, -1);
    assert_eq!(MOCK_CALLS.load(Ordering::Acquire), 1);
    assert_eq!(MOCK_THIS.load(Ordering::Acquire), this as usize);
    assert_eq!(MOCK_MESSAGE.load(Ordering::Acquire), message as usize);
    assert_eq!(MOCK_UI.load(Ordering::Acquire), ui as usize);
    assert_eq!(sink.0.load(Ordering::Acquire), 0);
  }

  #[test]
  fn matching_command_consumes_only_unknown_original_result_and_preserves_args() {
    let _lock = TEST_LOCK.lock().unwrap();
    reset();
    let sink = Arc::new(TestUi(AtomicUsize::new(0)));
    let active = Arc::new(AtomicBool::new(true));
    let handler = handler(sink.clone(), active);
    let (message, payload) = make_message(b"/AnDroMeDa args");
    let this = 0x1234usize as *mut c_void;
    let ui = 0x5678usize as *mut c_void;
    let result = unsafe { dispatch_chat_command(&handler, this, message.as_ptr().cast(), ui) };
    assert_eq!(result, 0);
    assert_eq!(MOCK_CALLS.load(Ordering::Acquire), 1);
    assert_eq!(MOCK_THIS.load(Ordering::Acquire), this as usize);
    assert_eq!(MOCK_MESSAGE.load(Ordering::Acquire), message.as_ptr() as usize);
    assert_eq!(MOCK_UI.load(Ordering::Acquire), ui as usize);
    assert_eq!(sink.0.load(Ordering::Acquire), 1);
    assert!(!payload.is_empty());
  }

  #[test]
  fn parser_copies_canonical_token_and_exact_argument_tail() {
    let _lock = TEST_LOCK.lock().unwrap();
    let (message, payload) = make_message(b"/MiXeD\t  exact bytes: [a=b]  ");
    let parsed = unsafe { parse_command(message.as_ptr().cast()) }.expect("valid command");
    drop(payload);
    assert_eq!(parsed.token, "mixed");
    assert_eq!(parsed.arguments, "  exact bytes: [a=b]  ");
  }

  #[test]
  fn generic_command_is_consumed_synchronously_with_copied_arguments() {
    let _lock = TEST_LOCK.lock().unwrap();
    reset();
    let commands = CommandService::new(Admission::new(), Arc::new(TestSessions)).unwrap();
    let context = 0x7a11usize as *mut c_void;
    commands.bind_session(1, context as usize).unwrap();
    assert_eq!(commands.activate_session(1), AN_OK);
    let table = commands.interface_publication().provider.resolve(context).unwrap();
    let table = unsafe { &*(table.as_ptr() as *const AnCommandsV1) };
    let capture = Box::new(CommandCapture {
      token: Mutex::new(Vec::new()),
      arguments: Mutex::new(Vec::new()),
      thread: Mutex::new(None)
    });
    let capture_pointer = (&*capture) as *const CommandCapture as *mut c_void;
    let name = b"mixed";
    let mut subscription = Default::default();
    assert_eq!(
      unsafe {
        (table.register_command.unwrap())(
          context,
          AnStr {
            ptr: name.as_ptr(),
            len: name.len() as u64
          },
          Some(capture_command),
          capture_pointer,
          &mut subscription,
          std::mem::size_of_val(&subscription) as u32
        )
      },
      AN_OK
    );
    let sink = Arc::new(TestUi(AtomicUsize::new(0)));
    let handler = ChatHandler {
      original: ChatOriginal::Pinned(mock_original),
      original_ready: true,
      ui: sink,
      commands,
      admission: test_admission(),
      registration: None,
      access: None,
      active: Arc::new(AtomicBool::new(true)),
      test_access_failed: false
    };
    let (message, payload) = make_message(b"/MiXeD\t  exact bytes: [a=b]  ");
    assert_eq!(
      unsafe {
        dispatch_chat_command(
          &handler,
          std::ptr::null_mut(),
          message.as_ptr().cast(),
          std::ptr::null_mut()
        )
      },
      0
    );
    drop(payload);
    assert_eq!(*capture.token.lock().unwrap(), b"mixed");
    assert_eq!(*capture.arguments.lock().unwrap(), b"  exact bytes: [a=b]  ");
    assert_eq!(*capture.thread.lock().unwrap(), Some(std::thread::current().id()));
    handler.commands.close_session(1);
    assert_eq!(unsafe { (table.release.unwrap())(context, subscription) }, AN_OK);
    drop(capture);
  }

  #[test]
  fn successful_bare_and_tab_commands_are_idempotent_and_ignore_args() {
    let _lock = TEST_LOCK.lock().unwrap();
    reset();
    let sink = Arc::new(TestUi(AtomicUsize::new(0)));
    let handler = handler(sink.clone(), Arc::new(AtomicBool::new(true)));
    let (bare, bare_bytes) = make_message(b"/andromeda");
    assert_eq!(
      unsafe {
        dispatch_chat_command(
          &handler,
          std::ptr::null_mut(),
          bare.as_ptr().cast(),
          std::ptr::null_mut()
        )
      },
      0
    );
    assert_eq!(
      unsafe {
        dispatch_chat_command(
          &handler,
          std::ptr::null_mut(),
          bare.as_ptr().cast(),
          std::ptr::null_mut()
        )
      },
      0
    );
    assert_eq!(MOCK_CALLS.load(Ordering::Acquire), 2);
    assert_eq!(sink.0.load(Ordering::Acquire), 2);
    assert!(!bare_bytes.is_empty());

    reset();
    let (tabbed, tabbed_bytes) = make_message(b"/ANDROMEDA\tignored arguments");
    assert_eq!(
      unsafe {
        dispatch_chat_command(
          &handler,
          std::ptr::null_mut(),
          tabbed.as_ptr().cast(),
          std::ptr::null_mut()
        )
      },
      0
    );
    assert_eq!(MOCK_CALLS.load(Ordering::Acquire), 1);
    assert_eq!(sink.0.load(Ordering::Acquire), 3);
    assert!(!tabbed_bytes.is_empty());
  }

  #[test]
  fn prefixes_malformed_strings_and_unreadable_inputs_forward_unknown_once() {
    let _lock = TEST_LOCK.lock().unwrap();
    let sink = Arc::new(TestUi(AtomicUsize::new(0)));
    let handler = handler(sink.clone(), Arc::new(AtomicBool::new(true)));
    let this = 0x1234usize as *mut c_void;
    let ui = 0x5678usize as *mut c_void;
    let run = |message: *const c_void| {
      reset();
      assert_forwarded(&handler, message, this, ui, &sink);
    };

    let (message, bytes) = make_message(b"/andromedax");
    run(message.as_ptr().cast());
    assert!(!bytes.is_empty());
    let (message, bytes) = make_message(b"ordinary text");
    run(message.as_ptr().cast());
    assert!(!bytes.is_empty());
    let (message, bytes) = raw_message(b"/andromeda".to_vec(), 10, 10);
    run(message.as_ptr().cast());
    assert!(!bytes.is_empty());
    let (message, bytes) = raw_message(
      vec![b'/', b'a', b'n', b'd', b'r', b'o', b'm', b'e', b'd', b'a', 0xff, 0],
      12,
      12
    );
    run(message.as_ptr().cast());
    assert!(!bytes.is_empty());
    let (message, bytes) = raw_message(b"/andromeda\0x\0".to_vec(), 13, 13);
    run(message.as_ptr().cast());
    assert!(!bytes.is_empty());
    let (message, bytes) = raw_message(b"/andromeda\0".to_vec(), 11, 0);
    run(message.as_ptr().cast());
    assert!(!bytes.is_empty());
    let (message, bytes) = raw_message(b"/andromeda\0".to_vec(), 11, -1);
    run(message.as_ptr().cast());
    assert!(!bytes.is_empty());
    let (message, bytes) = raw_message(b"/andromeda\0".to_vec(), 1, 11);
    run(message.as_ptr().cast());
    assert!(!bytes.is_empty());
    let payload = vec![b'a'; MAX_COMMAND_PAYLOAD + 2];
    let (message, bytes) = raw_message(
      payload,
      (MAX_COMMAND_PAYLOAD + 2) as i64,
      (MAX_COMMAND_PAYLOAD + 2) as i64
    );
    run(message.as_ptr().cast());
    assert!(!bytes.is_empty());
    run(std::ptr::null());
    run(1usize as *const c_void);
  }

  #[test]
  fn prehandled_results_never_consume_commands() {
    let _lock = TEST_LOCK.lock().unwrap();
    reset();
    let sink = Arc::new(TestUi(AtomicUsize::new(0)));
    let handler = handler(sink.clone(), Arc::new(AtomicBool::new(true)));
    MOCK_RESULT.store(0, Ordering::Release);
    let (message, payload) = make_message(b"/andromeda");
    assert_eq!(
      unsafe {
        dispatch_chat_command(
          &handler,
          std::ptr::null_mut(),
          message.as_ptr().cast(),
          std::ptr::null_mut()
        )
      },
      0
    );
    assert_eq!(MOCK_CALLS.load(Ordering::Acquire), 1);
    assert_eq!(sink.0.load(Ordering::Acquire), 0);
    assert!(!payload.is_empty());

    reset();
    MOCK_RESULT.store(-2, Ordering::Release);
    let (message, payload) = make_message(b"/andromeda");
    assert_eq!(
      unsafe {
        dispatch_chat_command(
          &handler,
          std::ptr::null_mut(),
          message.as_ptr().cast(),
          std::ptr::null_mut()
        )
      },
      -2
    );
    assert_eq!(MOCK_CALLS.load(Ordering::Acquire), 1);
    assert_eq!(sink.0.load(Ordering::Acquire), 0);
    assert!(!payload.is_empty());
  }

  #[test]
  fn revoked_provider_forwards_unknown_command_without_plugin_dispatch() {
    let _lock = TEST_LOCK.lock().unwrap();
    reset();
    let sink = Arc::new(TestUi(AtomicUsize::new(0)));
    let admission = test_admission();
    let handler = handler_with_admission(sink.clone(), Arc::new(AtomicBool::new(true)), admission.clone());
    admission.gate.close();
    let (message, payload) = make_message(b"/not_registered args");
    assert_eq!(
      unsafe {
        dispatch_chat_command(
          &handler,
          std::ptr::null_mut(),
          message.as_ptr().cast(),
          std::ptr::null_mut()
        )
      },
      -1
    );
    assert_eq!(MOCK_CALLS.load(Ordering::Acquire), 1);
    assert_eq!(sink.0.load(Ordering::Acquire), 0);
    assert!(!payload.is_empty());
  }

  #[test]
  fn failed_hook_access_falls_back_to_original_once_without_callback() {
    let _lock = TEST_LOCK.lock().unwrap();
    reset();
    let sink = Arc::new(TestUi(AtomicUsize::new(0)));
    let mut handler = handler(sink.clone(), Arc::new(AtomicBool::new(true)));
    handler.test_access_failed = true;
    let (message, payload) = make_message(b"/andromeda");
    assert_eq!(
      unsafe {
        dispatch_chat_command(
          &handler,
          std::ptr::null_mut(),
          message.as_ptr().cast(),
          std::ptr::null_mut()
        )
      },
      -1
    );
    assert_eq!(MOCK_CALLS.load(Ordering::Acquire), 1);
    assert_eq!(sink.0.load(Ordering::Acquire), 0);
    assert!(!payload.is_empty());
  }

  #[test]
  fn unavailable_gate_does_not_invoke_installer_and_other_errors_propagate() {
    let _lock = TEST_LOCK.lock().unwrap();
    let calls = AtomicUsize::new(0);
    let result = install_decision(Err(andromeda_abi::AN_STATUS_NOT_READY), |_| {
      calls.fetch_add(1, Ordering::AcqRel);
      Ok(true)
    });
    assert_eq!(result, Ok(false));
    assert_eq!(calls.load(Ordering::Acquire), 0);

    let result = install_decision(Err(andromeda_abi::AN_STATUS_FAULT), |_| {
      calls.fetch_add(1, Ordering::AcqRel);
      Ok(true)
    });
    assert!(result.is_err());
    assert_eq!(calls.load(Ordering::Acquire), 0);
  }

  #[test]
  fn route_local_backend_failure_is_typed_and_cancels_only_its_group() {
    let _lock = TEST_LOCK.lock().unwrap();
    let group = HookGroup::new().unwrap();
    let failure = map_install_error(InstallError::<(), ()>::Enable(()));
    assert_eq!(failure, ChatInstallFailure::Local(ChatRouteFailure::BackendEnable));
    assert!(failure.is_local());
    group.cancel();
    assert!(group.is_cancelled());

    let global = map_install_error(InstallError::<(), ()>::ModuleMismatch);
    assert_eq!(global, ChatInstallFailure::Global(ChatGlobalFailure::ModuleMismatch));
    assert!(!global.is_local());

    assert_eq!(
      map_install_error(InstallError::<(), ()>::CreateUncertain(())),
      ChatInstallFailure::Global(ChatGlobalFailure::BackendCreateUncertain)
    );
    assert_eq!(
      map_install_error(InstallError::<(), PublishError>::Publish(PublishError)),
      ChatInstallFailure::Global(ChatGlobalFailure::HandlerPublication)
    );
  }

  #[test]
  fn nested_reentry_calls_original_but_never_nested_handler() {
    let _lock = TEST_LOCK.lock().unwrap();
    reset();
    let sink = Arc::new(TestUi(AtomicUsize::new(0)));
    let handler = handler(sink.clone(), Arc::new(AtomicBool::new(true)));
    MOCK_HANDLER.store((&handler as *const ChatHandler) as usize, Ordering::Release);
    MOCK_NEST.store(1, Ordering::Release);
    let (message, payload) = make_message(b"/andromeda");
    let result = unsafe {
      dispatch_chat_command(
        &handler,
        std::ptr::null_mut(),
        message.as_ptr().cast(),
        std::ptr::null_mut()
      )
    };
    assert_eq!(result, 0);
    assert_eq!(MOCK_CALLS.load(Ordering::Acquire), 2);
    assert_eq!(MOCK_NEST_RESULT.load(Ordering::Acquire), -1);
    assert_eq!(sink.0.load(Ordering::Acquire), 1);
    assert!(!payload.is_empty());
  }

  #[test]
  fn deactivated_handler_forwards_unknown_command_without_new_ui_request() {
    let _lock = TEST_LOCK.lock().unwrap();
    reset();
    let sink = Arc::new(TestUi(AtomicUsize::new(0)));
    let active = Arc::new(AtomicBool::new(true));
    let handler = handler(sink.clone(), active.clone());
    let (message, payload) = make_message(b"/andromeda");
    assert_eq!(
      unsafe {
        dispatch_chat_command(
          &handler,
          std::ptr::null_mut(),
          message.as_ptr().cast(),
          std::ptr::null_mut()
        )
      },
      0
    );
    assert_eq!(sink.0.load(Ordering::Acquire), 1);
    active.store(false, Ordering::Release);
    reset();
    assert_eq!(
      unsafe {
        dispatch_chat_command(
          &handler,
          std::ptr::null_mut(),
          message.as_ptr().cast(),
          std::ptr::null_mut()
        )
      },
      -1
    );
    assert_eq!(MOCK_CALLS.load(Ordering::Acquire), 1);
    assert_eq!(sink.0.load(Ordering::Acquire), 1);
    assert!(!payload.is_empty());
  }
}

#[cfg(all(test, target_arch = "x86_64", target_os = "windows"))]
#[path = "chat/integration_tests.rs"]
mod integration_tests;

#[cfg(test)]
#[path = "chat/se_string_fixture.rs"]
mod se_string_fixture;
