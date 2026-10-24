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
fn configured_shortcut_toggles_visibility_without_repeat_oscillation() {
  let _guard = test_lock();
  crate::ui::control::configure_shortcut(UiShortcut::from_str("F12").unwrap());
  set_capture(false);
  let hwnd = test_binding_hwnd();
  crate::ui::control::hide_main_window();
  record_message(hwnd, WM_KEYDOWN, 0x7B, 0);
  assert!(crate::ui::control::main_window_visible());
  record_message(hwnd, WM_KEYDOWN, 0x7B, 1 << 30);
  assert!(crate::ui::control::main_window_visible());
  record_message(hwnd, WM_KEYUP, 0x7B, 0);
  record_message(hwnd, WM_KEYDOWN, 0x7B, 0);
  assert!(!crate::ui::control::main_window_visible());
}
#[test]
fn configured_modifier_shortcut_requires_exact_modifiers() {
  let _guard = test_lock();
  crate::ui::control::configure_shortcut(UiShortcut::from_str("Ctrl+Shift+F10").unwrap());
  crate::ui::control::hide_main_window();
  let hwnd = test_binding_hwnd();
  record_message(hwnd, WM_KEYDOWN, 0x11, 0);
  record_message(hwnd, WM_KEYDOWN, 0x10, 0);
  record_message(hwnd, WM_KEYDOWN, 0x79, 0);
  assert!(crate::ui::control::main_window_visible());
  record_message(hwnd, WM_KEYDOWN, 0x79, 1 << 30);
  assert!(crate::ui::control::main_window_visible());
  record_message(hwnd, WM_KEYUP, 0x79, 0);
  record_message(hwnd, WM_KEYUP, 0x10, 0);
  record_message(hwnd, WM_KEYUP, 0x11, 0);
  crate::ui::control::hide_main_window();
  record_message(hwnd, WM_KEYDOWN, 0x79, 0);
  assert!(!crate::ui::control::main_window_visible());
}
#[test]
fn owned_shortcut_repeat_and_release_remain_consumed_after_modifier_release() {
  let _guard = test_lock();
  crate::ui::control::configure_shortcut(UiShortcut::from_str("Ctrl+Shift+F10").unwrap());
  crate::ui::control::show_main_window();
  let hwnd = test_binding_hwnd();
  set_capture(true);
  let _ = take_input(hwnd);
  record_message(hwnd, WM_KEYDOWN, 0x11, 0);
  record_message(hwnd, WM_KEYDOWN, 0x10, 0);
  assert!(record_message(hwnd, WM_KEYDOWN, 0x79, 0));
  assert!(!crate::ui::control::main_window_visible());
  set_capture(false);
  record_message(hwnd, WM_KEYUP, 0x10, 0);
  record_message(hwnd, WM_KEYUP, 0x11, 0);
  assert!(record_message(hwnd, WM_KEYDOWN, 0x79, 1 << 30));
  assert!(record_message(hwnd, WM_KEYUP, 0x79, 0));
  assert!(!queue().lock().unwrap().game_pressed.contains(&0x79));
  assert!(!record_message(hwnd, WM_KEYDOWN, 0x79, 0));
  assert!(queue().lock().unwrap().game_pressed.contains(&0x79));
  assert!(!record_message(hwnd, WM_KEYUP, 0x79, 0));
}
