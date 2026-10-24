use super::super::capture::*;
use super::super::clipboard::*;
use super::super::ime::*;
use super::super::input::*;
use super::super::output::*;
use super::super::state::*;
use super::super::window::*;
use super::support::*;
use andromeda_common::config::UiShortcut;
use egui::{Event, Pos2};
use std::str::FromStr;
use std::sync::atomic::Ordering;
use windows::Win32::Foundation::{HWND, POINT};

#[test]
fn capture_transition_preserves_game_and_ui_input_ownership() {
  let _guard = test_lock();
  let hwnd = test_binding_hwnd();
  crate::ui::control::show_main_window();
  set_capture(true);
  let _ = take_input(hwnd);
  let packed = (12i16 as u16 as usize) | ((18i16 as u16 as usize) << 16);
  assert!(!record_message(hwnd, WM_MOUSEMOVE, 0, packed as isize));
  assert!(record_message(hwnd, WM_LBUTTONDOWN, 0, 0));
  assert!(
    take_input(hwnd)
      .events
      .iter()
      .any(|event| matches!(event, Event::PointerButton { pressed: true, .. }))
  );
  crate::ui::control::hide_main_window();
  set_capture(false);
  let released = take_input(hwnd);
  assert!(
    !released
      .events
      .iter()
      .any(|event| matches!(event, Event::PointerButton { pressed: false, .. }))
  );
  assert!(record_message(hwnd, WM_LBUTTONUP, 0, 0));
  assert!(
    take_input(hwnd)
      .events
      .iter()
      .any(|event| matches!(event, Event::PointerButton { pressed: false, .. }))
  );
  crate::ui::control::show_main_window();
  set_capture(true);
  let _ = take_input(hwnd);
  crate::ui::control::hide_main_window();
  set_capture(false);
  assert!(!record_message(hwnd, WM_KEYDOWN, 0x25, 0));
  crate::ui::control::show_main_window();
  set_capture(true);
  let _ = take_input(hwnd);
  assert!(!record_message(hwnd, WM_KEYUP, 0x25, 0));
  crate::ui::control::hide_main_window();
  set_capture(false);
  crate::ui::control::configure_shortcut(UiShortcut::from_str("F12").unwrap());
  crate::ui::control::show_main_window();
  set_capture(true);
  let _ = take_input(hwnd);
  record_message(hwnd, WM_KEYDOWN, 0x26, 0);
  record_message(hwnd, WM_KEYDOWN, 0x7B, 0);
  assert!(!crate::ui::control::main_window_visible());
  set_capture(false);
  assert!(record_message(hwnd, WM_KEYUP, 0x26, 0));
  assert!(
    take_input(hwnd)
      .events
      .iter()
      .any(|event| matches!(event, Event::Key { pressed: false, .. }))
  );
  assert!(!record_message(HWND(1 as *mut std::ffi::c_void), WM_KEYDOWN, 0x25, 0));
}
