use super::*;
use egui::{Event, FullOutput, Modifiers, PointerButton, Pos2, RawInput};

struct Harness {
  context: Context,
  screen: Rect,
  time: f64,
  focused: bool
}

impl Harness {
  fn new() -> Self {
    control::hide_main_window();
    let context = Context::default();
    theme::install_fonts(&context);
    context.options_mut(|options| options.max_passes = std::num::NonZeroUsize::new(1).unwrap());
    Self {
      context,
      screen: Rect::from_min_size(Pos2::ZERO, egui::vec2(1280.0, 720.0)),
      time: 0.0,
      focused: true
    }
  }

  fn layout(&self) -> Layout {
    Layout::for_screen(self.screen).unwrap()
  }

  fn frame(&mut self, events: Vec<Event>) -> (FullOutput, input::FrameInputRegions) {
    self.time += 1.0 / 60.0;
    input::begin_frame();
    let output = self.context.run(
      RawInput {
        screen_rect: Some(self.screen),
        time: Some(self.time),
        focused: self.focused,
        events,
        ..Default::default()
      },
      draw
    );
    (output, input::finish_frame(&self.context))
  }

  fn settle(&mut self, position: Pos2) -> (FullOutput, input::FrameInputRegions) {
    self.frame(vec![Event::PointerMoved(position)]);
    for _ in 0..15 {
      self.frame(Vec::new());
    }
    self.frame(Vec::new())
  }

  fn reveal(&self) -> f32 {
    self.context.data(|data| data.get_temp::<f32>(id()).unwrap_or(0.0))
  }

  fn click(&mut self, position: Pos2) {
    for pressed in [true, false] {
      self.frame(vec![
        Event::PointerMoved(position),
        Event::PointerButton {
          pos: position,
          button: PointerButton::Primary,
          pressed,
          modifiers: Modifiers::default()
        },
      ]);
    }
  }
}

fn texts(output: &FullOutput) -> Vec<&str> {
  output
    .shapes
    .iter()
    .filter_map(|shape| match &shape.shape {
      egui::Shape::Text(text) => Some(text.galley.text()),
      _ => None
    })
    .collect()
}

#[test]
fn placement_is_left_aligned_above_center_and_clamped_on_small_viewports() {
  for size in [
    [1920.0, 1080.0],
    [1280.0, 720.0],
    [800.0, 600.0],
    [640.0, 360.0],
    [320.0, 200.0],
    [200.0, 100.0],
    [80.0, 60.0],
    [1.0, 1.0]
  ] {
    for origin in [Pos2::ZERO, egui::pos2(25.0, 40.0)] {
      let screen = Rect::from_min_size(origin, Vec2::from(size));
      let layout = Layout::for_screen(screen).unwrap();
      assert!(
        screen.expand(0.001).contains_rect(layout.visible_rect(1.0)),
        "{screen:?}"
      );
      assert!(layout.scale > 0.0 && layout.scale <= 1.0);
      assert_eq!(layout.visible_rect(0.0), layout.logo);
      assert!(layout.logo.center().y <= screen.center().y + 0.001);
      if size[0] >= 384.0 + 24.0 && size[1] >= 200.0 {
        assert!((layout.logo.center().y - (screen.top() + screen.height() * 0.44)).abs() < 0.001);
        assert_eq!(layout.logo.left(), screen.left() + 12.0);
      }
    }
  }
  assert!(Layout::for_screen(Rect::NOTHING).is_none());
  assert!(Layout::for_screen(Rect::from_min_size(Pos2::ZERO, Vec2::ZERO)).is_none());
}

