//! Thread-safe UI visibility and shortcut state. This module never touches egui.

use andromeda_common::config::UiShortcut;
use std::sync::{
  Mutex, OnceLock, RwLock,
  atomic::{AtomicBool, AtomicUsize, Ordering}
};

static VISIBLE: AtomicBool = AtomicBool::new(false);
static SHORTCUT: OnceLock<RwLock<UiShortcut>> = OnceLock::new();
static TAB: AtomicUsize = AtomicUsize::new(0);

fn shortcut() -> &'static RwLock<UiShortcut> {
  SHORTCUT.get_or_init(|| RwLock::new(UiShortcut::default()))
}

pub(crate) fn configure_shortcut(value: UiShortcut) {
  if let Ok(mut configured) = shortcut().write() {
    *configured = value;
  }
}

pub(crate) fn shortcut_matches(vk: u32, ctrl: bool, alt: bool, shift: bool) -> bool {
  shortcut()
    .read()
    .map(|shortcut| {
      shortcut.virtual_key() == vk && shortcut.ctrl() == ctrl && shortcut.alt() == alt && shortcut.shift() == shift
    })
    .unwrap_or(false)
}

pub(crate) fn show_main_window() {
  VISIBLE.store(true, Ordering::Release);
}
pub(crate) fn hide_main_window() {
  VISIBLE.store(false, Ordering::Release);
}
pub(crate) fn toggle_main_window() {
  VISIBLE.fetch_xor(true, Ordering::AcqRel);
}
pub(crate) fn main_window_visible() -> bool {
  VISIBLE.load(Ordering::Acquire)
}

pub(crate) fn selected_tab() -> usize {
  TAB.load(Ordering::Acquire)
}
pub(crate) fn set_selected_tab(tab: usize) {
  TAB.store(tab.min(2), Ordering::Release);
}

#[cfg(test)]
static TEST_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

#[cfg(test)]
pub(crate) fn test_lock() -> std::sync::MutexGuard<'static, ()> {
  TEST_LOCK.get_or_init(|| Mutex::new(())).lock().unwrap()
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::str::FromStr;

  #[test]
  fn visibility_and_configured_shortcut_are_thread_safe() {
    let _guard = test_lock();
    let shortcut = UiShortcut::from_str("Ctrl+Shift+F12").unwrap();
    configure_shortcut(shortcut);
    hide_main_window();
    assert!(!main_window_visible());
    assert!(shortcut_matches(0x7B, true, false, true));
    assert!(!shortcut_matches(0x7B, false, false, true));
    toggle_main_window();
    assert!(main_window_visible());
    toggle_main_window();
    assert!(!main_window_visible());
  }
}
