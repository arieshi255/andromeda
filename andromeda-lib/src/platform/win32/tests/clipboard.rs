use super::super::capture::*;
use super::super::clipboard::*;
use super::super::ime::*;
use super::super::input::*;
use super::super::output::*;
use super::super::state::*;
use super::super::window::*;
use super::support::*;
use egui::{Event, Pos2};
use std::str::FromStr;
use std::sync::atomic::Ordering;
use windows::Win32::Foundation::{HWND, POINT};

#[test]
fn clipboard_unicode_round_trip() {
  let _guard = test_lock();
  let hwnd = HWND(std::ptr::null_mut());
  let value = "Andromeda ✓ 日本語 😀";
  assert!(unsafe { clipboard_write(hwnd, value) });
  assert_eq!(unsafe { clipboard_read() }.as_deref(), Some(value));
}
#[test]
fn malformed_clipboard_payloads_are_rejected_without_overread() {
  let _guard = test_lock();
  let small = [b'A' as u16];
  let unterminated = [b'A' as u16, b'B' as u16];
  assert!(unsafe { decode_utf16_clipboard(small.as_ptr(), 2) }.is_none());
  assert!(unsafe { decode_utf16_clipboard(unterminated.as_ptr(), 4) }.is_none());
  assert!(unsafe { decode_utf16_clipboard(small.as_ptr(), 3) }.is_none());
}
#[test]
fn keyboard_paste_copy_cut_become_egui_events() {
  let _guard = test_lock();
  let hwnd = test_binding_hwnd();
  set_capture(true);
  // The Unicode round-trip test covers the OS clipboard. Keep the key-routing
  // fixture independent of other processes changing Wine's clipboard.
  let input = with_test_clipboard("paste ✓", || {
    record_message(hwnd, WM_KEYDOWN, 0x11, 0);
    record_message(hwnd, WM_KEYDOWN, VK_V as usize, 0);
    record_message(hwnd, WM_KEYDOWN, VK_C as usize, 0);
    record_message(hwnd, WM_KEYDOWN, VK_X as usize, 0);
    record_message(hwnd, WM_KEYUP, 0x11, 0);
    take_input(hwnd)
  });
  assert!(
    input
      .events
      .iter()
      .any(|event| matches!(event, Event::Paste(text) if text == "paste ✓"))
  );
  assert!(input.events.iter().any(|event| matches!(event, Event::Copy)));
  assert!(input.events.iter().any(|event| matches!(event, Event::Cut)));
  set_capture(false);
}
