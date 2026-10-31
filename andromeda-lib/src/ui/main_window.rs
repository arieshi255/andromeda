//! The host-owned Andromeda control window. Plugin drawing remains independent
//! of this window's visibility.

use egui::Context;

use super::control;

#[path = "settings_view.rs"]
mod settings_view;

#[cfg(test)]
pub(super) mod test_observer {
  use egui::Rect;
  use std::sync::{Mutex, OnceLock};

  #[derive(Clone, Debug, Default)]
  pub(super) struct FrameObservation {
    pub(super) window_rect: Option<Rect>,
    pub(super) tab_rects: [Option<Rect>; 3],
    pub(super) workspace_rects: [Option<Rect>; 2],
    pub(super) section_rects: [Option<Rect>; 3],
    pub(super) settings_control_rects: Vec<Rect>,
    pub(super) settings_editing_enabled: Option<bool>,
    pub(super) settings_apply_enabled: Option<bool>,
    pub(super) settings_labels: Vec<String>,
    pub(super) settings_actions: Vec<String>,
    pub(super) visible_row_ids: Vec<String>,
    pub(super) empty_labels: Vec<String>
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

  pub(super) fn record_tab(index: usize, rect: Rect) {
    if let Ok(mut observation) = observation().lock() {
      observation.tab_rects[index] = Some(rect);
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

  pub(super) fn record_window(rect: Rect) {
    if let Ok(mut observation) = observation().lock() {
      observation.window_rect = Some(rect);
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
  let mut open = true;
  let window_response = egui::Window::new("Andromeda")
    .open(&mut open)
    .resizable(true)
    .default_width(720.0)
    .min_width(520.0)
    .min_height(360.0)
    .show(context, |ui| {
      ui.heading("Andromeda");
      ui.separator();
      let workspace_id = egui::Id::new("andromeda.workspace");
      let mut workspace = ui.ctx().data(|data| data.get_temp::<usize>(workspace_id).unwrap_or(0));
      ui.horizontal(|ui| {
        for (index, label) in ["Plugins", "Settings"].into_iter().enumerate() {
          let response = ui.selectable_label(workspace == index, label);
          #[cfg(test)]
          test_observer::record_workspace(index, response.rect);
          if response.clicked() {
            workspace = index;
          }
        }
      });
      ui.ctx().data_mut(|data| data.insert_temp(workspace_id, workspace));
      ui.separator();
      if workspace == 0 {
        draw_plugins(ui, plugins);
      } else {
        settings_view::draw(ui, snapshot, apply);
      }
    });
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

fn draw_plugins(ui: &mut egui::Ui, plugins: &[crate::plugins::PluginView]) {
  let mut tab = control::selected_tab();
  ui.horizontal(|ui| {
    for (index, label) in ["Installed plugins", "Loaded plugins", "Unloaded plugins"]
      .into_iter()
      .enumerate()
    {
      let response = ui.selectable_label(tab == index, label);
      #[cfg(test)]
      test_observer::record_tab(index, response.rect);
      if response.clicked() {
        tab = index;
      }
    }
  });
  control::set_selected_tab(tab);
  ui.separator();
  let rows = plugins
    .iter()
    .filter(|plugin| visible_for_tab(tab, plugin))
    .collect::<Vec<_>>();
  egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
    if rows.is_empty() {
      let label = match tab {
        1 => "No plugins are loaded.",
        2 => "No unloaded plugins to show.",
        _ => "No installed plugins found."
      };
      ui.label(label);
      #[cfg(test)]
      test_observer::record_empty_label(label);
    } else {
      for plugin in rows {
        #[cfg(test)]
        test_observer::record_row(&plugin.id);
        ui.group(|ui| {
          ui.label(if plugin.name.is_empty() { &plugin.id } else { &plugin.name });
          ui.small(format!("{} · {}", plugin.id, state_label(&plugin.state)));
          if let Some(detail) = &plugin.detail {
            ui.label(detail);
          }
          if plugin.resident && !plugin.state.is_loaded() {
            ui.small("DLL remains resident until the game restarts.");
          }
        });
      }
    }
  });
}

fn visible_for_tab(tab: usize, plugin: &crate::plugins::PluginView) -> bool {
  match tab {
    1 => plugin.state.is_loaded(),
    2 => !plugin.state.is_loaded(),
    _ => true
  }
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
        name: "Loaded plugin".into(),
        state: crate::plugins::PluginState::Loaded,
        detail: None,
        resident: true
      },
      crate::plugins::PluginView {
        id: "resident.inactive".into(),
        name: "Resident inactive".into(),
        state: crate::plugins::PluginState::Unloaded,
        detail: None,
        resident: true
      },
      crate::plugins::PluginView {
        id: "failed.plugin".into(),
        name: "Failed plugin".into(),
        state: crate::plugins::PluginState::Failed,
        detail: Some("bad DLL".into()),
        resident: false
      },
    ]
  }

