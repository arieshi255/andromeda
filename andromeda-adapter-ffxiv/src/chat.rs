//! Verified FFXIV chat hook owned by the optional adapter.

use std::{
  cell::Cell,
  ffi::c_void,
  panic::{AssertUnwindSafe, catch_unwind},
  sync::atomic::{AtomicBool, Ordering},
  sync::{Arc, Mutex, OnceLock}
};

use andromeda_abi::AnStatus;
use andromeda_common::adapters::{UiRequest, UiRequestSink};
use andromeda_common::services::{HookAccess, HookGroup, InstalledHook, MinHookBackend, PublishError, install};
use andromeda_ffxiv_api::native::bindings::{
  ShellCommandsTryInvokeDebugCommandBinding, ShellCommandsTryInvokeDebugCommandFn
};
use andromeda_ffxiv_api::native::client::system::string::Utf8String;
use andromeda_ffxiv_api::native::client::ui::UIModule;
use andromeda_ffxiv_api::native::component::shell::ShellCommands;
use windows::Win32::System::{Diagnostics::Debug::ReadProcessMemory, Threading::GetCurrentProcess};

use crate::registry::VerifiedChatTarget;

const COMMAND: &[u8] = b"/andromeda";
const MAX_COMMAND_PAYLOAD: usize = 4096;
const UTF8_STRING_HEADER_SIZE: usize = 0x20;

type ChatCommandFn = ShellCommandsTryInvokeDebugCommandFn;

/// The registry is only an ownership/admission snapshot.  Native operations
/// are always performed after this mutex has been dropped.
static CHAT_REGISTRATIONS: OnceLock<Mutex<Vec<Arc<ChatRegistration>>>> = OnceLock::new();

thread_local! {
  static CHAT_REENTRY: Cell<bool> = const { Cell::new(false) };
}

pub(crate) fn try_install_verified_chat_hook(
  target: Result<VerifiedChatTarget, AnStatus>,
  ui: Arc<dyn UiRequestSink>,
  group: HookGroup
) -> Result<bool, String> {
  install_decision(target, |target| unsafe { install_target(target, ui, group) })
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
    Err(_) => return
  };
  // The registry guard is intentionally gone before cancellation or teardown.
  for registration in snapshot {
    registration.group.cancel();
    if let Some(handler) = registration.handler.get() {
      handler.active.store(false, Ordering::Release);
    }
    if let Some(installed) = registration.installed.get() {
      let _ = installed.teardown();
    }
  }
}

fn install_decision<F>(target: Result<VerifiedChatTarget, AnStatus>, installer: F) -> Result<bool, String>
where
  F: FnOnce(VerifiedChatTarget) -> Result<bool, String>
{
  match target {
    Ok(target) => installer(target),
    Err(status) if status == andromeda_abi::AN_STATUS_NOT_READY => Ok(false),
    Err(status) => Err(format!("verified FFXIV chat target unavailable: status {status}"))
  }
}

