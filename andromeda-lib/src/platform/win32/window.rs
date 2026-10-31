//! Win32 HWND binding, subclassing, generation, and teardown ownership.

use std::sync::{Mutex, atomic::Ordering};
use windows::Win32::{
  Foundation::{HWND, LPARAM, LRESULT, WPARAM},
  System::LibraryLoader::{GetModuleHandleA, GetProcAddress},
  UI::WindowsAndMessaging::{
    CallNextHookEx, CallWindowProcW, GWLP_WNDPROC, GetWindowLongPtrW, GetWindowThreadProcessId, HHOOK, PM_REMOVE,
    PostMessageW, SetWindowLongPtrW, SetWindowsHookExW, UnhookWindowsHookEx, WH_GETMESSAGE, WNDPROC
  }
};
use windows_core::PCSTR;

use super::{capture, input, output, state};

const WM_SETCURSOR: u32 = 0x0020;
const WM_ANDROMEDA_CURSOR_REFRESH: u32 = state::WM_ANDROMEDA_BIND + 2;

/// Must be called on the selected window's thread. The previous procedure is
/// retained and is always called by `wndproc_hook`.
pub(crate) unsafe fn install_wndproc(hwnd: HWND) -> bool {
  if let Ok(originals) = state::wndproc_originals().lock() {
    if originals.contains_key(&(hwnd.0 as isize)) {
      return true;
    }
  }
  let previous = SetWindowLongPtrW(hwnd, GWLP_WNDPROC, wndproc_hook as usize as isize);
  if previous == 0 {
    return false;
  }
  if let Ok(mut originals) = state::wndproc_originals().lock() {
    originals.insert(hwnd.0 as isize, Some(std::mem::transmute(previous)));
  } else {
    let _ = SetWindowLongPtrW(hwnd, GWLP_WNDPROC, previous);
    return false;
  }
  state::BOUND_HWND.store(hwnd.0 as isize, Ordering::Release);
  input::seed_focus(hwnd);
  #[cfg(test)]
  if let Ok(mut sender) = state::INSTALL_ACK.get_or_init(|| Mutex::new(None)).lock() {
    if let Some(sender) = sender.take() {
      let _ = sender.send(());
    }
  }
  true
}

/// Present requests this without waiting. The thread hook performs subclassing on
/// the HWND thread when the private message is dispatched.
pub(crate) unsafe fn request_wndproc_install(hwnd: HWND) {
  if state::BOUND_HWND.load(Ordering::Acquire) == hwnd.0 as isize || state::PENDING_HOOK.load(Ordering::Acquire) != 0 {
    return;
  }
  let thread = GetWindowThreadProcessId(hwnd, None);
  if thread == 0 {
    return;
  }
  if let Ok(hook) = SetWindowsHookExW(WH_GETMESSAGE, Some(bind_hook), None, thread) {
    state::PENDING_HOOK.store(hook.0 as isize, Ordering::Release);
    let _ = PostMessageW(Some(hwnd), state::WM_ANDROMEDA_BIND, WPARAM(0), LPARAM(0));
  } else {
    log::warn!(
      "failed to install HWND-thread WH_GETMESSAGE hook: {:?}",
      windows::Win32::Foundation::GetLastError()
    );
  }
}

pub(super) fn post_cursor_refresh(generation: u64, epoch: u64) {
  let hwnd = state::BOUND_HWND.load(Ordering::Acquire);
  if hwnd != 0 {
    unsafe {
      let _ = PostMessageW(
        Some(HWND(hwnd as *mut std::ffi::c_void)),
        WM_ANDROMEDA_CURSOR_REFRESH,
        WPARAM(generation as usize),
        LPARAM(epoch as isize)
      );
    }
  }
}

pub(super) unsafe fn dispatch_host_cursor(hwnd: HWND) {
  let original = state::wndproc_originals()
    .lock()
    .ok()
    .and_then(|originals| originals.get(&(hwnd.0 as isize)).copied().flatten());
  if let Some(original) = original {
    let _ = CallWindowProcW(Some(original), hwnd, WM_SETCURSOR, WPARAM(hwnd.0 as usize), LPARAM(1));
  }
}

unsafe extern "system" fn bind_hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
  if code >= 0 && wparam.0 as u32 == PM_REMOVE.0 && lparam.0 >= 0 {
    let message = &*(lparam.0 as *const windows::Win32::UI::WindowsAndMessaging::MSG);
    if message.message == state::WM_ANDROMEDA_BIND {
      let _ = install_wndproc(message.hwnd);
      let hook = state::PENDING_HOOK.swap(0, Ordering::AcqRel);
      if hook != 0 {
        let _ = UnhookWindowsHookEx(HHOOK(hook as _));
      }
    }
  }
  CallNextHookEx(None, code, wparam, lparam)
}

