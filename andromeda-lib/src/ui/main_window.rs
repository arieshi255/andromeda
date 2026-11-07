//! The host-owned Andromeda control window. Plugin drawing remains independent
//! of this window's visibility.

use egui::{Color32, Context, Frame, Rect, Stroke, Vec2};

use super::{control, repository_view, theme};

#[path = "plugin_card.rs"]
mod plugin_card;

#[path = "plugin_filter.rs"]
mod plugin_filter;

#[path = "navigation.rs"]
mod navigation;

#[path = "settings_view.rs"]
mod settings_view;

#[cfg(test)]
#[path = "repository_tests.rs"]
mod repository_tests;

pub(super) fn show_repositories(context: &Context) {
  settings_view::show_repositories(context);
}

#[cfg(test)]
pub(super) mod test_observer {
  use egui::Rect;
  use std::sync::{Mutex, OnceLock};

  #[derive(Clone, Debug, Default)]
  pub(super) struct FrameObservation {
    pub(super) window_rect: Option<Rect>,
    pub(super) tab_rects: [Option<Rect>; 3],
    pub(super) tab_ids: [Option<egui::Id>; 3],
    pub(super) workspace_rects: [Option<Rect>; 3],
    pub(super) section_rects: [Option<Rect>; 4],
    pub(super) settings_control_rects: Vec<Rect>,
    pub(super) settings_editing_enabled: Option<bool>,
    pub(super) settings_apply_enabled: Option<bool>,
    pub(super) settings_labels: Vec<String>,
    pub(super) settings_actions: Vec<String>,
    pub(super) visible_row_ids: Vec<String>,
    pub(super) empty_labels: Vec<String>,
    pub(super) plugin_controls: Vec<(String, String, Rect)>,
    pub(super) plugin_actions: Vec<(String, String)>,
    pub(super) warning_plugin_ids: Vec<String>,
    pub(super) plugin_card_rects: Vec<Rect>,
    pub(super) plugin_filters: Vec<(String, usize, egui::Id, Rect)>,
    pub(super) scroll_content_size: Option<egui::Vec2>,
    pub(super) scroll_inner_rect: Option<Rect>,
    pub(super) scroll_offset: Option<egui::Vec2>
  }

  static OBSERVATION: OnceLock<Mutex<FrameObservation>> = OnceLock::new();

  fn observation() -> &'static Mutex<FrameObservation> {
    OBSERVATION.get_or_init(|| Mutex::new(FrameObservation::default()))
  }

  pub(super) fn clear() {
    *observation().lock().unwrap() = FrameObservation::default();
  }

  pub(super) fn capture() -> FrameObservation {
    observation().lock().unwrap().clone()
  }

  pub(super) fn record_tab(index: usize, id: egui::Id, rect: Rect) {
    if let Ok(mut observation) = observation().lock() {
      observation.tab_rects[index] = Some(rect);
      observation.tab_ids[index] = Some(id);
    }
  }

  pub(super) fn record_workspace(index: usize, rect: Rect) {
    if let Ok(mut observation) = observation().lock() {
      observation.workspace_rects[index] = Some(rect);
    }
  }

  pub(super) fn record_section(index: usize, rect: Rect) {
    if let Ok(mut observation) = observation().lock() {
      observation.section_rects[index] = Some(rect);
    }
  }

  pub(super) fn record_settings_control(rect: Rect) {
    if let Ok(mut observation) = observation().lock() {
      observation.settings_control_rects.push(rect);
    }
  }

  pub(super) fn record_settings_editing_enabled(enabled: bool) {
    if let Ok(mut observation) = observation().lock() {
      observation.settings_editing_enabled = Some(enabled);
    }
  }

  pub(super) fn record_settings_apply_enabled(enabled: bool) {
    if let Ok(mut observation) = observation().lock() {
      observation.settings_apply_enabled = Some(enabled);
    }
  }

  pub(super) fn record_settings_label(label: &str) {
    if let Ok(mut observation) = observation().lock() {
      observation.settings_labels.push(label.to_string());
    }
  }

  pub(super) fn record_settings_action(action: &str) {
    if let Ok(mut observation) = observation().lock() {
      observation.settings_actions.push(action.to_string());
    }
  }

  pub(super) fn record_row(id: &str) {
    if let Ok(mut observation) = observation().lock() {
      observation.visible_row_ids.push(id.to_string());
    }
  }

  pub(super) fn record_empty_label(label: &str) {
    if let Ok(mut observation) = observation().lock() {
      observation.empty_labels.push(label.to_string());
    }
  }

  pub(super) fn record_plugin_control(id: &str, action: &str, rect: Rect) {
    if let Ok(mut observation) = observation().lock() {
      observation
        .plugin_controls
        .push((id.to_string(), action.to_string(), rect));
    }
  }

  pub(super) fn record_plugin_action(id: &str, action: &str) {
    if let Ok(mut observation) = observation().lock() {
      observation.plugin_actions.push((id.to_string(), action.to_string()));
    }
  }

  pub(super) fn record_warning_plugin(id: &str) {
    if let Ok(mut observation) = observation().lock() {
      observation.warning_plugin_ids.push(id.to_string());
    }
  }

  pub(super) fn record_plugin_card(rect: Rect) {
    if let Ok(mut observation) = observation().lock() {
      observation.plugin_card_rects.push(rect);
    }
  }

  pub(super) fn record_plugin_filter(label: &str, count: usize, id: egui::Id, rect: Rect) {
    if let Ok(mut observation) = observation().lock() {
      observation.plugin_filters.push((label.to_string(), count, id, rect));
    }
  }

  pub(super) fn record_window(rect: Rect) {
    if let Ok(mut observation) = observation().lock() {
      observation.window_rect = Some(rect);
    }
  }

  pub(super) fn record_scroll(content_size: egui::Vec2, inner_rect: Rect, offset: egui::Vec2) {
    if let Ok(mut observation) = observation().lock() {
      observation.scroll_content_size = Some(content_size);
      observation.scroll_inner_rect = Some(inner_rect);
      observation.scroll_offset = Some(offset);
    }
  }
}

pub(crate) fn draw(context: &Context) {
  if !control::main_window_visible() {
    return;
  }
  let plugins = crate::plugins::installed_plugins();
  draw_with_plugins(context, &plugins);
}

pub(super) fn open_workspace(context: &Context, workspace: usize) {
  context.data_mut(|data| data.insert_temp(egui::Id::new("andromeda.workspace"), workspace.min(2)));
  control::show_main_window();
}

fn draw_with_plugins(context: &Context, plugins: &[crate::plugins::PluginView]) {
  let snapshot = crate::settings::snapshot();
  draw_with_plugins_and_settings(context, plugins, &snapshot, crate::settings::apply);
}

fn draw_with_plugins_and_settings(
  context: &Context,
  plugins: &[crate::plugins::PluginView],
  snapshot: &crate::settings::SettingsSnapshot,
  apply: fn(crate::settings::SettingsDraft) -> Result<(), String>
) {
  draw_with_snapshots(
    context,
    plugins,
    snapshot,
    apply,
    &crate::snapshot(),
    repository_view::production_actions(),
    crate::plugins::discovery_error().as_deref()
  );
}