  fn raw_input(events: Vec<Event>) -> RawInput {
    RawInput {
      screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 600.0))),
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

  #[test]
  fn hidden_window_paints_nothing_and_visible_window_paints_host_ui() {
    let _guard = control::test_lock();
    let context = Context::default();
    control::hide_main_window();
    let hidden = context.run(egui::RawInput::default(), draw);
    assert!(hidden.shapes.is_empty());
    control::show_main_window();
    let visible = context.run(egui::RawInput::default(), draw);
    assert!(!visible.shapes.is_empty());
    control::hide_main_window();
  }

  #[test]
  fn user_clicks_select_loaded_unloaded_and_installed_rows() {
    let _guard = control::test_lock();
    let context = Context::default();
    let plugins = fixture();
    control::show_main_window();
    control::set_selected_tab(0);

    let installed = settle(&context, &plugins);
    assert_eq!(
      installed.visible_row_ids,
      ["loaded.plugin", "resident.inactive", "failed.plugin"]
    );
    assert!(installed.tab_rects.iter().all(Option::is_some));

    click(&context, &plugins, installed.tab_rects[1].unwrap().center());
    let loaded = settle(&context, &plugins);
    assert_eq!(control::selected_tab(), 1);
    assert_eq!(loaded.visible_row_ids, ["loaded.plugin"]);
    assert!(!loaded.visible_row_ids.contains(&"resident.inactive".to_string()));
    assert!(!loaded.visible_row_ids.contains(&"failed.plugin".to_string()));

    click(&context, &plugins, loaded.tab_rects[2].unwrap().center());
    let unloaded = settle(&context, &plugins);
    assert_eq!(control::selected_tab(), 2);
    assert_eq!(unloaded.visible_row_ids, ["resident.inactive", "failed.plugin"]);
    assert!(unloaded.visible_row_ids.contains(&"resident.inactive".to_string()));
    assert!(!unloaded.visible_row_ids.contains(&"loaded.plugin".to_string()));

    click(&context, &plugins, unloaded.tab_rects[0].unwrap().center());
    let installed_again = settle(&context, &plugins);
    assert_eq!(control::selected_tab(), 0);
    assert_eq!(installed_again.visible_row_ids, installed.visible_row_ids);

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

    context.data_mut(|data| data.insert_temp(egui::Id::new("andromeda.workspace"), 1usize));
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
    context.data_mut(|data| data.insert_temp(egui::Id::new("andromeda.workspace"), 1usize));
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
    context.data_mut(|data| data.insert_temp(egui::Id::new("andromeda.workspace"), 1usize));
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
    context.data_mut(|data| data.insert_temp(egui::Id::new("andromeda.workspace"), 1usize));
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
    context.data_mut(|data| data.insert_temp(egui::Id::new("andromeda.workspace"), 1usize));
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
  fn empty_filtered_view_reports_actual_empty_label() {
    let _guard = control::test_lock();
    let context = Context::default();
    let plugins = vec![crate::plugins::PluginView {
      id: "loaded.plugin".into(),
      name: "Loaded plugin".into(),
      state: crate::plugins::PluginState::Loaded,
      detail: None,
      resident: true
    }];
    control::show_main_window();
    control::set_selected_tab(2);
    let view = settle(&context, &plugins);
    assert_eq!(view.visible_row_ids, Vec::<String>::new());
    assert_eq!(view.empty_labels, ["No unloaded plugins to show."]);
    control::hide_main_window();
  }
}
