//! Real Win32 producer/egui frame handoff, without a game or user configuration.

use super::super::{capture::*, input::*, state::*};
use super::support::*;
use crate::plugins::repositories::{CatalogReleaseSnapshot, InstallPlanPreview, PlannedRelease, RepositorySnapshot};
use crate::ui::repository_view::{Actions, catalog};
use std::{
  collections::BTreeMap,
  sync::{
    Arc,
    atomic::{AtomicUsize, Ordering}
  }
};

static CANCELS: AtomicUsize = AtomicUsize::new(0);
fn cancel() -> Result<(), String> {
  CANCELS.fetch_add(1, Ordering::Relaxed);
  Ok(())
}
fn one(_: String) -> Result<(), String> {
  Ok(())
}
fn three(_: String, _: String, _: String) -> Result<(), String> {
  Ok(())
}
fn none() -> Result<(), String> {
  Ok(())
}

fn fixture() -> RepositorySnapshot {
  let root = PlannedRelease {
    id: "fixture.modal".into(),
    version: "1.0.0".into(),
    repository_url: "https://fixture.invalid/repo.json".into(),
    from_version: None
  };
  RepositorySnapshot {
    catalog: Arc::new(vec![CatalogReleaseSnapshot {
      id: root.id.clone(),
      version: root.version.clone(),
      repository_url: root.repository_url.clone(),
      name: Some("Modal fixture".into()),
      description: None,
      game_support: "Game independent".into(),
      download_url: "https://fixture.invalid/plugin.zip".into(),
      sha256: "a".repeat(64),
      dependencies: BTreeMap::new()
    }]),
    plan: Some(InstallPlanPreview {
      token: "never-downloaded".into(),
      id: root.id.clone(),
      version: root.version.clone(),
      root: root.clone(),
      dependencies: vec![],
      changed: vec![root],
      generation: 1
    }),
    ..Default::default()
  }
}

fn draw_and_publish(
  context: &egui::Context,
  snapshot: &RepositorySnapshot,
  mut input: egui::RawInput
) -> crate::ui::input::FrameInputRegions {
  input.screen_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1200.0, 800.0)));
  input.focused = true;
  crate::ui::input::begin_frame();
  let _ = context.run(input, |context| {
    egui::CentralPanel::default().show(context, |ui| {
      catalog(
        ui,
        snapshot,
        Actions {
          add: one,
          remove: one,
          sync: none,
          review: three,
          confirm: one,
          cancel
        }
      );
    });
  });
  let claims = crate::ui::input::finish_frame(context);
  let (hwnd, generation) = bind_test_target();
  publish_interactive_snapshot(hwnd, generation, 1.0, &claims.regions, claims.wants_keyboard);
  claims
}

#[test]
fn review_modal_claims_native_keyboard_and_backdrop_then_releases_capture() {
  let _guard = test_lock();
  CANCELS.store(0, Ordering::Relaxed);
  let (hwnd, _) = bind_test_target();
  record_message(hwnd, WM_KILLFOCUS, 0, 0);
  let _ = take_input(hwnd);
  record_message(hwnd, WM_SETFOCUS, 0, 0);
  let context = crate::ui::UiFrameState::new().egui;
  let mut snapshot = fixture();
  for _ in 0..3 {
    draw_and_publish(&context, &snapshot, take_input(hwnd));
  }
  assert!(
    !context.wants_keyboard_input(),
    "fixture starts without a focused widget"
  );
  assert!(
    current_interactive_snapshot(hwnd).unwrap().wants_keyboard,
    "modal must explicitly claim keyboard delivery"
  );

  let outside = packed_point(egui::pos2(1150.0, 750.0));
  assert!(!record_message(hwnd, WM_MOUSEMOVE, 0, outside));
  assert!(
    record_message(hwnd, WM_LBUTTONDOWN, 0, outside),
    "backdrop click must not reach host"
  );
  assert!(record_message(hwnd, WM_LBUTTONUP, 0, outside));
  draw_and_publish(&context, &snapshot, take_input(hwnd));
  assert_eq!(CANCELS.load(Ordering::Relaxed), 1, "native backdrop click cancels");

  // Reopen the reviewed snapshot with no focused widget, then deliver real VKs
  // through record_message/take_input, rather than injecting egui key events.
  let context = crate::ui::UiFrameState::new().egui;
  for _ in 0..3 {
    draw_and_publish(&context, &snapshot, take_input(hwnd));
  }
  assert!(record_message(hwnd, WM_KEYDOWN, 0x09, 0), "Tab belongs to modal");
  assert!(record_message(hwnd, WM_KEYUP, 0x09, 0));
  draw_and_publish(&context, &snapshot, take_input(hwnd));
  assert!(record_message(hwnd, WM_KEYDOWN, 0x1B, 0), "Escape must not reach host");
  assert!(record_message(hwnd, WM_KEYUP, 0x1B, 0));
  draw_and_publish(&context, &snapshot, take_input(hwnd));
  assert_eq!(CANCELS.load(Ordering::Relaxed), 2, "native Escape cancels review");

  snapshot.plan = None; // the worker acknowledges cancellation
  for _ in 0..3 {
    draw_and_publish(&context, &snapshot, take_input(hwnd));
  }
  assert!(
    !current_interactive_snapshot(hwnd).unwrap().wants_keyboard,
    "closing must release the explicit claim"
  );
  assert!(
    !record_message(hwnd, WM_KEYDOWN, 0x25, 0),
    "host keyboard delivery resumes"
  );
  assert!(!record_message(hwnd, WM_KEYUP, 0x25, 0));
  assert!(
    !record_message(hwnd, WM_LBUTTONDOWN, 0, outside),
    "no stale backdrop after close"
  );
  assert!(!record_message(hwnd, WM_LBUTTONUP, 0, outside));
}