#[test]
fn idle_splash_is_only_the_cached_logo_and_never_captures_the_hidden_panel() {
  let _guard = control::test_lock();
  let mut harness = Harness::new();
  let (first, _) = harness.frame(Vec::new());
  let (texture, delta) = first
    .textures_delta
    .set
    .iter()
    .find(|(_, delta)| delta.image.size() == [LOGO_SIZE, LOGO_SIZE])
    .expect("embedded logo uploaded");
  let egui::ImageData::Color(image) = &delta.image;
  assert!(image.pixels.iter().any(|pixel| pixel.a() == 0));
  assert!(image.pixels.iter().any(|pixel| pixel.a() > 240));
  let (idle, input) = harness.frame(Vec::new());
  assert!(texts(&idle).is_empty(), "no heading, version, or actions at rest");
  assert!(
    idle
      .shapes
      .iter()
      .any(|shape| matches!(&shape.shape, egui::Shape::Mesh(mesh) if mesh.texture_id == *texture))
  );
  assert!(!idle.textures_delta.set.iter().any(|(id, _)| id == texture));
  assert_eq!(input.regions, [harness.layout().logo]);
  assert!(!input.wants_keyboard);
  let (idle, input) = harness.settle(harness.layout().panel.center());
  assert_eq!(harness.reveal(), 0.0, "the invisible menu cannot trigger hover");
  assert!(
    idle
      .shapes
      .iter()
      .any(|shape| matches!(&shape.shape, egui::Shape::Mesh(mesh) if mesh.texture_id == *texture))
  );
  assert_eq!(input.regions, [harness.layout().logo]);
}

#[test]
fn hover_reveals_smoothly_stays_open_across_the_gap_and_collapses_on_exit() {
  let _guard = control::test_lock();
  let mut harness = Harness::new();
  harness.frame(Vec::new());
  harness.frame(Vec::new());
  harness.frame(vec![Event::PointerMoved(harness.layout().logo.center())]);
  let mut intermediate = Vec::new();
  for _ in 0..5 {
    harness.frame(Vec::new());
    intermediate.push(harness.reveal());
  }
  assert!(intermediate.iter().all(|value| *value > 0.0 && *value < 1.0));
  assert!(intermediate.windows(2).all(|values| values[0] < values[1]));
  let (expanded, regions) = harness.settle(harness.layout().logo.center());
  assert_eq!(harness.reveal(), 1.0);
  for label in [
    "Andromeda",
    concat!("v", env!("CARGO_PKG_VERSION")),
    "Plugins",
    "Settings"
  ] {
    assert!(texts(&expanded).contains(&label), "missing {label}");
  }
  assert_eq!(regions.regions, [harness.layout().visible_rect(1.0)]);
  let gap = harness.layout().logo.right_center() + egui::vec2(4.0, 0.0);
  harness.settle(gap);
  assert_eq!(harness.reveal(), 1.0, "crossing from logo to panel cannot collapse it");
  harness.settle(harness.layout().action_rect(1).center());
  assert_eq!(harness.reveal(), 1.0);
  harness.frame(vec![Event::PointerMoved(egui::pos2(1200.0, 650.0))]);
  harness.frame(Vec::new());
  assert!(harness.reveal() > 0.0 && harness.reveal() < 1.0, "exit animates, too");
  let (collapsed, regions) = harness.settle(egui::pos2(1200.0, 650.0));
  assert_eq!(harness.reveal(), 0.0);
  assert!(texts(&collapsed).is_empty());
  assert_eq!(regions.regions, [harness.layout().logo]);
}

#[test]
fn menu_clicks_open_the_actual_plugins_and_settings_workspaces() {
  let _guard = control::test_lock();
  for (index, workspace) in [(0, 0usize), (1, 2usize)] {
    let mut harness = Harness::new();
    harness.frame(Vec::new());
    harness.settle(harness.layout().logo.center());
    let action = harness.layout().action_rect(index).center();
    harness.settle(action);
    harness.click(action);
    assert!(control::main_window_visible());
    assert_eq!(
      harness
        .context
        .data(|data| data.get_temp::<usize>(Id::new("andromeda.workspace"))),
      Some(workspace)
    );
    control::hide_main_window();
  }
}

#[test]
fn keyboard_focus_reveals_the_menu_and_enter_activates_settings() {
  let _guard = control::test_lock();
  let mut harness = Harness::new();
  harness.frame(Vec::new());
  harness
    .context
    .memory_mut(|memory| memory.request_focus(id().with("logo")));
  harness.settle(egui::pos2(1200.0, 650.0));
  assert_eq!(harness.reveal(), 1.0);
  harness
    .context
    .memory_mut(|memory| memory.request_focus(id().with("settings")));
  for pressed in [true, false] {
    harness.frame(vec![Event::Key {
      key: egui::Key::Enter,
      physical_key: None,
      pressed,
      repeat: false,
      modifiers: Modifiers::default()
    }]);
  }
  assert!(control::main_window_visible());
  assert_eq!(
    harness
      .context
      .data(|data| data.get_temp::<usize>(Id::new("andromeda.workspace"))),
    Some(2)
  );
  control::hide_main_window();
}

