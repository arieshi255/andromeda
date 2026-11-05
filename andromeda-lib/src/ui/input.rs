use std::cell::{Cell, RefCell};

use egui::{Context, Rect};

#[derive(Default)]
pub(crate) struct FrameInputRegions {
  pub(crate) regions: Vec<Rect>,
  pub(crate) wants_keyboard: bool
}

thread_local! {
  static FRAME_REGIONS: RefCell<Vec<Rect>> = const { RefCell::new(Vec::new()) };
  static KEYBOARD_CLAIM: Cell<bool> = const { Cell::new(false) };
}

pub(crate) fn begin_frame() {
  FRAME_REGIONS.with(|regions| regions.borrow_mut().clear());
  KEYBOARD_CLAIM.with(|claim| claim.set(false));
}

/// Modal controls need keyboard delivery even before any widget gains focus.
/// This claim is frame-local, so it cannot outlive the UI that requested it.
pub(crate) fn claim_keyboard() {
  KEYBOARD_CLAIM.with(|claim| claim.set(true));
}

pub(crate) fn record_interactive_rect(rect: Rect) {
  if rect.min.x.is_finite() &&
    rect.min.y.is_finite() &&
    rect.max.x.is_finite() &&
    rect.max.y.is_finite() &&
    rect.min.x <= rect.max.x &&
    rect.min.y <= rect.max.y
  {
    FRAME_REGIONS.with(|regions| regions.borrow_mut().push(rect));
  }
}

pub(crate) fn finish_frame(context: &Context) -> FrameInputRegions {
  FrameInputRegions {
    regions: FRAME_REGIONS.with(|regions| std::mem::take(&mut *regions.borrow_mut())),
    wants_keyboard: KEYBOARD_CLAIM.with(|claim| claim.replace(false)) || context.wants_keyboard_input()
  }
}
