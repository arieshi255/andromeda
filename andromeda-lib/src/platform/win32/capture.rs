//! Generation-stamped interaction policy shared by the Win32 producer and
//! the Present-thread frame publisher.

use std::sync::atomic::Ordering;

use egui::{Pos2, Rect};
use windows::Win32::{Foundation::HWND, UI::WindowsAndMessaging::GetForegroundWindow};

use super::state::{
  BOUND_HWND, CAPTURE, InteractiveSnapshot, NativeInteractiveRect, Queue, WINDOW_GENERATION, interactive_snapshot,
  queue
};

pub(crate) fn publish_interactive_snapshot(
  hwnd: HWND,
  generation: u64,
  scale: f32,
  regions: &[Rect],
  wants_keyboard: bool
) {
  if super::window::window_generation(hwnd) != Some(generation) {
    return;
  }
  let scale = scale.is_finite().then_some(scale.max(0.01)).unwrap_or(1.0);
  let regions: Vec<NativeInteractiveRect> = regions
    .iter()
    .filter_map(|rect| {
      let native = NativeInteractiveRect {
        left: rect.left() * scale,
        top: rect.top() * scale,
        right: rect.right() * scale,
        bottom: rect.bottom() * scale
      };
      (native.left.is_finite() &&
        native.top.is_finite() &&
        native.right.is_finite() &&
        native.bottom.is_finite() &&
        native.left <= native.right &&
        native.top <= native.bottom)
        .then_some(native)
    })
    .collect();
  if let Ok(mut snapshot) = interactive_snapshot().lock() {
    if super::window::window_generation(hwnd) != Some(generation) {
      return;
    }
    *snapshot = Some(InteractiveSnapshot {
      hwnd: hwnd.0 as isize,
      generation,
      regions,
      wants_keyboard
    });
  }
  if super::window::window_generation(hwnd) == Some(generation) {
    CAPTURE.store(wants_keyboard, Ordering::Release);
  } else {
    clear_interactive_snapshot(hwnd);
  }
}

pub(crate) fn clear_interactive_snapshot(hwnd: HWND) {
  if let Ok(mut snapshot) = interactive_snapshot().lock() {
    if snapshot
      .as_ref()
      .is_some_and(|snapshot| snapshot.hwnd == hwnd.0 as isize)
    {
      *snapshot = None;
      CAPTURE.store(false, Ordering::Release);
    }
  }
  super::cursor::invalidate_from_any_thread();
}

pub(super) fn current_interactive_snapshot(hwnd: HWND) -> Option<InteractiveSnapshot> {
  let snapshot = interactive_snapshot().lock().ok()?.clone()?;
  (snapshot.hwnd == hwnd.0 as isize && super::window::window_generation(hwnd) == Some(snapshot.generation))
    .then_some(snapshot)
}

pub(super) fn native_rect_contains(rect: NativeInteractiveRect, point: Pos2) -> bool {
  point.x >= rect.left && point.x <= rect.right && point.y >= rect.top && point.y <= rect.bottom
}

pub(super) fn cursor_interaction(hwnd: HWND) -> bool {
  let Some(snapshot) = current_interactive_snapshot(hwnd) else {
    return false;
  };
  let Ok(q) = queue().lock() else { return false };
  if !q.focused || unsafe { GetForegroundWindow() } != hwnd {
    return false;
  }
  let owned_drag = q.pressed_buttons.iter().any(|button| !q.game_buttons.contains(button));
  snapshot
    .regions
    .iter()
    .any(|rect| native_rect_contains(*rect, q.last_pos)) ||
    owned_drag
}

pub(crate) fn host_cursor_dispatch_eligible(hwnd: HWND) -> bool {
  let Ok(q) = queue().lock() else { return false };
  q.target == hwnd.0 as isize && q.focused && unsafe { GetForegroundWindow() } == hwnd
}

pub(super) fn refresh_cursor_eligibility(hwnd: HWND) {
  let observed_epoch = super::cursor::invalidation_epoch();
  let Some(snapshot) = current_interactive_snapshot(hwnd) else {
    super::cursor::clear_eligibility();
    super::cursor::withdraw_claim();
    return;
  };
  let Ok(q) = queue().lock() else {
    super::cursor::clear_eligibility();
    super::cursor::withdraw_claim();
    return;
  };
  let focused = q.focused;
  let hover = snapshot
    .regions
    .iter()
    .any(|rect| native_rect_contains(*rect, q.last_pos));
  let owned_drag = q.pressed_buttons.iter().any(|button| !q.game_buttons.contains(button));
  drop(q);
  super::cursor::publish_eligibility(hwnd, snapshot.generation, observed_epoch, focused, hover, owned_drag);
}

pub(super) fn sync_capture_locked(_q: &mut Queue, next: bool) {
  CAPTURE.store(next, Ordering::Release);
}

#[cfg(test)]
pub(crate) fn test_binding_hwnd() -> HWND {
  HWND(0x1001 as *mut std::ffi::c_void)
}

#[cfg(test)]
pub(crate) fn bind_test_target() -> (HWND, u64) {
  let hwnd = test_binding_hwnd();
  super::window::bind_target(hwnd);
  BOUND_HWND.store(hwnd.0 as isize, Ordering::Release);
  let generation = queue().lock().map(|q| q.generation).unwrap_or(0);
  (hwnd, generation)
}

#[cfg(test)]
pub(super) fn set_capture(enabled: bool) {
  let (hwnd, generation) = bind_test_target();
  let regions = if enabled {
    vec![Rect::from_min_size(Pos2::ZERO, egui::vec2(200.0, 200.0))]
  } else {
    Vec::new()
  };
  publish_interactive_snapshot(hwnd, generation, 1.0, &regions, enabled);
}
