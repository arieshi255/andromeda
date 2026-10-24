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
fn ime_lifecycle_fixture_becomes_egui_ime_events_without_wm_char_duplication() {
  let _guard = test_lock();
  let hwnd = test_binding_hwnd();
  set_capture(true);
  record_message(hwnd, WM_IME_STARTCOMPOSITION, 0, 0);
  record_message(hwnd, WM_IME_COMPOSITION, 0, 0);
  record_message(hwnd, WM_IME_ENDCOMPOSITION, 0, 0);
  let input = take_input(hwnd);
  assert!(
    input
      .events
      .iter()
      .any(|event| matches!(event, Event::Ime(egui::ImeEvent::Enabled)))
  );
  assert!(
    input
      .events
      .iter()
      .any(|event| matches!(event, Event::Ime(egui::ImeEvent::Disabled)))
  );
  assert!(!input.events.iter().any(|event| matches!(event, Event::Text(_))));
  set_capture(false);
}
