//! The host-owned Andromeda control window. Plugin drawing remains independent
//! of this window's visibility.

use egui::Context;

use super::control;

#[cfg(test)]
mod test_observer {
  use egui::Rect;
  use std::sync::{Mutex, OnceLock};

  #[derive(Clone, Debug, Default)]
  pub(super) struct FrameObservation {
    pub(super) window_rect: Option<Rect>,
    pub(super) tab_rects: [Option<Rect>; 3],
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
  let mut open = true;
  let window_response = egui::Window::new("Andromeda")
    .open(&mut open)
    .resizable(true)
    .show(context, |ui| {
      ui.heading("Andromeda");
      ui.separator();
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

  fn frame(context: &Context, plugins: &[crate::plugins::PluginView], events: Vec<Event>) -> FullOutput {
    context.run(raw_input(events), |context| draw_with_plugins(context, plugins))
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