#[test]
fn opening_the_main_window_hides_the_splash_and_closing_restores_logo_only() {
  let _guard = control::test_lock();
  let mut harness = Harness::new();
  harness.frame(Vec::new());
  harness.settle(harness.layout().logo.center());
  harness.settle(harness.layout().panel.center());
  control::show_main_window();
  let (hidden, input) = harness.frame(Vec::new());
  assert!(hidden.shapes.is_empty());
  assert!(input.regions.is_empty());
  assert_eq!(harness.reveal(), 0.0);
  control::hide_main_window();
  let (restored, input) = harness.frame(Vec::new());
  assert!(texts(&restored).is_empty());
  assert_eq!(input.regions, [harness.layout().logo]);
}

#[test]
fn resizing_an_expanded_splash_reclamps_rendering_and_input_immediately() {
  let _guard = control::test_lock();
  let mut harness = Harness::new();
  harness.frame(Vec::new());
  harness.settle(harness.layout().logo.center());
  for size in [
    egui::vec2(320.0, 200.0),
    egui::vec2(200.0, 100.0),
    egui::vec2(1920.0, 1080.0)
  ] {
    harness.screen = Rect::from_min_size(Pos2::ZERO, size);
    let (_, input) = harness.frame(vec![Event::PointerMoved(harness.layout().logo.center())]);
    assert_eq!(input.regions.len(), 1);
    assert!(harness.screen.expand(0.001).contains_rect(input.regions[0]));
    assert_eq!(input.regions[0], harness.layout().visible_rect(harness.reveal()));
  }
}

#[test]
fn clipped_actions_cannot_activate_during_the_reveal() {
  let _guard = control::test_lock();
  let mut harness = Harness::new();
  harness.frame(Vec::new());
  harness.frame(Vec::new());
  harness.frame(vec![Event::PointerMoved(harness.layout().logo.center())]);
  harness.frame(Vec::new());
  assert!(harness.reveal() > 0.0 && harness.reveal() < 0.5);
  harness.click(harness.layout().action_rect(0).center());
  assert!(!control::main_window_visible());
  assert_eq!(
    harness
      .context
      .data(|data| data.get_temp::<usize>(Id::new("andromeda.workspace"))),
    None
  );
}

#[test]
fn reversing_a_reveal_is_continuous_and_focus_loss_releases_the_menu() {
  let _guard = control::test_lock();
  let mut harness = Harness::new();
  harness.frame(Vec::new());
  harness.frame(Vec::new());
  harness.frame(vec![Event::PointerMoved(harness.layout().logo.center())]);
  for _ in 0..4 {
    harness.frame(Vec::new());
  }
  let before_exit = harness.reveal();
  harness.frame(vec![Event::PointerMoved(egui::pos2(1200.0, 650.0))]);
  let after_exit = harness.reveal();
  assert!(after_exit > 0.0 && after_exit < before_exit);
  assert!((before_exit - after_exit).abs() < 0.2);
  harness.frame(vec![Event::PointerMoved(harness.layout().logo.center())]);
  assert!(harness.reveal() > after_exit);
  harness.settle(harness.layout().logo.center());
  harness.focused = false;
  harness.frame(Vec::new());
  for _ in 0..16 {
    harness.frame(Vec::new());
  }
  assert_eq!(harness.reveal(), 0.0);
}

fn opacity(harness: &Harness) -> f32 {
  harness
    .context
    .data(|data| data.get_temp::<Visibility>(id().with("visibility")).unwrap().opacity)
}

