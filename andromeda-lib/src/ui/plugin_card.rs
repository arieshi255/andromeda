use egui::{Color32, Rect, RichText, Sense, Stroke, Vec2};

use super::theme;
use crate::plugins::{PluginState, PluginView};

pub(super) fn display_name(plugin: &PluginView) -> String {
  if !plugin.name.trim().is_empty() && plugin.name != plugin.id {
    return plugin.name.clone();
  }
  plugin
    .id
    .rsplit('.')
    .next()
    .unwrap_or(&plugin.id)
    .split(['-', '_'])
    .map(|word| {
      if matches!(word, "ui" | "api") {
        word.to_uppercase()
      } else {
        let mut chars = word.chars();
        chars
          .next()
          .map(|first| first.to_uppercase().collect::<String>() + chars.as_str())
          .unwrap_or_default()
      }
    })
    .collect::<Vec<_>>()
    .join(" ")
}

fn icon(ui: &egui::Ui, rect: Rect, plugin: &PluginView) {
  ui.painter().rect_filled(rect, theme::PANEL_RADIUS, theme::PURPLE);
  if let Some(logo) = &plugin.logo {
    let key = egui::Id::new(("andromeda.plugin-logo", std::sync::Arc::as_ptr(logo) as usize));
    // Retain the source alongside its texture so pointer identity cannot be
    // reused while a cached texture still exists. No disk I/O on this thread.
    type CachedLogo = (std::sync::Arc<crate::plugins::PluginLogo>, egui::TextureHandle);
    let (_, texture) = ui
      .ctx()
      .data(|data| data.get_temp::<CachedLogo>(key))
      .unwrap_or_else(|| {
        let texture = ui.ctx().load_texture(
          format!("{} logo", plugin.id),
          egui::ColorImage::from_rgba_unmultiplied(logo.size, &logo.rgba),
          egui::TextureOptions::LINEAR
        );
        let cached = (logo.clone(), texture);
        ui.ctx().data_mut(|data| data.insert_temp(key, cached.clone()));
        cached
      });
    let size = texture.size_vec2();
    let bounds = rect.shrink(6.0);
    let scale = (bounds.width() / size.x).min(bounds.height() / size.y);
    ui.painter().image(
      texture.id(),
      Rect::from_center_size(rect.center(), size * scale),
      Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
      Color32::WHITE
    );
  } else {
    let initial = display_name(plugin)
      .trim()
      .chars()
      .next()
      .map(|letter| letter.to_uppercase().collect::<String>())
      .unwrap_or_else(|| "?".into());
    ui.painter().text(
      rect.center(),
      egui::Align2::CENTER_CENTER,
      initial,
      theme::font(32.0, true),
      theme::ACCENT
    );
  }
}

