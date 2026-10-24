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
fn hidden_main_does_not_gate_plugin_pointer_and_keyboard_input() {
  let _guard = test_lock();
  let hwnd = test_binding_hwnd();
  crate::ui::control::hide_main_window();
  crate::ui::control::configure_shortcut(UiShortcut::from_str("F12").unwrap());
  let context = egui::Context::default();
  let mut state = PluginInputState::default();
  for _ in 0..2 {
    crate::ui::plugin_api::test_support::draw_panel_with_input(
      &context,
      fixture_button,
      &mut state as *mut _ as *mut _,
      egui::RawInput::default()
    );
  }
  let button_rect = crate::ui::plugin_api::test_support::last_widget_rect().expect("button response rect");
  route_click(&context, fixture_button, &mut state, button_rect);
  assert_eq!(state.clicked, 1);
  assert!(!crate::ui::control::main_window_visible());

  let outside = packed_point(Pos2::new(790.0, 590.0));
  assert!(!record_message(hwnd, WM_MOUSEMOVE, 0, outside));
  assert!(!record_message(hwnd, WM_LBUTTONDOWN, 0, outside));
  assert!(!record_message(hwnd, WM_LBUTTONUP, 0, outside));
  assert!(!record_message(hwnd, WM_KEYDOWN, 0x25, 0));
  let _ = take_input(hwnd);

  assert!(record_message(hwnd, WM_KEYDOWN, 0x7B, 0));
  assert!(crate::ui::control::main_window_visible());
  assert!(record_message(hwnd, WM_KEYUP, 0x7B, 0));
  assert!(record_message(hwnd, WM_KEYDOWN, 0x7B, 0));
  assert!(!crate::ui::control::main_window_visible());
  assert!(record_message(hwnd, WM_KEYUP, 0x7B, 0));

  state.checked = 0;
  for _ in 0..2 {
    crate::ui::plugin_api::test_support::draw_panel_with_input(
      &context,
      fixture_checkbox,
      &mut state as *mut _ as *mut _,
      egui::RawInput::default()
    );
  }
  let checkbox_rect = crate::ui::plugin_api::test_support::last_widget_rect().expect("checkbox response rect");
  route_click(&context, fixture_checkbox, &mut state, checkbox_rect);
  assert_eq!(state.checked, 1);
  assert!(!crate::ui::control::main_window_visible());
}

#[test]
fn same_target_bind_preserves_hidden_main_snapshot_and_consumption() {
  let _guard = test_lock();
  let hwnd = test_binding_hwnd();
  crate::ui::control::hide_main_window();
  let (bound_hwnd, generation) = bind_test_target();
  assert_eq!(bound_hwnd, hwnd);
  let regions = [egui::Rect::from_min_size(Pos2::new(10.0, 10.0), egui::vec2(20.0, 20.0))];
  publish_interactive_snapshot(hwnd, generation, 1.0, &regions, true);
  let before = current_interactive_snapshot(hwnd).expect("published interactive snapshot");

  bind_target(hwnd);

  assert_eq!(queue().lock().unwrap().generation, generation);
  let after = current_interactive_snapshot(hwnd).expect("same-target snapshot must remain published");
  assert_eq!(after.hwnd, before.hwnd);
  assert_eq!(after.generation, before.generation);
  assert_eq!(after.wants_keyboard, before.wants_keyboard);
  assert_eq!(after.regions.len(), 1);
  assert_eq!(after.regions[0].left, before.regions[0].left);
  assert_eq!(after.regions[0].top, before.regions[0].top);
  assert_eq!(after.regions[0].right, before.regions[0].right);
  assert_eq!(after.regions[0].bottom, before.regions[0].bottom);
  assert!(!crate::ui::control::main_window_visible());

  let packed = packed_point(Pos2::new(20.0, 20.0));
  assert!(record_message(hwnd, WM_LBUTTONDOWN, 0, packed));
  assert!(record_message(hwnd, WM_LBUTTONUP, 0, packed));
  assert!(record_message(hwnd, WM_KEYDOWN, 0x25, 0));
  assert!(record_message(hwnd, WM_KEYUP, 0x25, 0));
  assert!(current_interactive_snapshot(hwnd).is_some());
  assert!(!crate::ui::control::main_window_visible());
}

