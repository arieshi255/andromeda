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
  // The loader owns the precise safety/eligibility decision for re-enabling a
  // resident plugin. Do not infer it from the inventory's resident bit: an
  // unloaded plugin may still be blocked by dependency or lifecycle policy.
  let can_toggle =
    plugin.state.is_loaded() || (plugin.state == PluginState::Unloaded && crate::plugins::can_enable(&plugin.id));
  let text = theme::TEXT;
  let width = ui.available_width();
  let text_width = (width - 112.0).max(1.0);
  let name = ui
    .painter()
    .layout(display_name(plugin), theme::font(22.0, true), text, text_width);
  let description = ui.painter().layout(
    plugin.description.as_deref().unwrap_or(&plugin.id).into(),
    theme::font(15.0, false),
    theme::MUTED,
    text_width
  );
  let games = ui.painter().layout(
    plugin.game_support.clone(),
    theme::font(12.0, false),
    theme::BLUE,
    text_width
  );
  let metadata = plugin.version.as_ref().map(|version| {
    let mut text = format!(
      "v{version} · {}",
      plugin.repository_url.as_deref().unwrap_or("local plugin")
    );
    if let Some(next) = selected.filter(|next| next.version != *version) {
      text.push_str(&format!("\nNext start: v{} · restart required", next.version));
    }
    ui.painter()
      .layout(text, theme::font(11.0, false), theme::MUTED, text_width)
  });
  let metadata_height = metadata.as_ref().map_or(0.0, |text| text.size().y + 6.0);
  let height = 144.0_f32.max(
    14.0 + name.size().y + 4.0 + description.size().y + 8.0 + games.size().y + metadata_height + 12.0 + 32.0 + 12.0
  );
  let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
  ui.painter().rect_filled(rect, theme::PANEL_RADIUS, theme::CARD);
  ui.painter().rect_stroke(
    rect,
    theme::PANEL_RADIUS,
    Stroke::new(1.0, theme::BORDER),
    egui::StrokeKind::Inside
  );
  icon(
    ui,
    Rect::from_min_size(rect.min + Vec2::new(16.0, 16.0), Vec2::splat(64.0)),
    plugin
  );
  let text_pos = rect.min + Vec2::new(96.0, 14.0);
  let description_pos = text_pos + Vec2::new(0.0, name.size().y + 4.0);
  let games_pos = description_pos + Vec2::new(0.0, description.size().y + 8.0);
  ui.painter().galley(text_pos, name, text);
  ui.painter().galley(description_pos, description, theme::MUTED);
  let games_height = games.size().y;
  ui.painter().galley(games_pos, games, theme::BLUE);
  let version_y = games_pos.y + games_height + 4.0;
  if let Some(metadata) = metadata {
    ui.painter()
      .galley(egui::pos2(text_pos.x, version_y), metadata, theme::MUTED);
  }
  response.on_hover_ui(|ui| {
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
  let controls = Rect::from_min_size(
    egui::pos2(text_pos.x, rect.bottom() - 44.0),
    Vec2::new(text_width, 32.0)
  );
  ui.scope_builder(
    egui::UiBuilder::new()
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
      ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        let color = if failed || plugin.state == PluginState::RestartRequired {
          theme::WARNING
        } else if plugin.state.is_loaded() {
          theme::SUCCESS
        } else {
          theme::MUTED
        };
        ui.label(
          RichText::new(super::state_label(&plugin.state))
            .font(theme::font(12.0, false))
            .color(color)
        );
        let (dot, _) = ui.allocate_exact_size(Vec2::splat(6.0), Sense::hover());
        ui.painter().circle_filled(dot.center(), 3.0, color);
      });
    }
  );
  #[cfg(test)]
  {
    super::test_observer::record_plugin_card(rect);
    if failed {
      super::test_observer::record_warning_plugin(&plugin.id);
    }
  }
}