fn draw_with_snapshots(
  context: &Context,
  plugins: &[crate::plugins::PluginView],
  snapshot: &crate::settings::SettingsSnapshot,
  apply: fn(crate::settings::SettingsDraft) -> Result<(), String>,
  repositories: &crate::RepositorySnapshot,
  actions: repository_view::Actions,
  discovery_error: Option<&str>
) {
  // New installs are on disk but absent from the process's startup inventory.
  // Present them explicitly as pending, without pretending a DLL was loaded.
  let pending = pending_installations(plugins, repositories);
  let combined;
  let plugins = if pending.is_empty() {
    plugins
  } else {
    combined = plugins.iter().cloned().chain(pending).collect::<Vec<_>>();
    &combined
  };
  let mut open = true;
  let original_style = context.style();
  let mut host_style = (*original_style).clone();
  theme::apply(&mut host_style);
  let window_frame = Frame::window(&host_style)
    .fill(theme::TITLE_BAR)
    .stroke(Stroke::new(1.0, theme::BORDER))
    .corner_radius(theme::WINDOW_RADIUS);
  // Restore the shared theme after this window so its resize-decoration
  // overrides do not leak into plugin windows.
  context.set_style(host_style.clone());
  // egui paints resize feedback using the window area's style, not its
  // content UI's visuals. Suppress only that decoration, keeping hit testing.
  context.style_mut(|style| {
    style.visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    style.visuals.widgets.active.bg_stroke = Stroke::NONE;
    // style.visuals.resize_corner_size = 0.0;
  });
  let window_response = egui::Window::new("Andromeda")
    .collapsible(false)
    .open(&mut open)
    .resizable(true)
    // A fixed first presentation gives the host a predictable footprint. Once
    // shown, egui owns the user's size; content changes never resize it.
    .default_size([960.0, 610.0])
    .min_size([580.0, 360.0])
    .frame(window_frame)
    .show(context, |ui| {
      // egui uses the window fill for its native title bar. Cover the body,
      // including its padding, so the title bar keeps its own elevated surface.
      let body_rect = ui.max_rect() + window_frame.inner_margin;
      let mut painter = ui.painter().clone();
      painter.set_clip_rect(body_rect);
      painter.rect_filled(
        body_rect,
        egui::CornerRadius {
          nw: 0,
          ne: 0,
          sw: theme::WINDOW_RADIUS - 1,
          se: theme::WINDOW_RADIUS - 1
        },
        theme::BACKGROUND
      );
      // Controls retain their regular interaction outlines; the override above
      // belongs to the outer window only.
      ui.set_style(host_style.clone());
      Frame::new()
        .inner_margin(egui::Margin {
          left: 16,
          right: 16,
          top: 14,
          bottom: 20
        })
        .show(ui, |ui| {
          let workspace_id = egui::Id::new("andromeda.workspace");
          let mut workspace = ui.ctx().data(|data| data.get_temp::<usize>(workspace_id).unwrap_or(0));
          navigation::draw(ui, plugins, &mut workspace);
          ui.ctx().data_mut(|data| data.insert_temp(workspace_id, workspace));
          let body_size = ui.available_size();
          ui.painter().rect_filled(
            Rect::from_min_size(ui.cursor().min, body_size),
            theme::PANEL_RADIUS,
            theme::PANEL
          );
          Frame::new()
            .inner_margin(egui::Margin {
              left: 12,
              right: 12,
              top: 12,
              bottom: 12
            })
            .show(ui, |ui| {
              ui.set_min_size(ui.available_size());
              if workspace < 2 {
                if let Some(error) = discovery_error {
                  ui.add(egui::Label::new(egui::RichText::new(error).color(theme::ERROR)).wrap());
                }
                draw_plugins(ui, plugins, workspace == 0, repositories, actions);
              } else {
                settings_view::draw(ui, snapshot, apply, repositories, actions);
              }
            });
        });
    });
  context.set_style(original_style);
  #[cfg(test)]
  if let Some(window_response) = window_response.as_ref() {
    test_observer::record_window(window_response.response.rect);
  }
  if let Some(window_response) = window_response.as_ref() {
    super::input::record_interactive_rect(window_response.response.rect);
  }
  if !open {
    control::hide_main_window();
  }
}

fn pending_installations(
  plugins: &[crate::plugins::PluginView],
  repositories: &crate::RepositorySnapshot
) -> Vec<crate::plugins::PluginView> {
  repositories
    .selections
    .iter()
    .filter(|selection| !plugins.iter().any(|plugin| plugin.id == selection.id))
    .map(|selection| {
      let metadata = repositories.catalog.iter().find(|release| {
        release.id == selection.id &&
          release.version == selection.version &&
          release.repository_url == selection.repository_url
      });
      crate::plugins::PluginView {
        id: selection.id.clone(),
        version: Some(selection.version.clone()),
        repository_url: Some(selection.repository_url.clone()),
        name: metadata
          .and_then(|release| release.name.clone())
          .unwrap_or_else(|| selection.id.clone()),
        description: metadata.and_then(|release| release.description.clone()),
        logo: None,
        game_support: metadata
          .map(|release| release.game_support.clone())
          .unwrap_or_else(|| "Game support unknown".into()),
        // The repository snapshot has no per-ID activation result. Keep this
        // conservative: selection on disk is not evidence of staging, failure,
        // or a required restart for this particular plugin.
        state: crate::plugins::PluginState::Unloaded,
        detail: Some("Installed on disk; runtime inventory has not reported this plugin yet.".into()),
        resident: false,
        has_main_ui: false,
        has_config_ui: false
      }
    })
    .collect()
}

fn draw_plugins(
  ui: &mut egui::Ui,
  plugins: &[crate::plugins::PluginView],
  installed: bool,
  repositories: &crate::RepositorySnapshot,
  actions: repository_view::Actions
) {
  repository_view::status(ui, repositories);
  if !installed {
    repository_view::catalog(ui, repositories, actions);
    return;
  }
  let (filter, search) = plugin_filter::draw(ui, plugins, repositories);
  let query = search.trim().to_lowercase();
  let rows = plugins
    .iter()
    .filter(|plugin| {
      filter.matches(plugin, repositories) &&
        (query.is_empty() ||
          [
            &plugin.id,
            &plugin.name,
            plugin.description.as_deref().unwrap_or(""),
            &plugin.game_support
          ]
          .iter()
          .any(|value| value.to_lowercase().contains(&query)))
    })
    .collect::<Vec<_>>();
  let output = egui::ScrollArea::vertical()
    .id_salt(("andromeda.plugin-list", filter))
    .auto_shrink([false, false])
    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
    .show(ui, |ui| {
      if rows.is_empty() {
        let empty_filter = !plugins.iter().any(|plugin| filter.matches(plugin, repositories));
        let all_clear = filter == plugin_filter::Filter::Attention && empty_filter;
        let label = if all_clear {
          "All clear"
        } else if plugins.is_empty() {
          "No installed plugins found."
        } else if empty_filter {
          filter.empty_label()
        } else {
          "No plugins match your search."
        };
        ui.add_space(24.0);
        ui.vertical_centered(|ui| {
          ui.label(
            egui::RichText::new(label)
              .font(theme::font(18.0, true))
              .color(if all_clear { theme::SUCCESS } else { theme::TEXT })
          );
          ui.label(
            egui::RichText::new(if all_clear {
              "No plugin errors, pending updates, or required restarts."
            } else if plugins.is_empty() {
              "Add plugin manifests and DLLs to your plugin directory, then restart."
            } else if empty_filter {
              "Choose another status tab to see your other plugins."
            } else {
              "Try another name or game, or clear the search."
            })
            .color(theme::MUTED)
          );
        });
        #[cfg(test)]
        test_observer::record_empty_label(label);
      } else {
        for plugin in rows {
          #[cfg(test)]
          test_observer::record_row(&plugin.id);
          let selected = repositories
            .selections
            .iter()
            .find(|selection| selection.id == plugin.id);
          ui.push_id(&plugin.id, |ui| plugin_card::draw(ui, plugin, selected));
          ui.add_space(8.0);
        }
      }
    });
  #[cfg(test)]
  test_observer::record_scroll(output.content_size, output.inner_rect, output.state.offset);
}

