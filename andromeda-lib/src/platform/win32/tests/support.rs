use super::super::capture::{bind_test_target, current_interactive_snapshot, set_capture, test_binding_hwnd};
use super::super::clipboard::{clipboard_read, clipboard_write, decode_utf16_clipboard};
use super::super::ime::*;
use super::super::input::{client_point_from_screen, record_message, take_input};
use super::super::output::{marshal_platform_output, take_platform_output};
use super::super::state::*;
use super::super::window::{install_wndproc, request_wndproc_install};
use super::super::*;

use andromeda_common::config::UiShortcut;
use egui::{Event, Pos2};
use std::str::FromStr;
use std::sync::{
  Mutex,
  atomic::{AtomicU32, Ordering}
};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
  CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GWLP_WNDPROC, GetMessageW, HWND_MESSAGE, MSG,
  PostMessageW, PostQuitMessage, SendMessageW, SetWindowLongPtrW, WM_CLOSE
};
use windows_core::PCWSTR;

pub(super) const WM_TEST_ORIGINAL: u32 = 0x8000 + 0x71;
pub(super) static ORIGINAL_MESSAGES: AtomicU32 = AtomicU32::new(0);
pub(super) struct BackendTestGuard(std::sync::MutexGuard<'static, ()>);
impl Drop for BackendTestGuard {
  fn drop(&mut self) {
    crate::ui::control::hide_main_window();
    CAPTURE.store(false, Ordering::Release);
    if let Ok(mut snapshot) = interactive_snapshot().lock() {
      *snapshot = None;
    }
    if let Ok(mut outputs) = platform_queue().lock() {
      outputs.clear();
    }
    if let Ok(mut q) = queue().lock() {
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
      q.pending_high_surrogate = None;
      q.focused = false;
      q.shortcut_pressed = false;
      q.shortcut_key = None;
      q.reset = false;
    }
    BOUND_HWND.store(0, Ordering::Release);
    PENDING_HOOK.store(0, Ordering::Release);
    ORIGINAL_MESSAGES.store(0, Ordering::Release);
  }
}
pub(super) fn test_lock() -> BackendTestGuard {
  let guard = crate::ui::control::test_lock();
  BackendTestGuard(guard)
}

pub(super) unsafe extern "system" fn test_wndproc(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
  if message == WM_TEST_ORIGINAL || message == WM_SETFOCUS {
    ORIGINAL_MESSAGES.fetch_add(1, Ordering::Release);
  }
  if message == WM_CLOSE {
    unsafe {
      let _ = DestroyWindow(hwnd);
      PostQuitMessage(0);
    }
    return LRESULT(0);
  }
  unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
}

#[derive(Default)]
pub(super) struct PluginInputState {
  pub(super) clicked: u8,
  pub(super) checked: u8
}

pub(super) unsafe extern "C" fn fixture_button(
  frame: u64,
  scope: u64,
  user: *mut std::ffi::c_void
) -> andromeda_abi::AnStatus {
  let state = unsafe { &mut *(user as *mut PluginInputState) };
  let text = andromeda_abi::AnStr {
    ptr: b"button".as_ptr(),
    len: 6
  };
  unsafe { crate::ui::plugin_api::TABLE.button.unwrap()(frame, scope, 9, text, &mut state.clicked) }
}

pub(super) unsafe extern "C" fn fixture_checkbox(
  frame: u64,
  scope: u64,
  user: *mut std::ffi::c_void
) -> andromeda_abi::AnStatus {
  let state = unsafe { &mut *(user as *mut PluginInputState) };
  let text = andromeda_abi::AnStr {
    ptr: b"check".as_ptr(),
    len: 5
  };
  unsafe { crate::ui::plugin_api::TABLE.checkbox.unwrap()(frame, scope, 10, text, &mut state.checked) }
}

pub(super) fn packed_point(point: Pos2) -> isize {
  (point.x.round() as i16 as u16 as usize | ((point.y.round() as i16 as u16 as usize) << 16)) as isize
}

pub(super) fn route_click(
  context: &egui::Context,
  callback: andromeda_abi::AnUiScopeFn,
  state: &mut PluginInputState,
  rect: egui::Rect
) {
  let hwnd = test_binding_hwnd();
  let packed = packed_point(rect.center());
  assert!(!record_message(hwnd, WM_MOUSEMOVE, 0, packed));
  let down_consumed = record_message(hwnd, WM_LBUTTONDOWN, 0, packed);
  assert!(
    down_consumed,
    "rect={rect:?} snapshot={:?}",
    current_interactive_snapshot(hwnd)
  );
  let down = take_input(hwnd);
  crate::ui::plugin_api::test_support::draw_panel_with_input(
    context,
    callback,
    state as *mut _ as *mut std::ffi::c_void,
    down
  );
  assert!(record_message(hwnd, WM_LBUTTONUP, 0, packed));
  let up = take_input(hwnd);
  crate::ui::plugin_api::test_support::draw_panel_with_input(
    context,
    callback,
    state as *mut _ as *mut std::ffi::c_void,
    up
  );
}
