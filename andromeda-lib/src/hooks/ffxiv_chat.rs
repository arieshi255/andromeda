//! Gated FFXIV `/andromeda` command hook.
//!
//! The native target and its module lease come only from the verified common
//! game provider.  This file does not copy game implementation code or call a
//! game function other than the MinHook trampoline published before enable.

use std::{
  cell::Cell,
  ffi::c_void,
  panic::{AssertUnwindSafe, catch_unwind},
  sync::OnceLock
};

#[cfg(test)]
use andromeda_abi::AN_STATUS_FAULT;
use andromeda_abi::{AN_STATUS_NOT_READY, AnStatus};
use andromeda_common::games::VerifiedChatTarget;
use once_cell::sync::OnceCell;
use windows::Win32::System::{Diagnostics::Debug::ReadProcessMemory, Threading::GetCurrentProcess};

use crate::{plugins, ui::control};

const COMMAND: &[u8] = b"/andromeda";
const MAX_COMMAND_PAYLOAD: usize = 4096;
const UTF8_STRING_HEADER_SIZE: usize = 0x20;

type ChatCommandFn = unsafe extern "system" fn(*mut c_void, *const c_void, *mut c_void) -> i32;

static ORIGINAL_CHAT_COMMAND: OnceCell<ChatCommandFn> = OnceCell::new();
static INSTALL_RESULT: OnceLock<Result<bool, String>> = OnceLock::new();

thread_local! {
  static CHAT_REENTRY: Cell<bool> = const { Cell::new(false) };
}

/// Installs the hook only for a target resolved by an explicitly verified
/// FFXIV build.  `Ok(false)` is the normal gated/unavailable result.
pub(crate) fn try_install_verified_chat_hook() -> Result<bool, String> {
  INSTALL_RESULT
    .get_or_init(|| {
      install_decision(plugins::verified_chat_target(), |target| unsafe {
        install_target(target)
      })
    })
    .clone()
}

fn install_decision<F>(target: Result<VerifiedChatTarget, AnStatus>, installer: F) -> Result<bool, String>
where
  F: FnOnce(VerifiedChatTarget) -> Result<bool, String>
{
  match target {
    Ok(target) => installer(target),
    Err(status) if status == AN_STATUS_NOT_READY => Ok(false),
    Err(status) => Err(format!("verified FFXIV chat target unavailable: status {status}"))
  }
}

unsafe fn install_target(target: VerifiedChatTarget) -> Result<bool, String> {
  if target.address() == 0 || target.base() == 0 || target.size() == 0 || target.generation() == 0 {
    return Err(String::from("verified FFXIV chat target metadata is invalid"));
  }
  if ORIGINAL_CHAT_COMMAND.get().is_some() {
    return Ok(true);
  }
  let target_address = target.address() as *mut c_void;
  let trampoline = min_hook_rs::create_hook(target_address, chat_command_detour as *mut c_void)
    .map_err(|_| String::from("failed to create verified FFXIV chat hook"))?;
  let original: ChatCommandFn = std::mem::transmute(trampoline);
  ORIGINAL_CHAT_COMMAND
    .set(original)
    .map_err(|_| String::from("FFXIV chat original was already published"))?;
  min_hook_rs::enable_hook(target_address).map_err(|_| String::from("failed to enable verified FFXIV chat hook"))?;
  Ok(true)
}

unsafe extern "system" fn chat_command_detour(this: *mut c_void, message: *const c_void, ui: *mut c_void) -> i32 {
  let Some(original) = ORIGINAL_CHAT_COMMAND.get().copied() else {
    // Installation cannot enable without publishing the original.  Reaching
    // this branch is a process-initialization invariant failure, not a normal
    // unknown-command result that can be safely fabricated.
    std::process::abort();
  };
  unsafe { dispatch_chat_command(original, this, message, ui) }
}

