//! A transient edge launcher: hover reveals its menu and resets the idle fade.

use egui::{Color32, Context, Id, Rect, Sense, Stroke, Vec2};

use super::{control, input, main_window, theme};

const LOGO_SIZE: usize = 288;
const LOGO_RGBA: &[u8; LOGO_SIZE * LOGO_SIZE * 4] = include_bytes!("assets/logo.rgba");
const HEIGHT: f32 = 144.0;
const WIDTH: f32 = 384.0;
const REVEAL_SECONDS: f32 = 0.18;
const IDLE_SECONDS: f64 = 5.0;
const FADE_SECONDS: f64 = 0.35;

#[derive(Clone, Copy)]
struct Visibility {
  last_active: f64,
  last_frame: f64,
  opacity: f32,
  expired: bool
}

impl Visibility {
  fn update(&mut self, now: f64, active: bool) {
    if self.expired {
      return;
    }
    if active {
      self.last_active = now;
    }
    let fading_out = now - self.last_active >= IDLE_SECONDS;
    // Only time after the idle deadline belongs to the fade-out, even if the
    // host stopped presenting frames for a while.
    let since = if fading_out {
      self.last_frame.max(self.last_active + IDLE_SECONDS)
    } else {
      self.last_frame
    };
    let step = ((now - since).max(0.0) / FADE_SECONDS) as f32;
    self.opacity = (self.opacity + if fading_out { -step } else { step }).clamp(0.0, 1.0);
    self.last_frame = now;
    self.expired = fading_out && self.opacity == 0.0;
  }
}

#[derive(Clone, Copy)]
struct Layout {
  logo: Rect,
  panel: Rect,
  scale: f32
}

impl Layout {
  fn for_screen(screen: Rect) -> Option<Self> {
    if !screen.is_finite() || !screen.is_positive() {
      return None;
    }
    let margin = 12.0_f32.min(screen.width() / 4.0).min(screen.height() / 4.0);
    let bounds = screen.shrink(margin);
    let scale = 1.0_f32.min(bounds.width() / WIDTH).min(bounds.height() / HEIGHT);
    let height = HEIGHT * scale;
    let top = (screen.top() + screen.height() * 0.44 - height / 2.0).clamp(bounds.top(), bounds.bottom() - height);
    let logo = Rect::from_min_size(egui::pos2(bounds.left(), top), Vec2::splat(height));
    let panel = Rect::from_min_size(
      logo.min + egui::vec2(152.0 * scale, 0.0),
      egui::vec2(232.0, HEIGHT) * scale
    );
    Some(Self { logo, panel, scale })
  }

  fn visible_rect(self, reveal: f32) -> Rect {
    Rect::from_min_max(
      self.logo.min,
      egui::pos2(
        egui::lerp(self.logo.right()..=self.panel.right(), reveal),
        self.logo.bottom()
      )
    )
  }

  fn action_rect(self, index: usize) -> Rect {
    Rect::from_min_size(
      self.panel.min + egui::vec2(12.0, 56.0 + 38.0 * index as f32) * self.scale,
      egui::vec2(208.0, 34.0) * self.scale
    )
  }
}

fn id() -> Id {
  Id::new("andromeda.splash")
}

pub(super) fn draw(context: &Context) {
  let id = id();
  let Some(layout) = Layout::for_screen(context.screen_rect()) else {
    return;
  };
  let previous = context.data(|data| data.get_temp::<f32>(id).unwrap_or(0.0));
  let layer = egui::LayerId::new(egui::Order::Foreground, id);
  let focused = context.memory(|memory| {
    ["logo", "plugins", "settings"]
      .iter()
      .any(|name| memory.has_focus(id.with(name)))
  });
  let hovered = context.rect_contains_pointer(layer, layout.visible_rect(previous));
  let hidden = control::main_window_visible();
  let active = !hidden && context.input(|input| input.focused) && (hovered || focused);
  let now = context.input(|input| input.time);
  let mut visibility = context
    .data(|data| data.get_temp::<Visibility>(id.with("visibility")))
    .unwrap_or(Visibility {
      last_active: now,
      last_frame: now,
      opacity: 0.0,
      expired: false
    });
  visibility.update(now, active);
  context.data_mut(|data| data.insert_temp(id.with("visibility"), visibility));
  if hidden || visibility.expired {
    context.animate_bool_with_time(id.with("reveal"), false, 0.0);
    context.data_mut(|data| data.insert_temp(id, 0.0_f32));
    context.memory_mut(|memory| {
      for name in ["logo", "plugins", "settings"] {
        memory.surrender_focus(id.with(name));
      }
    });
    return;
  }
  if visibility.opacity < 1.0 {
    context.request_repaint();
  } else {
    context.request_repaint_after(std::time::Duration::from_secs_f64(
      (visibility.last_active + IDLE_SECONDS - now).max(0.0)
    ));
  }
  let progress = context.animate_bool_with_time(id.with("reveal"), active, REVEAL_SECONDS);
  // Symmetric easing keeps an interrupted reveal continuous in either direction.
  let reveal = progress * progress * (3.0 - 2.0 * progress);
  context.data_mut(|data| data.insert_temp(id, reveal));
  let visible = layout.visible_rect(reveal);
  egui::Area::new(id)
    .order(egui::Order::Foreground)
    .fixed_pos(layout.logo.min)
    .constrain(false) // Layout already clamps; do not constrain using last frame's animated width.
    .default_size(visible.size())
    .fade_in(false)
    .sense(Sense::hover())
    .show(context, |ui| {
      ui.set_min_size(visible.size());
      ui.set_max_size(visible.size());
      ui.set_clip_rect(visible);
      ui.set_opacity(visibility.opacity);
      if reveal > 0.0 {
        let mut background = ui.painter().clone();
        background.multiply_opacity(reveal);
        background.rect_filled(
          visible,
          12.0,
          Color32::from_rgba_unmultiplied(theme::BACKGROUND.r(), theme::BACKGROUND.g(), theme::BACKGROUND.b(), 128)
        );
      }
      let logo = ui.interact(layout.logo, id.with("logo"), Sense::click());
      logo.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Open Andromeda plugins"));
      let texture = logo_texture(context);
      ui.painter().image(
        texture.id(),
        layout.logo,
        Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
        Color32::WHITE
      );
      if logo.has_focus() {
        ui.painter().rect_stroke(
          layout.logo.shrink(10.0 * layout.scale),
          12.0,
          Stroke::new(1.0_f32, theme::ACCENT),
          egui::StrokeKind::Inside
        );
      }
      if logo.clicked() {
        main_window::open_workspace(context, 0);
      }
      logo.on_hover_cursor(egui::CursorIcon::PointingHand);
      if reveal > 0.0 {
        draw_menu(ui, layout, reveal);
      }
      if ui.is_visible() && visibility.opacity > 0.0 {
        // The hidden panel must never reserve input space over the game.
        input::record_interactive_rect(visible);
      }
    });
}