unsafe fn teardown_window(hwnd: HWND) -> WNDPROC {
  let key = hwnd.0 as isize;
  let previous = state::wndproc_originals().lock().ok()?.get(&key).copied().flatten();
  let head = GetWindowLongPtrW(hwnd, GWLP_WNDPROC);
  if head == wndproc_hook as usize as isize {
    if let Some(previous) = previous {
      let _ = SetWindowLongPtrW(hwnd, GWLP_WNDPROC, previous as usize as isize);
    }
  }
  if let Ok(mut originals) = state::wndproc_originals().lock() {
    originals.remove(&key);
  }
  if state::BOUND_HWND
    .compare_exchange(key, 0, Ordering::AcqRel, Ordering::Acquire)
    .is_ok()
  {
    crate::graphics::dx11::retire_window(key as usize);
    capture::clear_interactive_snapshot(hwnd);
    state::WINDOW_GENERATION.fetch_add(1, Ordering::AcqRel);
    if let Ok(mut q) = state::queue().lock() {
      q.target = 0;
      q.generation = 0;
      q.events.clear();
      q.pressed.clear();
      q.pressed_buttons.clear();
      q.game_pressed.clear();
      q.game_buttons.clear();
      q.suppressed_keys.clear();
      q.suppressed_buttons.clear();
      q.reset_keys.clear();
      q.reset_buttons.clear();
      q.modifiers = egui::Modifiers::default();
      q.focused = false;
      q.shortcut_pressed = false;
      q.shortcut_key = None;
      q.pending_high_surrogate = None;
      q.reset = false;
    }
    output::clear_platform_output();
  }
  let pending = state::PENDING_HOOK.swap(0, Ordering::AcqRel);
  if pending != 0 {
    let _ = UnhookWindowsHookEx(HHOOK(pending as _));
  }
  crate::internal::interfaces::retire_thread_host_for_window(hwnd);
  previous
}

pub(crate) unsafe extern "system" fn wndproc_hook(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
  if msg == WM_ANDROMEDA_CURSOR_REFRESH {
    super::cursor::refresh_after_invalidation(hwnd, wparam.0 as u64, lparam.0 as u64);
    return LRESULT(0);
  }
  if msg == WM_SETCURSOR && super::cursor::claim_active(hwnd) {
    return LRESULT(1);
  }
  if msg == state::WM_KILLFOCUS || msg == state::WM_NCDESTROY {
    super::cursor::withdraw_claim();
    super::cursor::clear_eligibility();
  }
  let consumed = input::record_message(hwnd, msg, wparam.0, lparam.0);
  if msg != state::WM_NCDESTROY {
    while let Some(output) = output::take_platform_output(hwnd) {
      output::apply_platform_output(hwnd, output);
    }
  }
  if msg == state::WM_ANDROMEDA_OUTPUT {
    return LRESULT(0);
  }
  if consumed {
    return LRESULT(0);
  }
  let previous = if msg == state::WM_NCDESTROY {
    teardown_window(hwnd)
  } else {
    state::wndproc_originals()
      .lock()
      .ok()
      .and_then(|originals| originals.get(&(hwnd.0 as isize)).copied())
      .flatten()
  };
  CallWindowProcW(previous, hwnd, msg, wparam, lparam)
}

pub(crate) fn bind_target(hwnd: HWND) {
  if let Ok(mut q) = state::queue().lock() {
    if q.target == 0 {
      q.target = hwnd.0 as isize;
      state::WINDOW_GENERATION.fetch_add(1, Ordering::AcqRel);
      q.generation = state::WINDOW_GENERATION.load(Ordering::Acquire);
      capture::clear_interactive_snapshot(hwnd);
      super::cursor::invalidate_from_any_thread();
    }
  }
}

pub(crate) fn window_generation(hwnd: HWND) -> Option<u64> {
  if !hwnd.0.is_null() && state::BOUND_HWND.load(Ordering::Acquire) == hwnd.0 as isize {
    Some(state::WINDOW_GENERATION.load(Ordering::Acquire))
  } else {
    None
  }
}

pub(crate) fn pixels_per_point(hwnd: HWND) -> f32 {
  type GetDpi = unsafe extern "system" fn(HWND) -> u32;
  unsafe {
    let Some(module) = GetModuleHandleA(PCSTR(b"user32.dll\0".as_ptr())).ok() else {
      return 1.0;
    };
    let Some(address) = GetProcAddress(module, PCSTR(b"GetDpiForWindow\0".as_ptr())) else {
      return 1.0;
    };
    let dpi: GetDpi = std::mem::transmute(address);
    dpi(hwnd).max(96) as f32 / 96.0
  }
}
