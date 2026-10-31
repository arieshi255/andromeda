//! Private native fixture entrypoints.
//!
//! This module is compiled only for the owned EXE/DLL cursor fixture.  It is
//! deliberately not part of the normal payload ABI or shipping DLL.

use egui::{CursorIcon, Pos2, Rect};
use windows::Win32::{
  Foundation::{HWND, LPARAM, WPARAM},
  UI::WindowsAndMessaging::SendMessageW
};

use crate::platform::win32::{
  apply_platform_output, bind_target, fixture_hook_installed, initialize_cursor_hook, install_wndproc,
  publish_interactive_snapshot, set_override_host_cursor, window_generation
};

const WM_MOUSEMOVE: u32 = 0x0200;

fn point_lparam(x: i32, y: i32) -> LPARAM {
  LPARAM((((y as u16 as u32) << 16) | x as u16 as u32) as isize)
}

unsafe fn publish_fixture_frame(hwnd: HWND, x: i32, y: i32) -> Option<u64> {
  let generation = window_generation(hwnd)?;
  let _ = SendMessageW(hwnd, WM_MOUSEMOVE, Some(WPARAM(0)), Some(point_lparam(x, y)));
  Some(generation)
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn cursor_fixture_initialize(hwnd: HWND) -> u8 {
  if hwnd.0.is_null() {
    return 0;
  }
  initialize_cursor_hook();
  if !fixture_hook_installed() || !install_wndproc(hwnd) {
    return 0;
  }
  bind_target(hwnd);
  let Some(generation) = window_generation(hwnd) else {
    return 0;
  };
  publish_interactive_snapshot(
    hwnd,
    generation,
    1.0,
    &[Rect::from_min_size(Pos2::ZERO, egui::vec2(120.0, 120.0))],
    false
  );
  1
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn cursor_fixture_frame(hwnd: HWND, x: i32, y: i32, icon: u32) -> u8 {
  let Some(generation) = publish_fixture_frame(hwnd, x, y) else {
    return 0;
  };
  let mut output = egui::PlatformOutput::default();
  output.cursor_icon = match icon {
    1 => CursorIcon::PointingHand,
    2 => CursorIcon::Text,
    3 => CursorIcon::None,
    _ => CursorIcon::Default
  };
  apply_platform_output(hwnd, output);
  (window_generation(hwnd) == Some(generation) && fixture_hook_installed()) as u8
}

#[unsafe(no_mangle)]
pub extern "system" fn cursor_fixture_set_enabled(enabled: u8) {
  set_override_host_cursor(enabled != 0);
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn cursor_fixture_wrong_generation(hwnd: HWND) -> u8 {
  let Some(generation) = window_generation(hwnd) else {
    return 0;
  };
  crate::platform::win32::clear_interactive_snapshot(hwnd);
  publish_interactive_snapshot(
    hwnd,
    generation.wrapping_add(1),
    1.0,
    &[Rect::from_min_size(Pos2::ZERO, egui::vec2(120.0, 120.0))],
    false
  );
  1
}