/// Draw the runtime enable/disable toggle as a purple pill.
fn draw_plugin_toggle(ui: &mut egui::Ui, active: bool, available: bool, plugin_id: &str) -> egui::Response {
  let (rect, response) = ui.allocate_exact_size(Vec2::new(62.0, 32.0), egui::Sense::click());
  response.widget_info(|| {
    egui::WidgetInfo::selected(
      egui::WidgetType::Checkbox,
      ui.is_enabled(),
      active,
      if active {
        format!("Disable {plugin_id}")
      } else {
        format!("Enable {plugin_id}")
      }
    )
  });
  let fill = if active { theme::ACCENT_FILL } else { theme::BUTTON };
  ui.painter().rect_filled(rect, 16.0, fill);
  if response.has_focus() {
    ui.painter().rect_stroke(
      rect.expand(2.0),
      18.0,
      Stroke::new(1.0, theme::ACCENT),
      egui::StrokeKind::Inside
    );
  }
  let knob = if active { rect.right() - 16.0 } else { rect.left() + 16.0 };
  ui.painter().circle_filled(
    egui::pos2(knob, rect.center().y),
    14.0,
    if active { theme::TEXT } else { theme::MUTED }
  );
  if active {
    response.on_hover_text(format!("Disable {plugin_id}"))
  } else if available {
    response.on_hover_text(format!("Enable {plugin_id}"))
  } else {
    response.on_hover_text("Enable is unavailable in this plugin state")
  }
}

fn draw_settings_button(ui: &mut egui::Ui, enabled: bool, text: Color32) -> egui::Response {
  let (rect, response) = ui.allocate_exact_size(Vec2::splat(32.0), egui::Sense::click());
  response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, "Plugin settings"));
  ui.painter().rect_filled(
    rect,
    theme::CONTROL_RADIUS,
    if response.hovered() && enabled {
      theme::HOVER
    } else {
      theme::BUTTON
    }
  );
  if response.has_focus() {
    ui.painter().rect_stroke(
      rect,
      theme::CONTROL_RADIUS,
      Stroke::new(1.0, theme::ACCENT),
      egui::StrokeKind::Inside
    );
  }
  let color = if enabled { text } else { theme::DISABLED };
  let scale = 1.1;
  let point = |x: f32, y: f32| rect.center() + Vec2::new((x - 12.0) * scale, (y - 12.0) * scale);
  let outer = [
    (19.6224, 10.3954),
    (18.5247, 7.7448),
    (20.0, 6.0),
    (18.0, 4.0),
    (16.2647, 5.48295),
    (13.5578, 4.36974),
    (12.9353, 2.0),
    (10.981, 2.0),
    (10.3491, 4.40113),
    (7.70441, 5.51596),
    (6.0, 4.0),
    (4.0, 6.0),
    (5.45337, 7.78885),
    (4.3725, 10.4463),
    (2.0, 11.0),
    (2.0, 13.0),
    (4.40111, 13.6555),
    (5.51575, 16.2997),
    (4.0, 18.0),
    (6.0, 20.0),
    (7.79116, 18.5403),
    (10.397, 19.6123),
    (11.0, 22.0),
    (13.0, 22.0),
    (13.6045, 19.6132),
    (16.2551, 18.5155)
  ];
  let after_curve = [
    (18.0, 20.0),
    (20.0, 18.0),
    (18.5159, 16.2494),
    (19.6139, 13.598),
    (21.9999, 12.9772),
    (22.0, 11.0),
    (19.6224, 10.3954)
  ];
  let points = outer.iter().map(|&(x, y)| point(x, y)).collect::<Vec<_>>();
  ui.painter()
    .add(egui::Shape::line(points, egui::Stroke::new(1.5, color)));
  ui.painter().add(egui::Shape::CubicBezier(
    egui::epaint::CubicBezierShape::from_points_stroke(
      [
        point(16.2551, 18.5155),
        point(16.6969, 18.8313),
        point(18.0, 20.0),
        point(18.0, 20.0)
      ],
      false,
      Color32::TRANSPARENT,
      egui::epaint::PathStroke::new(1.5, color)
    )
  ));
  let after_points = after_curve.iter().map(|&(x, y)| point(x, y)).collect::<Vec<_>>();
  ui.painter()
    .add(egui::Shape::line(after_points, egui::Stroke::new(1.5, color)));
  ui.painter()
    .circle_stroke(point(12.0, 12.0), 3.0 * scale, egui::Stroke::new(1.5, color));
  response
}

fn state_label(state: &crate::plugins::PluginState) -> &'static str {
  match state {
    crate::plugins::PluginState::Discovered => "Discovered",
    crate::plugins::PluginState::Loading => "Loading",
    crate::plugins::PluginState::Loaded => "Loaded",
    crate::plugins::PluginState::Unloaded => "Unloaded",
    crate::plugins::PluginState::Failed => "Failed",
    crate::plugins::PluginState::Incompatible => "Incompatible",
    crate::plugins::PluginState::Quarantined => "Quarantined",
    crate::plugins::PluginState::RestartRequired => "Restart required"
  }
}

#[cfg(test)]
mod tests {
  use super::test_observer;
  use super::*;
  use egui::{Event, FullOutput, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};

  fn fixture() -> Vec<crate::plugins::PluginView> {
    vec![
      crate::plugins::PluginView {
        id: "loaded.plugin".into(),
        version: None,
        repository_url: None,
        name: "Loaded plugin".into(),
        description: Some("A loaded plugin with a main window and settings.".into()),
        logo: None,
        game_support: "Game independent".into(),
        state: crate::plugins::PluginState::Loaded,
        detail: None,
        resident: true,
        has_main_ui: false,
        has_config_ui: false
      },
      crate::plugins::PluginView {
        id: "resident.inactive".into(),
        version: None,
        repository_url: None,
        name: "Resident inactive".into(),
        description: Some("An inactive plugin.".into()),
        logo: None,
        game_support: "Example game".into(),
        state: crate::plugins::PluginState::Unloaded,
        detail: None,
        resident: true,
        has_main_ui: false,
        has_config_ui: false
      },
      crate::plugins::PluginView {
        id: "failed.plugin".into(),
        version: None,
        repository_url: None,
        name: "Failed plugin".into(),
        description: Some("A plugin that could not be loaded.".into()),
        logo: None,
        game_support: "Game support unknown".into(),
        state: crate::plugins::PluginState::Failed,
        detail: Some("bad DLL".into()),
        resident: false,
        has_main_ui: false,
        has_config_ui: false
      },
    ]
  }

