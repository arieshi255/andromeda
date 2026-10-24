//! Configured visibility shortcut handling, separate from ordinary key ownership.

use super::state::{Queue, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP};

pub(super) enum ShortcutResult {
  None,
  Consume
}

pub(super) fn handle(q: &mut Queue, message: u32, wparam: usize, lparam: isize) -> ShortcutResult {
  let key_message = matches!(message, WM_KEYDOWN | WM_KEYUP | WM_SYSKEYDOWN | WM_SYSKEYUP);
  let shortcut_up = (message == WM_KEYUP || message == WM_SYSKEYUP) &&
    q.shortcut_pressed &&
    q.shortcut_key == Some(wparam as u32) &&
    key_message;
  let shortcut_repeat =
    (message == WM_KEYDOWN || message == WM_SYSKEYDOWN) && q.shortcut_pressed && q.shortcut_key == Some(wparam as u32);
  if shortcut_repeat {
    return ShortcutResult::Consume;
  }
  let shortcut_down = (message == WM_KEYDOWN || message == WM_SYSKEYDOWN) &&
    crate::ui::control::shortcut_matches(wparam as u32, q.modifiers.ctrl, q.modifiers.alt, q.modifiers.shift);
  if shortcut_down {
    q.shortcut_pressed = true;
    q.shortcut_key = Some(wparam as u32);
    if lparam & (1 << 30) == 0 {
      crate::ui::control::toggle_main_window();
    }
    return ShortcutResult::Consume;
  }
  if shortcut_up {
    q.shortcut_pressed = false;
    q.shortcut_key = None;
    return ShortcutResult::Consume;
  }
  ShortcutResult::None
}
