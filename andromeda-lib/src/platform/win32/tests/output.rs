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
fn stale_platform_output_is_dropped_before_rebind_output_applies() {
  let _guard = test_lock();
  let (hwnd, generation) = bind_test_target();
  marshal_platform_output(hwnd, generation, egui::PlatformOutput::default());
  WINDOW_GENERATION.store(generation + 1, Ordering::Release);
  assert!(take_platform_output(hwnd).is_none());
  marshal_platform_output(hwnd, generation + 1, egui::PlatformOutput::default());
  assert!(take_platform_output(hwnd).is_some());
  if let Ok(mut outputs) = platform_queue().lock() {
    outputs.clear();
  }
}
