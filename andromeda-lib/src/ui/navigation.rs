//! Stable-width, keyboard-focusable workspace navigation.

use egui::{Align, Layout, Rect, Response, Sense, Stroke, Ui, Vec2};

use super::theme;
use crate::plugins::PluginView;

pub(super) fn draw(ui: &mut Ui, plugins: &[PluginView], workspace: &mut usize) {
  let row = ui.horizontal(|ui| {
    ui.spacing_mut().item_spacing.x = 8.0;
    tab(ui, workspace, 0, "Installed Plugins", Some(plugins.len()));
    tab(ui, workspace, 1, "All Plugins", None);
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
      tab(ui, workspace, 2, "Settings", None);
    });
  });
  ui.add_space(6.0);
  ui.painter().hline(
    row.response.rect.x_range(),
    ui.cursor().top(),
    Stroke::new(1.0, theme::BORDER)
  );
  ui.add_space(10.0);
}

fn tab(ui: &mut Ui, workspace: &mut usize, index: usize, label: &str, count: Option<usize>) {
  let response = ui
    .push_id(("workspace-tab", index), |ui| {
      button(ui, *workspace == index, label, count)
    })
    .inner;
  #[cfg(test)]
  {
    super::test_observer::record_workspace(index, response.rect);
    super::test_observer::record_tab(index, response.id, response.rect);
  }
  if response.clicked() {
    *workspace = index;
  }
}

pub(super) fn button(ui: &mut Ui, selected: bool, label: &str, count: Option<usize>) -> Response {
  // The same font and padding in both states keep adjacent tabs stationary.
  let text = ui.painter().layout_no_wrap(
    label.into(),
    theme::font(14.0, true),
    if selected { theme::TEXT } else { theme::MUTED }
  );
  let badge = count.map(|count| {
    ui.painter().layout_no_wrap(
      count.to_string(),
      theme::font(12.0, true),
      if selected { theme::TEXT } else { theme::ACCENT }
    )
  });
  let badge_width = badge.as_ref().map_or(0.0, |galley| galley.size().x.max(12.0) + 14.0);
  let width = text.size().x + 28.0 + if badge.is_some() { badge_width + 10.0 } else { 0.0 };
  let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 32.0), Sense::click());
  response
    .widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, ui.is_enabled(), selected, label));
  let fill = if selected {
    theme::PURPLE
  } else if response.hovered() {
    theme::HOVER
  } else {
    theme::BACKGROUND
  };
  ui.painter().rect_filled(rect, theme::CONTROL_RADIUS, fill);
  if selected {
    ui.painter().hline(
      rect.shrink(8.0).x_range(),
      rect.bottom() - 1.0,
      Stroke::new(2.0, theme::ACCENT)
    );
  }
  if response.has_focus() {
    ui.painter().rect_stroke(
      rect,
      theme::CONTROL_RADIUS,
      Stroke::new(1.0, theme::ACCENT),
      egui::StrokeKind::Inside
    );
  }
  ui.painter().galley(
    egui::pos2(rect.left() + 14.0, rect.center().y - text.size().y / 2.0),
    text,
    theme::TEXT
  );
  if let Some(badge) = badge {
    let badge_rect = Rect::from_center_size(
      egui::pos2(rect.right() - 14.0 - badge_width / 2.0, rect.center().y),
      Vec2::new(badge_width, 20.0)
    );
    ui.painter().rect_filled(
      badge_rect,
      theme::CONTROL_RADIUS,
      if selected { theme::ACCENT_FILL } else { theme::BUTTON }
    );
    ui.painter()
      .galley(badge_rect.center() - badge.size() / 2.0, badge, theme::ACCENT);
  }
  response.on_hover_cursor(egui::CursorIcon::PointingHand)
}