#[test]
fn focused_egui_widget_receives_native_text_while_main_is_hidden() {
  let _guard = test_lock();
  let hwnd = test_binding_hwnd();
  crate::ui::control::hide_main_window();
  let context = egui::Context::default();
  let mut text = String::new();
  let _text_rect =
    crate::ui::plugin_api::test_support::draw_keyboard_fixture(&context, &mut text, egui::RawInput::default(), false);
  assert!(!record_message(hwnd, WM_KEYDOWN, 0x25, 0));
  assert!(!record_message(hwnd, WM_KEYUP, 0x25, 0));
  let _ = take_input(hwnd);
  crate::ui::plugin_api::test_support::draw_keyboard_fixture(&context, &mut text, egui::RawInput::default(), true);
  assert!(current_interactive_snapshot(hwnd).is_some_and(|snapshot| snapshot.wants_keyboard));
  assert!(record_message(hwnd, WM_CHAR, b'Z' as usize, 0));
  let input = take_input(hwnd);
  crate::ui::plugin_api::test_support::draw_keyboard_fixture(&context, &mut text, input, false);
  assert_eq!(text, "Z");
  let outside = packed_point(Pos2::new(790.0, 590.0));
  assert!(!record_message(hwnd, WM_MOUSEMOVE, 0, outside));
  assert!(!record_message(hwnd, WM_LBUTTONDOWN, 0, outside));
  assert!(!record_message(hwnd, WM_LBUTTONUP, 0, outside));
  let outside_input = take_input(hwnd);
  crate::ui::plugin_api::test_support::draw_keyboard_fixture(&context, &mut text, outside_input, false);
  assert!(current_interactive_snapshot(hwnd).is_some_and(|snapshot| !snapshot.wants_keyboard));
  assert!(!record_message(hwnd, WM_KEYDOWN, 0x25, 0));
  assert!(!record_message(hwnd, WM_KEYUP, 0x25, 0));
  assert!(!crate::ui::control::main_window_visible());
}
#[test]
fn stale_snapshot_keyboard_policy_forwards_game_key() {
  let _guard = test_lock();
  let (hwnd, generation) = bind_test_target();
  let regions = [egui::Rect::from_min_size(Pos2::new(10.0, 10.0), egui::vec2(20.0, 20.0))];
  publish_interactive_snapshot(hwnd, generation, 1.0, &regions, true);
  WINDOW_GENERATION.store(generation + 1, Ordering::Release);
  assert!(!record_message(hwnd, WM_KEYDOWN, 0x25, 0));
  assert!(queue().lock().unwrap().game_pressed.contains(&0x25));
  assert!(current_interactive_snapshot(hwnd).is_none());
}

#[test]
fn snapshot_binding_rejects_wrong_hwnd_and_stale_generation() {
  let _guard = test_lock();
  let (hwnd, generation) = bind_test_target();
  let wrong_hwnd = HWND(0x1002 as *mut std::ffi::c_void);
  let regions = [egui::Rect::from_min_size(Pos2::new(10.0, 10.0), egui::vec2(20.0, 20.0))];
  publish_interactive_snapshot(wrong_hwnd, generation, 1.0, &regions, true);
  assert!(current_interactive_snapshot(hwnd).is_none());
  publish_interactive_snapshot(hwnd, generation, 1.0, &regions, true);
  assert!(current_interactive_snapshot(hwnd).is_some());
  WINDOW_GENERATION.store(generation + 1, Ordering::Release);
  publish_interactive_snapshot(hwnd, generation, 1.0, &regions, true);
  assert!(current_interactive_snapshot(hwnd).is_none());
}
#[test]
fn dpi_scale_and_change_invalidate_interactive_geometry() {
  let _guard = test_lock();
  let (hwnd, generation) = bind_test_target();
  let regions = [egui::Rect::from_min_size(Pos2::new(10.0, 10.0), egui::vec2(10.0, 10.0))];
  publish_interactive_snapshot(hwnd, generation, 2.0, &regions, false);
  let packed = packed_point(Pos2::new(30.0, 30.0));
  assert!(!record_message(hwnd, WM_MOUSEMOVE, 0, packed));
  assert!(record_message(hwnd, WM_LBUTTONDOWN, 0, packed));
  let _ = take_input(hwnd);
  assert!(!record_message(hwnd, WM_DPICHANGED, 0, 0));
  assert!(current_interactive_snapshot(hwnd).is_none());
  assert!(record_message(hwnd, WM_LBUTTONUP, 0, packed));
}
#[test]
fn wheel_screen_to_client_conversion_uses_nonzero_origin() {
  let screen = POINT { x: 320, y: 240 };
  let origin = POINT { x: 120, y: 40 };
  assert_eq!(client_point_from_screen(screen, origin), Pos2::new(200.0, 200.0));
}
#[test]
fn bounded_queue_emits_reset_instead_of_stuck_input() {
  let _guard = test_lock();
  let hwnd = test_binding_hwnd();
  set_capture(true);
  let _ = take_input(hwnd);
  for _ in 0..=CAPACITY {
    record_message(hwnd, WM_MOUSEMOVE, 0, 0);
  }
  let input = take_input(hwnd);
  assert!(input.events.iter().any(|event| matches!(event, Event::PointerGone)));
  set_capture(false);
}
#[test]
fn pointer_button_uses_last_cursor_position() {
  let _guard = test_lock();
  let hwnd = test_binding_hwnd();
  set_capture(true);
  let _ = take_input(hwnd);
  let packed = (20i16 as u16 as usize) | ((30i16 as u16 as usize) << 16);
  record_message(hwnd, WM_MOUSEMOVE, 0, packed as isize);
  record_message(hwnd, WM_LBUTTONDOWN, 0, packed as isize);
  let input = take_input(hwnd);
  assert!(
    input
      .events
      .iter()
      .any(|event| matches!(event, Event::PointerButton { pos, pressed: true, .. } if pos.x == 20.0 && pos.y == 30.0))
  );
  set_capture(false);
}