  fn raw_input(events: Vec<Event>) -> RawInput {
    RawInput {
      screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1800.0, 1200.0))),
      events,
      ..Default::default()
    }
  }

  fn settings_fixture() -> crate::settings::SettingsSnapshot {
    crate::settings::SettingsSnapshot {
      applied: crate::settings::SettingsDraft {
        ui_shortcut: "F12".into(),
        override_host_cursor: true
      },
      save_state: crate::settings::SaveState::Ready,
      config_path: Some("test/config.json".into()),
      build_info: "test build".into(),
      cursor_status: "available".into()
    }
  }

  fn test_apply(_: crate::settings::SettingsDraft) -> Result<(), String> {
    Ok(())
  }

  fn frame(context: &Context, plugins: &[crate::plugins::PluginView], events: Vec<Event>) -> FullOutput {
    let snapshot = settings_fixture();
    frame_with_snapshot(context, plugins, events, &snapshot)
  }

  fn frame_with_snapshot(
    context: &Context,
    plugins: &[crate::plugins::PluginView],
    events: Vec<Event>,
    snapshot: &crate::settings::SettingsSnapshot
  ) -> FullOutput {
    let initialized = egui::Id::new("andromeda.test.fonts");
    if !context.data(|data| data.get_temp::<bool>(initialized).unwrap_or(false)) {
      theme::install_fonts(context);
      context.options_mut(|options| options.max_passes = std::num::NonZeroUsize::new(1).unwrap());
      context.data_mut(|data| data.insert_temp(initialized, true));
    }
    context.run(raw_input(events), |context| {
      draw_with_plugins_and_settings(context, plugins, snapshot, test_apply)
    })
  }

  fn settle(context: &Context, plugins: &[crate::plugins::PluginView]) -> test_observer::FrameObservation {
    frame(context, plugins, Vec::new());
    test_observer::clear();
    frame(context, plugins, Vec::new());
    test_observer::capture()
  }

  fn click(context: &Context, plugins: &[crate::plugins::PluginView], position: Pos2) {
    // Resolve hover at the destination before pressing; moving and pressing in
    // one input frame can drag the window using the previous frame's hit test.
    frame(context, plugins, vec![Event::PointerMoved(position)]);
    frame(
      context,
      plugins,
      vec![
        Event::PointerMoved(position),
        Event::PointerButton {
          pos: position,
          button: PointerButton::Primary,
          pressed: true,
          modifiers: Modifiers::default()
        },
      ]
    );
    frame(
      context,
      plugins,
      vec![
        Event::PointerMoved(position),
        Event::PointerButton {
          pos: position,
          button: PointerButton::Primary,
          pressed: false,
          modifiers: Modifiers::default()
        },
      ]
    );
  }

  fn click_snapshot(
    context: &Context,
    plugins: &[crate::plugins::PluginView],
    position: Pos2,
    snapshot: &crate::settings::SettingsSnapshot
  ) {
    for pressed in [true, false] {
      frame_with_snapshot(
        context,
        plugins,
        vec![
          Event::PointerMoved(position),
          Event::PointerButton {
            pos: position,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::default()
          },
        ],
        snapshot
      );
    }
  }

  fn resize_drag(context: &Context, plugins: &[crate::plugins::PluginView], from: Pos2, to: Pos2) {
    frame(
      context,
      plugins,
      vec![
        Event::PointerMoved(from),
        Event::PointerButton {
          pos: from,
          button: PointerButton::Primary,
          pressed: true,
          modifiers: Modifiers::default()
        },
      ]
    );
    frame(context, plugins, vec![Event::PointerMoved(to)]);
    frame(
      context,
      plugins,
      vec![
        Event::PointerMoved(to),
        Event::PointerButton {
          pos: to,
          button: PointerButton::Primary,
          pressed: false,
          modifiers: Modifiers::default()
        },
      ]
    );
  }

  #[test]
  fn hidden_window_paints_nothing_and_visible_window_paints_host_ui() {
    let _guard = control::test_lock();
    let context = Context::default();
    theme::install_fonts(&context);
    control::hide_main_window();
    let hidden = context.run(egui::RawInput::default(), draw);
    assert!(hidden.shapes.is_empty());
    control::show_main_window();
    let visible = context.run(egui::RawInput::default(), draw);
    assert!(!visible.shapes.is_empty());
    control::hide_main_window();
  }

  #[test]
  fn navigation_has_three_destinations_and_plugins_shows_the_inventory() {
    let _guard = control::test_lock();
    let context = Context::default();
    let plugins = fixture();
    control::show_main_window();
    let installed = settle(&context, &plugins);
    assert_eq!(
      installed.visible_row_ids,
      ["loaded.plugin", "resident.inactive", "failed.plugin"]
    );
    assert!(installed.tab_rects.iter().all(Option::is_some));

    assert!(installed.workspace_rects.iter().all(Option::is_some));

    control::hide_main_window();
  }

  #[test]
  fn attention_tab_filters_problems_and_keyboard_navigation_keeps_tab_geometry_stable() {
    let _guard = control::test_lock();
    let context = Context::default();
    use crate::plugins::PluginState::*;
    let template = fixture().remove(0);
    let plugins = [
      Discovered,
      Loading,
      Loaded,
      Unloaded,
      Failed,
      Incompatible,
      Quarantined,
      RestartRequired
    ]
    .into_iter()
    .enumerate()
    .map(|(index, state)| {
      let mut plugin = template.clone();
      plugin.id = format!("state.{index}");
      plugin.state = state;
      plugin
    })
    .collect::<Vec<_>>();
    let initial = settle(&context, &plugins);
    for (label, expected) in [
      ("Enabled", vec!["state.2"]),
      ("Disabled", vec!["state.3"]),
      ("Failed", vec!["state.4", "state.6"]),
      ("Incompatible", vec!["state.5"]),
      ("Needs attention", vec!["state.4", "state.5", "state.6", "state.7"]),
      (
        "All",
        vec![
          "state.0", "state.1", "state.2", "state.3", "state.4", "state.5", "state.6", "state.7",
        ]
      )
    ] {
      let tab = initial
        .plugin_filters
        .iter()
        .find(|(name, _, _, _)| name == label)
        .unwrap();
      assert_eq!(tab.1, expected.len(), "count for {label}");
      click(&context, &plugins, tab.3.center());
      let filtered = settle(&context, &plugins);
      assert_eq!(filtered.visible_row_ids, expected, "filter {label}");
      assert_eq!(
        filtered.plugin_filters, initial.plugin_filters,
        "selection must not shift sub-tabs"
      );
      assert_eq!(filtered.window_rect, initial.window_rect);
    }
    let incompatible = initial
      .plugin_filters
      .iter()
      .find(|(name, _, _, _)| name == "Incompatible")
      .unwrap();
    context.memory_mut(|memory| memory.request_focus(incompatible.2));
    for pressed in [true, false] {
      frame(
        &context,
        &plugins,
        vec![Event::Key {
          key: egui::Key::Enter,
          physical_key: None,
          pressed,
          repeat: false,
          modifiers: Modifiers::default()
        }]
      );
    }
    assert_eq!(settle(&context, &plugins).visible_row_ids, ["state.5"]);
    click(&context, &plugins, initial.tab_rects[1].unwrap().center());
    let attention = settle(&context, &plugins);
    assert!(
      attention.visible_row_ids.is_empty(),
      "All Plugins uses the remote catalog, not inventory rows"
    );
    assert_eq!(
      attention.tab_rects, initial.tab_rects,
      "selection must not shift tab widths"
    );
    assert_eq!(attention.window_rect, initial.window_rect);

    // A custom-painted tab must still activate through keyboard focus.
    context.memory_mut(|memory| memory.request_focus(attention.tab_ids[2].unwrap()));
    for pressed in [true, false] {
      frame(
        &context,
        &plugins,
        vec![Event::Key {
          key: egui::Key::Enter,
          physical_key: None,
          pressed,
          repeat: false,
          modifiers: Modifiers::default()
        }]
      );
    }
    let settings = settle(&context, &plugins);
    assert!(settings.settings_labels.contains(&"General".to_string()));
    assert_eq!(settings.tab_rects, initial.tab_rects);
    click(&context, &plugins, settings.tab_rects[0].unwrap().center());
    assert_eq!(
      settle(&context, &plugins).visible_row_ids,
      ["state.5"],
      "status survives workspace navigation"
    );
    click(&context, &plugins, initial.plugin_filters[0].3.center());
    assert_eq!(settle(&context, &plugins).visible_row_ids.len(), 8);
  }

  #[test]
  fn status_tabs_wrap_at_minimum_width_and_counts_ignore_search() {
    let _guard = control::test_lock();
    let context = Context::default();
    theme::install_fonts(&context);
    let mut plugins = fixture();
    let render = |plugins: &[crate::plugins::PluginView]| {
      test_observer::clear();
      context.run(
        RawInput {
          screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(600.0, 700.0))),
          ..Default::default()
        },
        |context| draw_with_plugins_and_settings(context, plugins, &settings_fixture(), test_apply)
      )
    };
    for _ in 0..4 {
      render(&plugins);
    }
    let initial = test_observer::capture();
    let window = initial.window_rect.unwrap();
    assert_eq!(initial.plugin_filters.len(), 6);
    for (index, (_, _, _, rect)) in initial.plugin_filters.iter().enumerate() {
      assert!(window.contains_rect(*rect));
      assert!(rect.bottom() < initial.plugin_card_rects[0].top());
      for (_, _, _, other) in initial.plugin_filters.iter().skip(index + 1) {
        assert!(!rect.intersects(*other));
      }
    }
    context.data_mut(|data| {
      data.insert_temp(egui::Id::new("andromeda.plugin-filter"), plugin_filter::Filter::Enabled);
      data.insert_temp(egui::Id::new("andromeda.plugin-search"), "not-found".to_string());
    });
    render(&plugins);
    let searched = test_observer::capture();
    assert!(searched.visible_row_ids.is_empty());
    assert_eq!(searched.empty_labels, ["No plugins match your search."]);
    assert_eq!(searched.plugin_filters, initial.plugin_filters);
    context.data_mut(|data| data.insert_temp(egui::Id::new("andromeda.plugin-search"), String::new()));
    plugins[0].state = crate::plugins::PluginState::Unloaded;
    render(&plugins);
    let disabled = test_observer::capture();
    assert_eq!(disabled.empty_labels, ["No enabled plugins."]);
    assert!(
      disabled
        .plugin_filters
        .iter()
        .any(|(label, count, _, _)| label == "Disabled" && *count == 2)
    );
    assert_eq!(disabled.window_rect, Some(window));
  }

  #[test]
  fn attention_tab_reports_all_clear_and_combines_with_search() {
    let _guard = control::test_lock();
    let context = Context::default();
    let plugins = fixture();
    context.data_mut(|data| {
      data.insert_temp(egui::Id::new("andromeda.workspace"), 0usize);
      data.insert_temp(
        egui::Id::new("andromeda.plugin-filter"),
        plugin_filter::Filter::Attention
      );
    });
    let healthy = settle(&context, &plugins[..2]);
    assert_eq!(healthy.empty_labels, ["All clear"]);
    assert!(healthy.visible_row_ids.is_empty());
    context.data_mut(|data| data.insert_temp(egui::Id::new("andromeda.plugin-search"), "loaded plugin".to_string()));
    let filtered = settle(&context, &plugins);
    assert!(filtered.visible_row_ids.is_empty());
    assert_eq!(filtered.empty_labels, ["No plugins match your search."]);
    context.data_mut(|data| data.insert_temp(egui::Id::new("andromeda.plugin-search"), "failed".to_string()));
    assert_eq!(settle(&context, &plugins).visible_row_ids, ["failed.plugin"]);
  }

  #[test]
  fn cards_expand_descriptions_and_bottom_aligned_actions_on_header_click() {
    let _guard = control::test_lock();
    let context = Context::default();
    let mut plugins = fixture();
    plugins.truncate(1);
    plugins[0].id = "andromeda.example.overlay-clock".into();
    plugins[0].name = plugins[0].id.clone();
    plugins[0].description = Some("Shows the current time in an overlay.".into());
    plugins[0].has_main_ui = true;
    plugins[0].has_config_ui = true;
    let collapsed = settle(&context, &plugins);
    assert_eq!(collapsed.plugin_card_rects[0].height(), 80.0);
    assert!(collapsed.plugin_controls.is_empty());
    let output = frame(&context, &plugins, Vec::new());
    assert!(!output.shapes.iter().any(|shape| {
      matches!(&shape.shape, egui::Shape::Text(text) if text.galley.text() == plugins[0].description.as_deref().unwrap() || text.galley.text() == "Open")
    }));
    click(&context, &plugins, collapsed.plugin_card_rects[0].center());
    let observation = settle(&context, &plugins);
    let card = observation.plugin_card_rects[0];
    assert!(card.height() > collapsed.plugin_card_rects[0].height());
    for (_, _, rect) in &observation.plugin_controls {
      assert!((card.bottom() - rect.bottom() - 12.0).abs() < 1.0);
    }
    let output = frame(&context, &plugins, Vec::new());
    let text = output
      .shapes
      .iter()
      .filter_map(|shape| match &shape.shape {
        egui::Shape::Text(text) => Some(text),
        _ => None
      })
      .collect::<Vec<_>>();
    let title = text
      .iter()
      .find(|text| text.galley.text() == "Overlay Clock")
      .expect("readable display name");
    let description = text
      .iter()
      .find(|text| text.galley.text() == plugins[0].description.as_deref().unwrap())
      .expect("real description");
    assert_eq!(title.galley.job.sections[0].format.font_id, theme::font(20.0, true));
    assert_eq!(title.pos.x, description.pos.x);
    assert!(description.pos.y > title.pos.y);
    let games = text
      .iter()
      .find(|text| text.galley.text() == plugins[0].game_support)
      .expect("game support remains in the header");
    let games_rect = games.galley.rect.translate(games.pos.to_vec2());
    let description_rect = description.galley.rect.translate(description.pos.to_vec2());
    assert_eq!(games_rect.left(), title.pos.x);
    assert!(games_rect.bottom() < description_rect.top());
    assert!(observation.plugin_controls[0].2.top() >= description_rect.bottom() + 7.0);

    // Unsupported actions remain visible in the layout, but cannot dispatch.
    plugins[0].has_main_ui = false;
    plugins[0].has_config_ui = false;
    let unavailable = settle(&context, &plugins);
    assert!(unavailable.plugin_controls.is_empty());
    let output = frame(&context, &plugins, Vec::new());
    assert!(
      output
        .shapes
        .iter()
        .any(|shape| matches!(&shape.shape, egui::Shape::Text(text) if text.galley.text() == "Open"))
    );
    test_observer::clear();
    click(&context, &plugins, observation.plugin_controls[0].2.center());
    assert!(test_observer::capture().plugin_actions.is_empty());
    assert_eq!(settle(&context, &plugins).plugin_card_rects[0].height(), card.height());
    click(&context, &plugins, collapsed.plugin_card_rects[0].center());
    let closed = settle(&context, &plugins);
    assert_eq!(closed.plugin_card_rects[0].height(), 80.0);
    assert!(closed.plugin_controls.is_empty());
  }

  #[test]
  fn collapsed_rows_are_uniform_and_expansion_follows_plugin_identity() {
    let _guard = control::test_lock();
    let context = Context::default();
    let mut plugins = fixture();
    plugins[1].name = "A very long plugin name 世界 ".repeat(10);
    plugins[1].description = Some("A long description that wraps inside the expanded body. ".repeat(10));
    plugins[1].game_support = "Many supported games · ".repeat(20);
    plugins[1].version = Some("1.0.0".into());
    plugins[1].repository_url = Some(format!("https://example.org/{}", "long-path/".repeat(20)));
    let collapsed = settle(&context, &plugins);
    assert!(collapsed.plugin_card_rects.iter().all(|rect| rect.height() == 80.0));
    click(&context, &plugins, collapsed.plugin_card_rects[1].center());
    let expanded = settle(&context, &plugins);
    assert!(expanded.plugin_card_rects[1].height() > 80.0);
    assert_eq!(expanded.plugin_card_rects[0].height(), 80.0);
    assert_eq!(expanded.plugin_card_rects[2].height(), 80.0);
    plugins.swap(0, 1);
    let reordered = settle(&context, &plugins);
    assert_eq!(
      reordered.plugin_card_rects[0].height(),
      expanded.plugin_card_rects[1].height()
    );
    assert_eq!(reordered.plugin_card_rects[1].height(), 80.0);
    context.data_mut(|data| data.insert_temp(egui::Id::new("andromeda.plugin-search"), "loaded.plugin".to_string()));
    assert_eq!(settle(&context, &plugins).visible_row_ids, ["loaded.plugin"]);
    context.data_mut(|data| data.insert_temp(egui::Id::new("andromeda.plugin-search"), String::new()));
    assert_eq!(
      settle(&context, &plugins).plugin_card_rects[0].height(),
      reordered.plugin_card_rects[0].height()
    );
    click(&context, &plugins, collapsed.plugin_card_rects[0].center());
    assert!(
      settle(&context, &plugins)
        .plugin_card_rects
        .iter()
        .all(|rect| rect.height() == 80.0)
    );
    context.memory_mut(|memory| memory.request_focus(egui::Id::new(("andromeda.plugin-expanded", &plugins[0].id))));
    for pressed in [true, false] {
      frame(
        &context,
        &plugins,
        vec![Event::Key {
          key: egui::Key::Enter,
          physical_key: None,
          pressed,
          repeat: false,
          modifiers: Modifiers::default()
        }]
      );
    }
    assert!(settle(&context, &plugins).plugin_card_rects[0].height() > 80.0);
  }

  #[test]
  fn tabs_have_space_below_the_title_bar() {
    let _guard = control::test_lock();
    let context = Context::default();
    control::show_main_window();
    settle(&context, &[]);
    let output = frame(&context, &[], Vec::new());
    let title_bottom = output
      .shapes
      .iter()
      .find_map(|shape| match &shape.shape {
        egui::Shape::Text(text) if text.galley.text() == "Andromeda" => Some(text.pos.y + text.galley.rect.bottom()),
        _ => None
      })
      .expect("painted window title");
    for tab in test_observer::capture().tab_rects {
      let gap = tab.unwrap().top() - title_bottom;
      assert!(gap >= 12.0, "tabs must clear the title bar: gap {gap}");
    }
    control::hide_main_window();
  }

  #[test]
  fn cards_show_initials_game_support_and_state_and_cache_real_logos() {
    let _guard = control::test_lock();
    let context = Context::default();
    let mut plugins = fixture();
    plugins.truncate(1);
    plugins[0].name = " Étoile".into();
    plugins[0].game_support = "Alpha · Beta".into();
    settle(&context, &plugins);
    let output = frame(&context, &plugins, Vec::new());
    let texts = output
      .shapes
      .iter()
      .filter_map(|shape| match &shape.shape {
        egui::Shape::Text(text) => Some(text.galley.text()),
        _ => None
      })
      .collect::<Vec<_>>();
    for label in ["É", "Alpha · Beta", "Loaded"] {
      assert!(texts.contains(&label), "missing visible label: {label}");
    }
    plugins[0].logo = Some(std::sync::Arc::new(crate::plugins::PluginLogo {
      size: [2, 1],
      rgba: vec![220, 80, 30, 128, 220, 80, 30, 128]
    }));
    let with_logo = frame(&context, &plugins, Vec::new());
    let (id, _) = with_logo
      .textures_delta
      .set
      .iter()
      .find(|(_, delta)| delta.image.size() == [2, 1])
      .expect("logo texture upload");
    assert!(
      with_logo
        .shapes
        .iter()
        .any(|shape| matches!(&shape.shape, egui::Shape::Mesh(mesh) if mesh.texture_id == *id))
    );
    assert!(
      !with_logo
        .shapes
        .iter()
        .any(|shape| matches!(&shape.shape, egui::Shape::Text(text) if text.galley.text() == "É"))
    );
    let cached = frame(&context, &plugins, Vec::new());
    assert!(
      !cached.textures_delta.set.iter().any(|(texture, _)| texture == id),
      "logo must not upload every frame"
    );
  }

  #[test]
  fn search_filters_by_game_and_reports_no_matches_without_resizing() {
    let _guard = control::test_lock();
    let context = Context::default();
    let plugins = fixture();
    let initial = settle(&context, &plugins).window_rect;
    let id = egui::Id::new("andromeda.plugin-search");
    context.memory_mut(|memory| memory.request_focus(id));
    frame(&context, &plugins, vec![Event::Text("EXAMPLE".into())]);
    frame(&context, &plugins, vec![Event::Text(" GAME".into())]);
    assert_eq!(
      context.data(|data| data.get_temp::<String>(id)).as_deref(),
      Some("EXAMPLE GAME")
    );
    assert!(
      context.memory(|memory| memory.has_focus(id)),
      "showing Clear must preserve search focus"
    );
    let filtered = settle(&context, &plugins);
    assert_eq!(filtered.visible_row_ids, ["resident.inactive"]);
    assert_eq!(filtered.window_rect, initial);
    context.data_mut(|data| data.insert_temp(id, "unmatched".to_string()));
    let empty = settle(&context, &plugins);
    assert!(empty.visible_row_ids.is_empty());
    assert_eq!(empty.empty_labels, ["No plugins match your search."]);
    assert_eq!(empty.window_rect, initial);
    context.data_mut(|data| data.insert_temp(id, String::new()));
    assert_eq!(settle(&context, &plugins).visible_row_ids.len(), 3);
  }

  fn has_resize_highlight(shape: &egui::Shape, window: Rect) -> bool {
    match shape {
      egui::Shape::Vec(shapes) => shapes.iter().any(|shape| has_resize_highlight(shape, window)),
      egui::Shape::Path(path) if !path.stroke.is_empty() => {
        let bounds = Rect::from_points(&path.points);
        let follows_border = path.points.iter().all(|point| {
          (point.x - window.left()).abs() <= 2.0 ||
            (point.x - window.right()).abs() <= 2.0 ||
            (point.y - window.top()).abs() <= 2.0 ||
            (point.y - window.bottom()).abs() <= 2.0
        });
        follows_border && (bounds.width() > window.width() / 2.0 || bounds.height() > window.height() / 2.0)
      }
      _ => false
    }
  }

  #[test]
  fn resize_borders_keep_their_cursor_without_painting_a_highlight() {
    let _guard = control::test_lock();
    let context = Context::default();
    let original_style = context.style();
    control::show_main_window();
    let window = settle(&context, &[]).window_rect.unwrap();
    for position in [
      window.left_center(),
      window.right_center(),
      window.center_top(),
      window.center_bottom(),
      window.right_bottom() - Vec2::splat(2.0)
    ] {
      frame(&context, &[], vec![Event::PointerMoved(position)]);
      let hovered = frame(&context, &[], Vec::new());
      assert!(
        matches!(
          hovered.platform_output.cursor_icon,
          egui::CursorIcon::ResizeHorizontal | egui::CursorIcon::ResizeVertical | egui::CursorIcon::ResizeNwSe
        ),
        "resize hit testing must remain active at {position:?}"
      );
      assert!(
        !hovered
          .shapes
          .iter()
          .any(|shape| has_resize_highlight(&shape.shape, window)),
        "hovering {position:?} must not paint a resize highlight"
      );
      let pressed = frame(
        &context,
        &[],
        vec![Event::PointerButton {
          pos: position,
          button: PointerButton::Primary,
          pressed: true,
          modifiers: Modifiers::default()
        }]
      );
      assert!(
        !pressed
          .shapes
          .iter()
          .any(|shape| has_resize_highlight(&shape.shape, window)),
        "dragging {position:?} must not paint a resize highlight"
      );
      frame(
        &context,
        &[],
        vec![Event::PointerButton {
          pos: position,
          button: PointerButton::Primary,
          pressed: false,
          modifiers: Modifiers::default()
        }]
      );
      assert!(
        std::sync::Arc::ptr_eq(&context.style(), &original_style),
        "window styling must stay scoped"
      );
    }
    control::hide_main_window();
  }

  #[test]
  fn warning_badges_only_mark_load_errors_and_window_size_is_content_stable() {
    let _guard = control::test_lock();
    let context = Context::default();
    let mut plugins = fixture();
    plugins[0].name = "A very long plugin name that should wrap inside the card".into();
    plugins[1].detail = Some("Unloaded, but not an error".into());
    plugins.extend((0..20).map(|index| crate::plugins::PluginView {
      id: format!("overflow.{index}"),
      version: None,
      repository_url: None,
      name: format!("Overflow plugin {index}"),
      description: Some("Additional plugin description.".into()),
      logo: None,
      game_support: "Game independent".into(),
      state: crate::plugins::PluginState::Loaded,
      detail: Some("Additional metadata".into()),
      resident: true,
      has_main_ui: false,
      has_config_ui: false
    }));
    control::show_main_window();
    let first_observation = settle(&context, &plugins);
    let first = first_observation.window_rect.expect("window rect");
    let observation = test_observer::capture();
    assert_eq!(observation.warning_plugin_ids, ["failed.plugin"]);
    let scroll = observation.scroll_content_size.expect("plugin content size");
    let viewport = observation.scroll_inner_rect.expect("plugin viewport");
    assert!(scroll.y > viewport.height(), "overflow fixture must require scrolling");
    assert!(
      observation
        .plugin_card_rects
        .iter()
        .all(|rect| { (rect.width() - viewport.width()).abs() <= 2.0 })
    );
    frame(
      &context,
      &plugins,
      vec![
        Event::PointerMoved(viewport.center()),
        Event::MouseWheel {
          unit: egui::MouseWheelUnit::Line,
          delta: Vec2::new(0.0, -8.0),
          modifiers: Modifiers::default()
        },
      ]
    );
    assert!(
      test_observer::capture().scroll_offset.expect("scroll state").y > 0.0,
      "wheel input should move overflowing plugin content"
    );

    // Several unchanged frames must not drift, then changing content and tabs
    // must retain the user's chosen outer size.
    for _ in 0..4 {
      assert_eq!(settle(&context, &plugins).window_rect, Some(first));
    }
    let empty_observation = settle(&context, &[]);
    assert_eq!(empty_observation.window_rect, Some(first));
    assert!(empty_observation.scroll_content_size.unwrap().y <= empty_observation.scroll_inner_rect.unwrap().height());
    assert_eq!(empty_observation.scroll_offset.unwrap().y, 0.0);
    context.data_mut(|data| data.insert_temp(egui::Id::new("andromeda.workspace"), 2usize));
    assert_eq!(settle(&context, &plugins).window_rect, Some(first));
    context.data_mut(|data| data.insert_temp(egui::Id::new("andromeda.workspace"), 0usize));
    assert_eq!(settle(&context, &plugins).window_rect, Some(first));
    control::hide_main_window();
  }

  #[test]
  fn pointer_resize_larger_and_smaller_persists_through_content_changes() {
    let _guard = control::test_lock();
    let context = Context::default();
    let plugins = fixture();
    control::show_main_window();
    context.data_mut(|data| data.insert_temp(egui::Id::new("andromeda.workspace"), 2usize));
    let initial = settle(&context, &plugins).window_rect.expect("initial window");
    let anchor = initial.right_bottom() - Vec2::splat(2.0);
    resize_drag(&context, &plugins, anchor, anchor + Vec2::new(180.0, 120.0));
    let larger = settle(&context, &plugins).window_rect.expect("larger window");
    assert!(larger.width() > initial.width() && larger.height() > initial.height());

    resize_drag(
      &context,
      &plugins,
      larger.right_bottom() - Vec2::splat(2.0),
      larger.right_bottom() - Vec2::new(100.0, 80.0)
    );
    let smaller = settle(&context, &plugins).window_rect.expect("smaller window");
    assert!(smaller.width() < larger.width() && smaller.height() < larger.height());
    assert_eq!(settle(&context, &[]).window_rect, Some(smaller));
    context.data_mut(|data| data.insert_temp(egui::Id::new("andromeda.workspace"), 2usize));
    assert_eq!(settle(&context, &plugins).window_rect, Some(smaller));
    control::hide_main_window();
  }

  #[test]
  fn settings_sections_and_long_errors_never_resize_the_host_window() {
    let _guard = control::test_lock();
    let context = Context::default();
    let plugins = fixture();
    let mut snapshot = settings_fixture();
    snapshot.save_state = crate::settings::SaveState::Error("A deliberately long persistence error that must wrap inside the existing settings viewport instead of expanding the host window horizontally or vertically.".into());
    control::show_main_window();
    context.data_mut(|data| data.insert_temp(egui::Id::new("andromeda.workspace"), 2usize));

    let baseline = frame_with_snapshot(&context, &plugins, Vec::new(), &snapshot);
    let baseline_rect = test_observer::capture().window_rect.expect("settings window");
    assert!(!baseline.shapes.is_empty());
    for section in 0..3 {
      settings_view::test_set_section(&context, section);
      for _ in 0..8 {
        frame_with_snapshot(&context, &plugins, Vec::new(), &snapshot);
        assert_eq!(test_observer::capture().window_rect, Some(baseline_rect));
      }
    }
    assert_eq!(
      baseline_rect,
      test_observer::capture().window_rect.expect("stable settings window")
    );
    control::hide_main_window();
  }

  #[test]
  fn plugin_ui_controls_require_loaded_capability_and_dispatch_requests() {
    let _guard = control::test_lock();
    let context = Context::default();
    let mut plugins = fixture();
    plugins[0].has_main_ui = true;
    plugins[0].has_config_ui = true;
    control::show_main_window();
    control::set_selected_tab(0);

    let collapsed = settle(&context, &plugins);
    assert!(collapsed.plugin_controls.is_empty());
    click(&context, &plugins, collapsed.plugin_card_rects[0].center());
    let available = settle(&context, &plugins);
    assert_eq!(
      available
        .plugin_controls
        .iter()
        .map(|(id, action, _)| (id.as_str(), action.as_str()))
        .collect::<Vec<_>>(),
      [("loaded.plugin", "open"), ("loaded.plugin", "settings")]
    );

    test_observer::clear();
    click(&context, &plugins, available.plugin_controls[0].2.center());
    assert_eq!(
      test_observer::capture().plugin_actions,
      [("loaded.plugin".into(), "open".into())]
    );

    test_observer::clear();
    click(&context, &plugins, available.plugin_controls[1].2.center());
    assert_eq!(
      test_observer::capture().plugin_actions,
      [("loaded.plugin".into(), "settings".into())]
    );

    plugins[1].has_main_ui = true;
    plugins[2].has_config_ui = true;
    // Ineligible controls are checked in expanded bodies, not merely hidden.
    for index in [1, 2] {
      let rows = settle(&context, &plugins);
      click(
        &context,
        &plugins,
        rows.plugin_card_rects[index].min + Vec2::new(100.0, 24.0)
      );
    }
    let unavailable = settle(&context, &plugins);
    assert_eq!(unavailable.plugin_controls.len(), 2);
    assert!(
      unavailable
        .plugin_controls
        .iter()
        .all(|(id, _, _)| id == "loaded.plugin")
    );
    control::hide_main_window();
  }

  #[test]
  fn user_navigates_settings_sections_and_renders_controls() {
    let _guard = control::test_lock();
    let context = Context::default();
    let plugins = fixture();
    test_observer::clear();
    frame(&context, &plugins, Vec::new());
    let first = test_observer::capture();
    assert!(first.workspace_rects.iter().all(Option::is_some));

    context.data_mut(|data| data.insert_temp(egui::Id::new("andromeda.workspace"), 2usize));
    test_observer::clear();
    frame(&context, &plugins, Vec::new());
    let settings = test_observer::capture();
    assert!(settings.settings_labels.contains(&"General".to_string()));
    assert!(settings.settings_labels.contains(&"Input".to_string()));
    assert!(settings.settings_labels.contains(&"Advanced".to_string()));

    click(&context, &plugins, settings.section_rects[1].unwrap().center());
    test_observer::clear();
    frame(&context, &plugins, Vec::new());
    let input = test_observer::capture();
    assert!(input.settings_control_rects.len() >= 4);

    click(
      &context,
      &plugins,
      input.settings_control_rects.last().unwrap().center()
    );
    let reset_draft = settings_view::test_draft(&context);
    assert_eq!(reset_draft, Some(crate::settings::defaults()));

    click(&context, &plugins, input.section_rects[2].unwrap().center());
    test_observer::clear();
    frame(&context, &plugins, Vec::new());
    let advanced = test_observer::capture();
    assert!(advanced.section_rects.iter().all(Option::is_some));
    assert!(advanced.settings_labels.contains(&"Advanced".to_string()));
  }

  #[test]
  fn settings_save_transition_canonicalizes_without_erasing_unsaved_draft() {
    let _guard = control::test_lock();
    let context = Context::default();
    let plugins = fixture();
    context.data_mut(|data| data.insert_temp(egui::Id::new("andromeda.workspace"), 2usize));
    let ready = settings_fixture();
    frame_with_snapshot(&context, &plugins, Vec::new(), &ready);
    settings_view::test_set_input_section(&context);
    frame_with_snapshot(&context, &plugins, Vec::new(), &ready);

    let mut dirty = ready.applied.clone();
    dirty.ui_shortcut = "Ctrl+F12".into();
    settings_view::test_set_draft(&context, dirty.clone());
    test_observer::clear();
    frame_with_snapshot(&context, &plugins, Vec::new(), &ready);
    let controls = test_observer::capture().settings_control_rects;
    click_snapshot(&context, &plugins, controls[2].center(), &ready);
    let saving = crate::settings::SettingsSnapshot {
      applied: ready.applied.clone(),
      save_state: crate::settings::SaveState::Saving,
      config_path: ready.config_path.clone(),
      build_info: ready.build_info.clone(),
      cursor_status: ready.cursor_status.clone()
    };
    test_observer::clear();
    frame_with_snapshot(&context, &plugins, Vec::new(), &saving);
    let observation = test_observer::capture();
    assert_eq!(settings_view::test_draft(&context), Some(dirty.clone()));
    assert_eq!(observation.settings_editing_enabled, Some(false));

    // Completion may be the first result visible after Apply; no Saving frame
    // is required when the worker finishes between render passes.
    let saved = crate::settings::SettingsSnapshot {
      applied: dirty.clone(),
      save_state: crate::settings::SaveState::Saved,
      config_path: saving.config_path.clone(),
      build_info: saving.build_info.clone(),
      cursor_status: saving.cursor_status.clone()
    };
    frame_with_snapshot(&context, &plugins, Vec::new(), &saved);
    assert_eq!(settings_view::test_draft(&context), Some(dirty.clone()));

    let mut later = saved.applied.clone();
    later.ui_shortcut = "Alt+F12".into();
    settings_view::test_set_draft(&context, later.clone());
    let unrelated = crate::settings::SettingsSnapshot {
      applied: saved.applied.clone(),
      save_state: crate::settings::SaveState::Saved,
      config_path: saved.config_path.clone(),
      build_info: saved.build_info.clone(),
      cursor_status: saved.cursor_status.clone()
    };
    frame_with_snapshot(&context, &plugins, Vec::new(), &unrelated);
    assert_eq!(settings_view::test_draft(&context), Some(later));
  }

  #[test]
  fn settings_error_retains_draft_and_reset_is_local() {
    let _guard = control::test_lock();
    let context = Context::default();
    let plugins = fixture();
    context.data_mut(|data| data.insert_temp(egui::Id::new("andromeda.workspace"), 2usize));
    let ready = settings_fixture();
    frame_with_snapshot(&context, &plugins, Vec::new(), &ready);
    settings_view::test_set_input_section(&context);
    frame_with_snapshot(&context, &plugins, Vec::new(), &ready);
    let mut dirty = ready.applied.clone();
    dirty.ui_shortcut = "invalid".into();
    settings_view::test_set_draft(&context, dirty.clone());
    test_observer::clear();
    frame_with_snapshot(&context, &plugins, Vec::new(), &ready);
    let controls = test_observer::capture().settings_control_rects;
    click_snapshot(&context, &plugins, controls[2].center(), &ready);
    let error = crate::settings::SettingsSnapshot {
      applied: ready.applied.clone(),
      save_state: crate::settings::SaveState::Error("rejected".into()),
      config_path: ready.config_path.clone(),
      build_info: ready.build_info.clone(),
      cursor_status: ready.cursor_status.clone()
    };
    test_observer::clear();
    frame_with_snapshot(&context, &plugins, Vec::new(), &error);
    assert_eq!(settings_view::test_draft(&context), Some(dirty.clone()));
    assert!(test_observer::capture().settings_labels.contains(&"Input".to_string()));

    // A failed attempt clears the pending acceptance; retrying can then be
    // accepted by a Saved snapshot without requiring a visible Saving frame.
    let retry_controls = test_observer::capture().settings_control_rects;
    click_snapshot(&context, &plugins, retry_controls[2].center(), &error);
    let retry_saved = crate::settings::SettingsSnapshot {
      applied: dirty.clone(),
      save_state: crate::settings::SaveState::Saved,
      config_path: error.config_path.clone(),
      build_info: error.build_info.clone(),
      cursor_status: error.cursor_status.clone()
    };
    frame_with_snapshot(&context, &plugins, Vec::new(), &retry_saved);
    assert_eq!(settings_view::test_draft(&context), Some(dirty));
  }

  #[test]
  fn settings_ready_to_saved_completion_canonicalizes_without_intermediate_frame() {
    let _guard = control::test_lock();
    let context = Context::default();
    let plugins = fixture();
    context.data_mut(|data| data.insert_temp(egui::Id::new("andromeda.workspace"), 2usize));
    let ready = settings_fixture();
    frame_with_snapshot(&context, &plugins, Vec::new(), &ready);
    settings_view::test_set_input_section(&context);
    frame_with_snapshot(&context, &plugins, Vec::new(), &ready);

    let mut draft = ready.applied.clone();
    draft.ui_shortcut = "Ctrl+F12".into();
    settings_view::test_set_draft(&context, draft.clone());
    test_observer::clear();
    frame_with_snapshot(&context, &plugins, Vec::new(), &ready);
    let controls = test_observer::capture().settings_control_rects;
    click_snapshot(&context, &plugins, controls[2].center(), &ready);

    let saved = crate::settings::SettingsSnapshot {
      applied: draft.clone(),
      save_state: crate::settings::SaveState::Saved,
      config_path: ready.config_path.clone(),
      build_info: ready.build_info.clone(),
      cursor_status: ready.cursor_status.clone()
    };
    frame_with_snapshot(&context, &plugins, Vec::new(), &saved);
    assert_eq!(settings_view::test_draft(&context), Some(draft));
  }

  #[test]
  fn settings_ready_to_saved_completion_canonicalizes_raw_shortcut_and_clears_pending() {
    let _guard = control::test_lock();
    let context = Context::default();
    let plugins = fixture();
    context.data_mut(|data| data.insert_temp(egui::Id::new("andromeda.workspace"), 2usize));
    let ready = settings_fixture();
    frame_with_snapshot(&context, &plugins, Vec::new(), &ready);
    settings_view::test_set_input_section(&context);
    frame_with_snapshot(&context, &plugins, Vec::new(), &ready);

    let mut raw = ready.applied.clone();
    raw.ui_shortcut = "shift+f10".into();
    settings_view::test_set_draft(&context, raw.clone());
    test_observer::clear();
    frame_with_snapshot(&context, &plugins, Vec::new(), &ready);
    let controls = test_observer::capture().settings_control_rects;
    click_snapshot(&context, &plugins, controls[2].center(), &ready);

    let mut canonical = raw;
    canonical.ui_shortcut = "Shift+F10".into();
    let saved = crate::settings::SettingsSnapshot {
      applied: canonical.clone(),
      save_state: crate::settings::SaveState::Saved,
      config_path: ready.config_path.clone(),
      build_info: ready.build_info.clone(),
      cursor_status: ready.cursor_status.clone()
    };
    test_observer::clear();
    frame_with_snapshot(&context, &plugins, Vec::new(), &saved);
    let observation = test_observer::capture();
    assert_eq!(settings_view::test_draft(&context), Some(canonical));
    assert_eq!(observation.settings_editing_enabled, Some(true));
    assert_eq!(observation.settings_apply_enabled, Some(false));
  }

  #[test]
  fn user_clicks_close_button_and_hidden_window_stops_painting() {
    let _guard = control::test_lock();
    let context = Context::default();
    let plugins = fixture();
    control::show_main_window();
    let observation = settle(&context, &plugins);
    let window = observation.window_rect.expect("window response rect");

    // The close button is the rightmost title-bar control. Its position is
    // derived from the observed window response rather than guessed globally.
    let close = Pos2::new(window.right() - 12.0, window.top() + 12.0);
    click(&context, &plugins, close);
    assert!(!control::main_window_visible(), "close={close:?}, window={window:?}");

    let hidden = context.run(raw_input(Vec::new()), draw);
    assert!(hidden.shapes.is_empty());
  }

  #[test]
  fn empty_installed_view_reports_actual_empty_label() {
    let _guard = control::test_lock();
    let context = Context::default();
    let plugins = Vec::new();
    control::show_main_window();
    let view = settle(&context, &plugins);
    assert_eq!(view.visible_row_ids, Vec::<String>::new());
    assert_eq!(view.empty_labels, ["No installed plugins found."]);
    control::hide_main_window();
  }
}