#[test]
fn splash_fades_in_then_expires_after_idle_deadline_without_leaving_input_regions() {
  let _guard = control::test_lock();
  let mut harness = Harness::new();
  let (_, input) = harness.frame(Vec::new());
  assert_eq!(opacity(&harness), 0.0);
  assert!(input.regions.is_empty());
  harness.time = 0.15;
  harness.frame(Vec::new());
  assert!(opacity(&harness) > 0.0 && opacity(&harness) < 1.0);
  harness.time = 1.0;
  harness.frame(Vec::new());
  assert_eq!(opacity(&harness), 1.0);
  harness.time = IDLE_SECONDS + 0.15;
  harness.frame(Vec::new());
  assert!(opacity(&harness) > 0.0 && opacity(&harness) < 1.0);
  harness.time = IDLE_SECONDS + 0.5;
  let (expired, input) = harness.frame(Vec::new());
  assert!(expired.shapes.is_empty());
  assert!(input.regions.is_empty());
  assert!(!input.wants_keyboard);
  let (expired, input) = harness.settle(harness.layout().logo.center());
  assert!(
    expired.shapes.is_empty(),
    "expired splash must not return as an invisible hover target"
  );
  assert!(input.regions.is_empty());
}

#[test]
fn hovering_resets_the_idle_deadline_and_reverses_an_in_progress_fade() {
  let _guard = control::test_lock();
  let mut harness = Harness::new();
  harness.frame(Vec::new());
  harness.settle(harness.layout().logo.center());
  harness.time = 20.0;
  harness.frame(Vec::new());
  assert_eq!(opacity(&harness), 1.0, "continued hover outlives the startup deadline");
  harness.frame(vec![Event::PointerMoved(egui::pos2(1200.0, 650.0))]);
  harness.time = 20.0 + IDLE_SECONDS - 0.1;
  harness.frame(Vec::new());
  assert_eq!(opacity(&harness), 1.0);
  harness.time = 20.0 + IDLE_SECONDS + 0.15;
  harness.frame(Vec::new());
  let fading = opacity(&harness);
  assert!(fading > 0.0 && fading < 1.0);
  harness.frame(vec![Event::PointerMoved(harness.layout().logo.center())]);
  assert!(opacity(&harness) > fading, "hover must reverse fade without snapping");
  assert!(opacity(&harness) < 1.0);
  harness.settle(harness.layout().logo.center());
  assert_eq!(opacity(&harness), 1.0);
  harness.frame(vec![Event::PointerMoved(egui::pos2(1200.0, 650.0))]);
  harness.time += IDLE_SECONDS - 1.0;
  harness.frame(Vec::new());
  assert_eq!(opacity(&harness), 1.0, "hover started a fresh idle countdown");
  harness.time += 2.0;
  let (expired, input) = harness.frame(Vec::new());
  assert!(expired.shapes.is_empty());
  assert!(input.regions.is_empty());
}

#[test]
fn logo_and_menu_share_one_translucent_borderless_background() {
  let _guard = control::test_lock();
  let mut harness = Harness::new();
  harness.frame(Vec::new());
  harness.time = 1.0;
  let (idle, _) = harness.frame(Vec::new());
  let backgrounds = |output: &FullOutput| {
    output
      .shapes
      .iter()
      .filter_map(|shape| match &shape.shape {
        egui::Shape::Rect(rect) => Some(rect.clone()),
        _ => None
      })
      .collect::<Vec<_>>()
  };
  assert!(backgrounds(&idle).is_empty(), "idle logo has no background");
  let (expanded, _) = harness.settle(harness.layout().logo.center());
  let expanded_rects = backgrounds(&expanded);
  assert_eq!(
    expanded_rects.len(),
    1,
    "one continuous background behind both logo and menu"
  );
  assert_eq!(expanded_rects[0].rect, harness.layout().visible_rect(1.0));
  assert_eq!(expanded_rects[0].fill.a(), 128);
  assert!(expanded_rects[0].stroke.is_empty());
  let (collapsed, _) = harness.settle(egui::pos2(1200.0, 650.0));
  assert!(
    backgrounds(&collapsed).is_empty(),
    "background disappears with the menu"
  );
  // Keep the menu focused to reveal it during startup fade in a fresh context.
  let mut fading = Harness::new();
  fading.frame(Vec::new());
  fading
    .context
    .memory_mut(|memory| memory.request_focus(id().with("logo")));
  fading.frame(Vec::new());
  let (output, _) = fading.frame(Vec::new());
  let title = output
    .shapes
    .iter()
    .find_map(|shape| match &shape.shape {
      egui::Shape::Text(text) if text.galley.text() == "Andromeda" => Some(text),
      _ => None
    })
    .expect("revealing heading");
  assert!(
    title.fallback_color.a() as f32 <= (255.0 * opacity(&fading)).ceil(),
    "menu must inherit the whole-splash fade"
  );
}