fn logo_texture(context: &Context) -> egui::TextureHandle {
  let key = id().with("texture");
  context
    .data(|data| data.get_temp::<egui::TextureHandle>(key))
    .unwrap_or_else(|| {
      let texture = context.load_texture(
        "Andromeda galaxy",
        egui::ColorImage::from_rgba_unmultiplied([LOGO_SIZE, LOGO_SIZE], LOGO_RGBA),
        egui::TextureOptions::LINEAR
      );
      context.data_mut(|data| data.insert_temp(key, texture.clone()));
      texture
    })
}

fn draw_menu(ui: &mut egui::Ui, layout: Layout, reveal: f32) {
  let slide = egui::vec2(-12.0 * (1.0 - reveal) * layout.scale, 0.0);
  let panel = layout.panel.translate(slide);
  let mut painter = ui.painter().with_clip_rect(
    ui.clip_rect()
      .intersect(Rect::from_min_max(layout.logo.right_top(), layout.panel.right_bottom()))
  );
  painter.multiply_opacity(reveal);
  let heading = panel.min + egui::vec2(16.0, 15.0) * layout.scale;
  painter.text(
    heading,
    egui::Align2::LEFT_TOP,
    "Andromeda",
    theme::font(20.0 * layout.scale, true),
    theme::TEXT
  );
  painter.text(
    panel.right_top() + egui::vec2(-16.0, 23.0) * layout.scale,
    egui::Align2::RIGHT_CENTER,
    concat!("v", env!("CARGO_PKG_VERSION")),
    theme::font(11.0 * layout.scale, false),
    theme::MUTED
  );
  painter.hline(
    (panel.left() + 16.0 * layout.scale)..=(panel.right() - 16.0 * layout.scale),
    panel.top() + 46.0 * layout.scale,
    Stroke::new(1.0_f32, theme::BORDER)
  );
  for (index, (name, label, workspace)) in [("plugins", "Plugins", 0), ("settings", "Settings", 2)]
    .into_iter()
    .enumerate()
  {
    let rect = layout.action_rect(index).translate(slide);
    // Clipped, fading-in labels are not invisible clickable targets.
    let ready = reveal >= 0.99;
    let response = ui.interact(
      rect.intersect(painter.clip_rect()),
      id().with(name),
      if ready { Sense::click() } else { Sense::hover() }
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ready, label));
    if response.hovered() || response.has_focus() {
      painter.rect_filled(rect, 6.0, theme::PURPLE);
      painter.rect_filled(
        Rect::from_min_size(
          rect.min + egui::vec2(0.0, 8.0) * layout.scale,
          egui::vec2(2.0, 18.0) * layout.scale
        ),
        1.0,
        theme::ACCENT
      );
    }
    painter.text(
      rect.left_center() + egui::vec2(12.0, 0.0) * layout.scale,
      egui::Align2::LEFT_CENTER,
      label,
      theme::font(16.0 * layout.scale, false),
      theme::TEXT
    );
    painter.text(
      rect.right_center() - egui::vec2(12.0, 0.0) * layout.scale,
      egui::Align2::RIGHT_CENTER,
      "›",
      theme::font(20.0 * layout.scale, false),
      theme::ACCENT
    );
    if ready {
      if response.clicked() {
        main_window::open_workspace(ui.ctx(), workspace);
      }
      response.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
  }
}

#[cfg(test)]
mod tests;