unsafe fn dispatch_chat_command(
  original: ChatCommandFn,
  this: *mut c_void,
  message: *const c_void,
  ui: *mut c_void
) -> i32 {
  let guard = ChatReentryGuard::enter();
  let result = unsafe { original(this, message, ui) };
  if guard.was_reentrant() || result != -1 {
    return result;
  }
  let handled = catch_unwind(AssertUnwindSafe(|| unsafe {
    if command_matches(message) {
      control::show_main_window();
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

/// Reads only bounded bytes from the current process after the native command
/// manager returns.  The layout is the pinned Utf8String header, not a Rust
/// representation copied across the game boundary.
unsafe fn command_matches(message: *const c_void) -> bool {
  if message.is_null() {
    return false;
  }
  let mut header = [0u8; UTF8_STRING_HEADER_SIZE];
  if !read_current(message as u64, &mut header) {
    return false;
  }
  let string_ptr = u64::from_le_bytes(header[0..8].try_into().unwrap());
  let buffer_size = i64::from_le_bytes(header[8..16].try_into().unwrap());
  let buffer_used = i64::from_le_bytes(header[16..24].try_into().unwrap());
  // StringLength at +0x18 is intentionally not required to equal BufUsed;
  // Dalamud treats BufUsed as the authoritative initialized byte count.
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
  if !read_current(string_ptr, &mut bytes[..buffer_used]) || bytes[buffer_used - 1] != 0 {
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
      .all(|(actual, expected)| actual.to_ascii_lowercase() == expected.to_ascii_lowercase())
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
  use std::sync::atomic::{AtomicI32, AtomicUsize, Ordering};

  static MOCK_RESULT: AtomicI32 = AtomicI32::new(-1);
  static MOCK_CALLS: AtomicUsize = AtomicUsize::new(0);
  static MOCK_THIS: AtomicUsize = AtomicUsize::new(0);
  static MOCK_MESSAGE: AtomicUsize = AtomicUsize::new(0);
  static MOCK_UI: AtomicUsize = AtomicUsize::new(0);
  static MOCK_NEST: AtomicUsize = AtomicUsize::new(0);
  static MOCK_NEST_RESULT: AtomicI32 = AtomicI32::new(0);

  unsafe extern "system" fn mock_original(this: *mut c_void, message: *const c_void, ui: *mut c_void) -> i32 {
    MOCK_CALLS.fetch_add(1, Ordering::AcqRel);
    MOCK_THIS.store(this as usize, Ordering::Release);
    MOCK_MESSAGE.store(message as usize, Ordering::Release);
    MOCK_UI.store(ui as usize, Ordering::Release);
    if MOCK_NEST.swap(0, Ordering::AcqRel) != 0 {
      let nested = unsafe { dispatch_chat_command(mock_original, this, message, ui) };
      MOCK_NEST_RESULT.store(nested, Ordering::Release);
    }
    MOCK_RESULT.load(Ordering::Acquire)
  }

  fn raw_message(payload: Vec<u8>, buffer_size: i64, buffer_used: i64) -> (Box<[u8; 0x20]>, Vec<u8>) {
    let pointer = payload.as_ptr() as u64;
    let mut message = Box::new([0u8; 0x20]);
    message[0..8].copy_from_slice(&pointer.to_le_bytes());
    message[8..16].copy_from_slice(&buffer_size.to_le_bytes());
    message[16..24].copy_from_slice(&buffer_used.to_le_bytes());
    // Deliberately differ from BufUsed to prove that BufUsed is authoritative.
    message[24..32].copy_from_slice(&1i64.to_le_bytes());
    (message, payload)
  }

  fn make_message(command: &[u8]) -> (Box<[u8; 0x20]>, Vec<u8>) {
    let mut payload = command.to_vec();
    payload.push(0);
    raw_message(payload.clone(), payload.len() as i64, payload.len() as i64)
  }

  fn assert_forwarded(message: *const c_void, this: *mut c_void, ui: *mut c_void) {
    let result = unsafe { dispatch_chat_command(mock_original, this, message, ui) };
    assert_eq!(result, -1);
    assert_eq!(MOCK_CALLS.load(Ordering::Acquire), 1);
    assert_eq!(MOCK_THIS.load(Ordering::Acquire), this as usize);
    assert_eq!(MOCK_MESSAGE.load(Ordering::Acquire), message as usize);
    assert_eq!(MOCK_UI.load(Ordering::Acquire), ui as usize);
    assert!(!crate::ui::control::main_window_visible());
  }

  fn reset() {
    MOCK_RESULT.store(-1, Ordering::Release);
    MOCK_CALLS.store(0, Ordering::Release);
    MOCK_THIS.store(0, Ordering::Release);
    MOCK_MESSAGE.store(0, Ordering::Release);
    MOCK_UI.store(0, Ordering::Release);
    MOCK_NEST.store(0, Ordering::Release);
    MOCK_NEST_RESULT.store(0, Ordering::Release);
  }

  #[test]
  fn matching_command_consumes_only_unknown_original_result_and_preserves_args() {
    let _lock = crate::ui::control::test_lock();
    reset();
    crate::ui::control::hide_main_window();
    let (message, payload) = make_message(b"/AnDroMeDa args");
    let this = 0x1234usize as *mut c_void;
    let ui = 0x5678usize as *mut c_void;
    let result = unsafe { dispatch_chat_command(mock_original, this, message.as_ptr() as *const c_void, ui) };
    assert_eq!(result, 0);
    assert!(crate::ui::control::main_window_visible());
    assert_eq!(MOCK_CALLS.load(Ordering::Acquire), 1);
    assert_eq!(MOCK_THIS.load(Ordering::Acquire), this as usize);
    assert_eq!(MOCK_MESSAGE.load(Ordering::Acquire), message.as_ptr() as usize);
    assert_eq!(MOCK_UI.load(Ordering::Acquire), ui as usize);
    assert!(!payload.is_empty());
  }

  #[test]
  fn successful_bare_and_tab_commands_are_idempotent_and_ignore_args() {
    let _lock = crate::ui::control::test_lock();
    reset();
    crate::ui::control::hide_main_window();
    let (bare, bare_bytes) = make_message(b"/andromeda");
    let result = unsafe {
      dispatch_chat_command(
        mock_original,
        std::ptr::null_mut(),
        bare.as_ptr() as *const c_void,
        std::ptr::null_mut()
      )
    };
    assert_eq!(result, 0);
    assert!(crate::ui::control::main_window_visible());
    let result = unsafe {
      dispatch_chat_command(
        mock_original,
        std::ptr::null_mut(),
        bare.as_ptr() as *const c_void,
        std::ptr::null_mut()
      )
    };
    assert_eq!(result, 0);
    assert_eq!(MOCK_CALLS.load(Ordering::Acquire), 2);
    assert!(crate::ui::control::main_window_visible());
    assert!(!bare_bytes.is_empty());

    reset();
    crate::ui::control::hide_main_window();
    let (tabbed, _tabbed_bytes) = make_message(b"/ANDROMEDA\tignored arguments");
    let result = unsafe {
      dispatch_chat_command(
        mock_original,
        std::ptr::null_mut(),
        tabbed.as_ptr() as *const c_void,
        std::ptr::null_mut()
      )
    };
    assert_eq!(result, 0);
    assert_eq!(MOCK_CALLS.load(Ordering::Acquire), 1);
    assert!(crate::ui::control::main_window_visible());
  }

  #[test]
  fn prefixes_malformed_strings_and_unreadable_inputs_forward_unknown_once() {
    let _lock = crate::ui::control::test_lock();
    let this = 0x1234usize as *mut c_void;
    let ui = 0x5678usize as *mut c_void;
    let mut run = |message: *const c_void| {
      reset();
      crate::ui::control::hide_main_window();
      assert_forwarded(message, this, ui);
    };

    let (message, _bytes) = make_message(b"/andromedax");
    run(message.as_ptr() as *const c_void);
    let (message, _bytes) = make_message(b"ordinary text");
    run(message.as_ptr() as *const c_void);
    let (message, _bytes) = raw_message(b"/andromeda".to_vec(), 10, 10);
    run(message.as_ptr() as *const c_void);
    let (message, _bytes) = raw_message(
      vec![b'/', b'a', b'n', b'd', b'r', b'o', b'm', b'e', b'd', b'a', 0xff, 0],
      12,
      12
    );
    run(message.as_ptr() as *const c_void);
    let (message, _bytes) = raw_message(b"/andromeda\0x\0".to_vec(), 13, 13);
    run(message.as_ptr() as *const c_void);
    let (message, _bytes) = raw_message(b"/andromeda\0".to_vec(), 11, 0);
    run(message.as_ptr() as *const c_void);
    let (message, _bytes) = raw_message(b"/andromeda\0".to_vec(), 11, -1);
    run(message.as_ptr() as *const c_void);
    let (message, _bytes) = raw_message(b"/andromeda\0".to_vec(), 1, 11);
    run(message.as_ptr() as *const c_void);
    let payload = vec![b'a'; MAX_COMMAND_PAYLOAD + 2];
    let (message, _bytes) = raw_message(
      payload,
      (MAX_COMMAND_PAYLOAD + 2) as i64,
      (MAX_COMMAND_PAYLOAD + 2) as i64
    );
    run(message.as_ptr() as *const c_void);
    run(std::ptr::null());
    run(1usize as *const c_void);
  }

  #[test]
  fn prehandled_results_never_consume_commands() {
    let _lock = crate::ui::control::test_lock();
    reset();
    crate::ui::control::hide_main_window();
    MOCK_RESULT.store(0, Ordering::Release);
    let (message, _bytes) = make_message(b"/andromeda");
    let returned = unsafe {
      dispatch_chat_command(
        mock_original,
        std::ptr::null_mut(),
        message.as_ptr() as *const c_void,
        std::ptr::null_mut()
      )
    };
    assert_eq!(returned, 0);
    assert_eq!(MOCK_CALLS.load(Ordering::Acquire), 1);
    assert!(!crate::ui::control::main_window_visible());

    reset();
    MOCK_RESULT.store(-2, Ordering::Release);
    let (message, _bytes) = make_message(b"/andromeda");
    let returned = unsafe {
      dispatch_chat_command(
        mock_original,
        std::ptr::null_mut(),
        message.as_ptr() as *const c_void,
        std::ptr::null_mut()
      )
    };
    assert_eq!(returned, -2);
    assert_eq!(MOCK_CALLS.load(Ordering::Acquire), 1);
    assert!(!crate::ui::control::main_window_visible());
  }

  #[test]
  fn unavailable_gate_does_not_invoke_installer_and_other_errors_propagate() {
    let calls = AtomicUsize::new(0);
    let result = install_decision(Err(AN_STATUS_NOT_READY), |_| {
      calls.fetch_add(1, Ordering::AcqRel);
      Ok(true)
    });
    assert_eq!(result, Ok(false));
    assert_eq!(calls.load(Ordering::Acquire), 0);

    let result = install_decision(Err(AN_STATUS_FAULT), |_| {
      calls.fetch_add(1, Ordering::AcqRel);
      Ok(true)
    });
    assert!(result.is_err());
    assert_eq!(calls.load(Ordering::Acquire), 0);
  }

  #[test]
  fn nested_reentry_calls_original_but_never_nested_handler() {
    let _lock = crate::ui::control::test_lock();
    reset();
    crate::ui::control::hide_main_window();
    MOCK_NEST.store(1, Ordering::Release);
    let (message, _payload) = make_message(b"/andromeda");
    let result = unsafe {
      dispatch_chat_command(
        mock_original,
        std::ptr::null_mut(),
        message.as_ptr() as *const c_void,
        std::ptr::null_mut()
      )
    };
    assert_eq!(result, 0);
    assert_eq!(MOCK_CALLS.load(Ordering::Acquire), 2);
    assert_eq!(MOCK_NEST_RESULT.load(Ordering::Acquire), -1);
    assert!(crate::ui::control::main_window_visible());
  }
}