pub(super) fn draw(ui: &mut egui::Ui, plugin: &PluginView, selected: Option<&crate::SelectedVersion>) {
  let failed = matches!(
    plugin.state,
    PluginState::Failed | PluginState::Incompatible | PluginState::Quarantined
  );
  let text = theme::TEXT;
  let width = ui.available_width();
  let content_width = (width - 104.0).max(1.0);
  let id = egui::Id::new(("andromeda.plugin-expanded", &plugin.id));
  let mut expanded = ui.ctx().data(|data| data.get_temp::<bool>(id).unwrap_or(false));
  let header = Rect::from_min_size(ui.cursor().min, Vec2::new(width, 80.0));
  let response = ui.interact(header, id, Sense::click());
  if response.clicked() {
    expanded = !expanded;
    ui.ctx().data_mut(|data| data.insert_temp(id, expanded));
  }
  response.widget_info(|| {
    egui::WidgetInfo::selected(
      egui::WidgetType::CollapsingHeader,
      ui.is_enabled(),
      expanded,
      display_name(plugin)
    )
  });

  // Only the header participates in expansion, so clicking an action or selecting
  // body text cannot collapse the card. Its fixed height never depends on text.
  let single_line = |value: String, size: f32, bold: bool, color: Color32, width: f32| {
    let mut job = egui::text::LayoutJob::simple(value, theme::font(size, bold), color, width.max(1.0));
    job.wrap.max_rows = 1;
    ui.painter().layout_job(job)
  };
  let name = single_line(display_name(plugin), 20.0, true, text, content_width - 28.0);
  let status_color = if failed || plugin.state == PluginState::RestartRequired {
    theme::WARNING
  } else if plugin.state.is_loaded() {
    theme::SUCCESS
  } else {
    theme::MUTED
  };
  let status = ui.painter().layout_no_wrap(
    super::state_label(&plugin.state).into(),
    theme::font(12.0, false),
    status_color
  );
  let games = single_line(
    plugin.game_support.clone(),
    12.0,
    false,
    theme::BLUE,
    content_width - status.size().x - 32.0
  );
  let body = expanded.then(|| {
    let description = ui.painter().layout(
      plugin.description.as_deref().unwrap_or(&plugin.id).into(),
      theme::font(15.0, false),
      theme::MUTED,
      content_width
    );
    let metadata = plugin.version.as_ref().map(|version| {
      let mut text = format!(
        "v{version} · {}",
        plugin.repository_url.as_deref().unwrap_or("local plugin")
      );
      if let Some(next) = selected.filter(|next| next.version != *version) {
        let transition = if plugin.state == PluginState::RestartRequired {
          format!("Restart required: v{}", next.version)
        } else {
          format!("Selected v{} · runtime status unchanged", next.version)
        };
        text.push_str(&format!("\n{transition}"));
      }
      ui.painter()
        .layout(text, theme::font(11.0, false), theme::MUTED, content_width)
    });
    (description, metadata)
  });
  let body_height = body.as_ref().map_or(0.0, |(description, metadata)| {
    8.0 + description.size().y + metadata.as_ref().map_or(0.0, |text| 6.0 + text.size().y) + 12.0 + 32.0 + 12.0
  });
  let (rect, _) = ui.allocate_exact_size(Vec2::new(width, header.height() + body_height), Sense::hover());
  ui.painter().rect_filled(rect, theme::PANEL_RADIUS, theme::CARD);
  ui.painter().rect_stroke(
    rect,
    theme::PANEL_RADIUS,
    Stroke::new(
      1.0,
      if response.has_focus() {
        theme::ACCENT
      } else if response.hovered() {
        theme::HOVER
      } else {
        theme::BORDER
      }
    ),
    egui::StrokeKind::Inside
  );
  icon(
    ui,
    Rect::from_min_size(header.min + Vec2::new(16.0, 12.0), Vec2::splat(56.0)),
    plugin
  );
  let text_pos = header.min + Vec2::new(88.0, 12.0);
  ui.painter().galley(text_pos, name, text);
  let games_pos = header.min + Vec2::new(88.0, 48.0);
  ui.painter().galley(games_pos, games, theme::BLUE);
  let status_pos = egui::pos2(header.right() - 16.0 - status.size().x, games_pos.y);
  ui.painter()
    .circle_filled(status_pos + Vec2::new(-12.0, status.size().y / 2.0), 3.0, status_color);
  ui.painter().galley(status_pos, status, status_color);
  let arrow = egui::pos2(header.right() - 23.0, header.top() + 27.0);
  let points = if expanded {
    vec![
      arrow + Vec2::new(-4.0, -2.0),
      arrow + Vec2::new(0.0, 2.0),
      arrow + Vec2::new(4.0, -2.0),
    ]
  } else {
    vec![
      arrow + Vec2::new(-2.0, -4.0),
      arrow + Vec2::new(2.0, 0.0),
      arrow + Vec2::new(-2.0, 4.0),
    ]
  };
  ui.painter()
    .add(egui::Shape::line(points, Stroke::new(1.5, theme::MUTED)));
  response
    .on_hover_cursor(egui::CursorIcon::PointingHand)
    .on_hover_ui(|ui| {
      ui.label(display_name(plugin));
      ui.label(&plugin.id);
      ui.label(super::state_label(&plugin.state));
      ui.label(format!("Declared support: {}", plugin.game_support));
      if let Some(detail) = &plugin.detail {
        ui.label(detail);
      }
      if plugin.resident && !plugin.state.is_loaded() {
        ui.label("DLL remains resident until the game restarts.");
      }
    });
  #[cfg(test)]
  {
    super::test_observer::record_plugin_card(rect);
    if failed {
      super::test_observer::record_warning_plugin(&plugin.id);
    }
  }
  let Some((description, metadata)) = body else {
    return;
  };
  ui.painter().hline(
    text_pos.x..=rect.right() - 16.0,
    header.bottom(),
    Stroke::new(1.0, theme::BORDER)
  );
  let description_pos = egui::pos2(text_pos.x, header.bottom() + 8.0);
  let metadata_y = description_pos.y + description.size().y + 6.0;
  ui.painter().galley(description_pos, description, theme::MUTED);
  if let Some(metadata) = metadata {
    ui.painter()
      .galley(egui::pos2(text_pos.x, metadata_y), metadata, theme::MUTED);
  }
  let controls = Rect::from_min_size(
    egui::pos2(text_pos.x, rect.bottom() - 44.0),
    Vec2::new(content_width, 32.0)
  );
  draw_controls(ui, plugin, controls);
}