unsafe fn install_target(
  target: VerifiedChatTarget,
  ui: Arc<dyn UiRequestSink>,
  group: HookGroup
) -> Result<bool, String> {
  if target.address() == 0 || target.base() == 0 || target.size() == 0 || target.generation() == 0 {
    return Err(String::from("verified FFXIV chat target metadata is invalid"));
  }
  target
    .revalidate()
    .map_err(|_| String::from("verified FFXIV chat target is stale"))?;
  let runtime = target
    .runtime()
    .ok_or_else(|| String::from("verified FFXIV chat target has no runtime owner"))?;
  let prepared = target
    .prepared_hook()
    .ok_or_else(|| String::from("verified FFXIV chat target has no prepared hook"))?;
  let context = runtime
    .context()
    .map_err(|_| String::from("FFXIV chat runtime context is inactive"))?;
  let registrations = CHAT_REGISTRATIONS.get_or_init(|| Mutex::new(Vec::new()));
  {
    let current = registrations
      .lock()
      .map_err(|_| String::from("FFXIV chat handler registry was poisoned"))?;
    match registration_decision(
      &current,
      target.address(),
      target.base(),
      target.size(),
      target.generation()
    ) {
      Ok(true) => return Ok(true),
      Ok(false) => {}
      Err(error) => return Err(error.to_owned())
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
  let detour: ChatCommandFn = chat_command_detour;
  let installed = unsafe {
    install::<_, _, _, _, _, ShellCommandsTryInvokeDebugCommandBinding>(
      &group,
      &prepared,
      &context,
      target
        .module()
        .cloned()
        .ok_or_else(|| String::from("verified FFXIV chat target has no module lease"))?,
      Arc::new(MinHookBackend::<ChatCommandFn>::new()),
      runtime.clone(),
      detour,
      move |access| {
        Arc::new(ChatHandler {
          #[cfg(test)]
          original: access
            .enter()
            .expect("published hook state retains its original")
            .original(),
          ui,
          access: Some(access),
          active: Arc::new(AtomicBool::new(true))
        })
      },
      {
        let registration = Arc::clone(&registration);
        move |handler| {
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
        .map_err(|_| String::from("FFXIV chat hook owner was already published"))?;
      if registration.group.is_cancelled() {
        if let Some(installed) = registration.installed.get() {
          let _ = installed.teardown();
        }
        return Err(String::from("FFXIV chat hook was cancelled during enable"));
      }
      Ok(true)
    }
    Err(error) => {
      registration.group.cancel();
      if let Some(handler) = registration.handler.get() {
        handler.active.store(false, Ordering::Release);
      }
      Err(format!("failed to install verified FFXIV chat hook: {error:?}"))
    }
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

struct ChatRegistration {
  target: u64,
  base: u64,
  size: u64,
  generation: u64,
  group: HookGroup,
  handler: OnceLock<Arc<ChatHandler>>,
  installed: OnceLock<InstalledHook<ChatCommandFn>>
}

struct ChatHandler {
  ui: Arc<dyn UiRequestSink>,
  access: Option<HookAccess<ChatCommandFn>>,
  active: Arc<AtomicBool>,
  #[cfg(test)]
  original: ChatCommandFn
}

unsafe extern "win64" fn chat_command_detour(
  this: *mut ShellCommands,
  message: *mut Utf8String,
  ui: *mut UIModule
) -> i32 {
  let Some(registrations) = CHAT_REGISTRATIONS.get() else {
    return -1;
  };
  let Ok(handler) = registrations.lock().map(|registrations| {
    registrations.iter().find_map(|registration| {
      let handler = registration.handler.get()?.clone();
      (handler.active.load(Ordering::Acquire) || registration.group.is_cancelled()).then_some(handler)
    })
  }) else {
    return -1;
  };
  let Some(handler) = handler else {
    return -1;
  };
  unsafe { dispatch_chat_command(&handler, this.cast(), message.cast_const().cast(), ui.cast()) }
}

unsafe fn dispatch_chat_command(
  handler: &ChatHandler,
  this: *mut c_void,
  message: *const c_void,
  ui: *mut c_void
) -> i32 {
  let lease = if let Some(access) = handler.access.as_ref() {
    let Some(lease) = access.enter() else {
      return -1;
    };
    Some(lease)
  } else {
    #[cfg(test)]
    {
      None
    }
    #[cfg(not(test))]
    {
      return -1;
    }
  };
  let original = lease.as_ref().map_or_else(
    || {
      #[cfg(test)]
      {
        handler.original
      }
      #[cfg(not(test))]
      {
        unreachable!()
      }
    },
    |lease| lease.original()
  );
  let guard = ChatReentryGuard::enter();
  let result = unsafe { (original)(this.cast(), message.cast_mut().cast(), ui.cast()) };
  if guard.was_reentrant() || result != -1 {
    return result;
  }
  if !handler.active.load(Ordering::Acquire) || !lease.as_ref().is_none_or(|lease| lease.policy_allowed()) {
    return result;
  }
  let handled = catch_unwind(AssertUnwindSafe(|| unsafe {
    if command_matches(message) {
      handler.ui.request(UiRequest::OpenMainWindow);
      true
    } else {
      false
    }
  }))
  .unwrap_or(false);
  if handled { 0 } else { result }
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

unsafe fn command_matches(message: *const c_void) -> bool {
  if message.is_null() {
    return false;
  }
  let mut header = [0u8; UTF8_STRING_HEADER_SIZE];
  if !unsafe { read_current(message as u64, &mut header) } {
    return false;
  }
  let string_ptr = u64::from_le_bytes(header[0..8].try_into().unwrap());
  let buffer_size = i64::from_le_bytes(header[8..16].try_into().unwrap());
  let buffer_used = i64::from_le_bytes(header[16..24].try_into().unwrap());
  if string_ptr == 0 || buffer_size < 1 || buffer_used < 1 || buffer_used > buffer_size {
    return false;
  }
  let Ok(buffer_used) = usize::try_from(buffer_used) else {
    return false;
  };
  if buffer_used > MAX_COMMAND_PAYLOAD + 1 {
    return false;
  }
  let mut bytes = [0u8; MAX_COMMAND_PAYLOAD + 1];
  if !unsafe { read_current(string_ptr, &mut bytes[..buffer_used]) } || bytes[buffer_used - 1] != 0 {
    return false;
  }
  let payload = &bytes[..buffer_used - 1];
  if payload
    .iter()
    .any(|byte| *byte == 0 || *byte == b'\r' || *byte == b'\n') ||
    std::str::from_utf8(payload).is_err()
  {
    return false;
  }
  if payload.len() < COMMAND.len() || !ascii_case_equal(&payload[..COMMAND.len()], COMMAND) {
    return false;
  }
  payload.len() == COMMAND.len() || matches!(payload[COMMAND.len()], b' ' | b'\t')
}

fn ascii_case_equal(actual: &[u8], expected: &[u8]) -> bool {
  actual.len() == expected.len() &&
    actual
      .iter()
      .zip(expected)
      .all(|(a, b)| a.to_ascii_lowercase() == b.to_ascii_lowercase())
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

  struct TestUi(AtomicUsize);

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
    ChatHandler {
      ui,
      access: None,
      active,
      original: mock_original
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
      ui: ui.clone(),
      access: None,
      active: Arc::new(AtomicBool::new(true)),
      original: mock_original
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
      access: Some(access),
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
