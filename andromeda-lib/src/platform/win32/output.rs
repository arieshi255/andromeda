//! HWND-thread platform-output dispatch.

use windows::Win32::{
  Foundation::{HWND, LPARAM, WPARAM},
  UI::WindowsAndMessaging::{IDC_ARROW, IDC_HAND, IDC_IBEAM, LoadCursorW, PostMessageW, SetCursor}
};

use super::state::{PlatformEnvelope, WM_ANDROMEDA_OUTPUT, platform_queue};
use super::{capture, clipboard, ime};

pub(super) unsafe fn apply_platform_output(hwnd: HWND, output: egui::PlatformOutput) {
  for command in &output.commands {
    if let egui::OutputCommand::CopyText(text) = command {
      let _ = clipboard::clipboard_write(hwnd, &text);
    }
  }
  #[allow(deprecated)]
  if !output.copied_text.is_empty() {
    let _ = clipboard::clipboard_write(hwnd, &output.copied_text);
  }
  ime::apply_platform_ime(hwnd, &output);
  if !capture::cursor_interaction(hwnd) {
    return;
  }
  if output.cursor_icon == egui::CursorIcon::None {
    SetCursor(None);
  } else {
    let cursor_id = match output.cursor_icon {
      egui::CursorIcon::PointingHand => IDC_HAND,
      egui::CursorIcon::Text => IDC_IBEAM,
      _ => IDC_ARROW
    };
    if let Ok(cursor) = LoadCursorW(None, cursor_id) {
      SetCursor(Some(cursor));
    }
  }
}

pub(crate) fn marshal_platform_output(hwnd: HWND, generation: u64, output: egui::PlatformOutput) {
  if super::window::window_generation(hwnd) != Some(generation) {
    return;
  }
  if let Ok(mut queue) = platform_queue().lock() {
    if queue.len() == 32 {
      queue.pop_front();
    }
    queue.push_back(PlatformEnvelope {
      hwnd: hwnd.0 as isize,
      generation,
      output
    });
  }
  unsafe {
    let _ = PostMessageW(Some(hwnd), WM_ANDROMEDA_OUTPUT, WPARAM(0), LPARAM(0));
  }
}

pub(super) fn take_platform_output(hwnd: HWND) -> Option<egui::PlatformOutput> {
  let generation = super::window::window_generation(hwnd)?;
  let mut queue = platform_queue().lock().ok()?;
  while let Some(envelope) = queue.pop_front() {
    if envelope.hwnd == hwnd.0 as isize && envelope.generation == generation {
      return Some(envelope.output);
    }
  }
  None
}

pub(super) fn clear_platform_output() {
  if let Ok(mut outputs) = platform_queue().lock() {
    outputs.clear();
  }
}