fn draw_controls(ui: &mut egui::Ui, plugin: &PluginView, controls: Rect) {
  // The loader owns eligibility for re-enabling; residency alone cannot decide it.
  let can_toggle =
    plugin.state.is_loaded() || (plugin.state == PluginState::Unloaded && crate::plugins::can_enable(&plugin.id));
  let text = theme::TEXT;
  ui.scope_builder(
    egui::UiBuilder::new()
      .id_salt(("andromeda.plugin-controls", &plugin.id))
      .max_rect(controls)
      .layout(egui::Layout::left_to_right(egui::Align::Center)),
    |ui| {
      ui.spacing_mut().item_spacing.x = 10.0;
      let open_enabled = plugin.state.is_loaded() && plugin.has_main_ui;
      let settings_enabled = plugin.state.is_loaded() && plugin.has_config_ui;
      let open = ui
        .add_enabled_ui(open_enabled, |ui| {
          ui.add_sized(
            [78.0, 32.0],
            egui::Button::new(
              RichText::new("Open")
                .font(theme::font(14.0, false))
                .color(if open_enabled { theme::TEXT } else { theme::MUTED })
            )
            .corner_radius(theme::CONTROL_RADIUS)
          )
        })
        .inner;
      if open.clicked() {
        crate::plugins::request_open_main_ui(&plugin.id);
        #[cfg(test)]
        super::test_observer::record_plugin_action(&plugin.id, "open");
      }
      let settings = ui
        .add_enabled_ui(settings_enabled, |ui| {
          super::draw_settings_button(ui, settings_enabled, text)
        })
        .inner;
      if settings.clicked() {
        crate::plugins::request_open_config_ui(&plugin.id);
        #[cfg(test)]
        super::test_observer::record_plugin_action(&plugin.id, "settings");
      }
      #[cfg(test)]
      {
        if open_enabled {
          super::test_observer::record_plugin_control(&plugin.id, "open", open.rect);
        }
        if settings_enabled {
          super::test_observer::record_plugin_control(&plugin.id, "settings", settings.rect);
        }
      }
      open.on_disabled_hover_text("This plugin does not have an available main window.");
      settings
        .on_hover_text("Plugin settings")
        .on_disabled_hover_text("This plugin does not have available settings.");
      let active = plugin.state.is_loaded();
      let toggle = ui
        .add_enabled_ui(can_toggle, |ui| {
          super::draw_plugin_toggle(ui, active, can_toggle, &plugin.id)
        })
        .inner
        .on_disabled_hover_text(match plugin.state {
          PluginState::Failed => "This plugin failed to load.",
          PluginState::Incompatible => "This plugin is incompatible with this host.",
          PluginState::Quarantined => "This plugin is quarantined.",
          PluginState::RestartRequired => "Restart the host before changing this plugin.",
          PluginState::Loading => "This plugin is still loading.",
          _ => "This plugin cannot be changed in its current state."
        });
      if toggle.clicked() {
        if active {
          crate::plugins::request_disable(&plugin.id);
        } else if can_toggle {
          crate::plugins::request_enable(&plugin.id);
        }
      }
    }
  );
}
