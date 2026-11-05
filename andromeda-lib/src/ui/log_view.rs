use std::sync::Arc;

use egui::{Frame, Id, RichText, ScrollArea, Ui};
use log::Level;

use super::theme;
use crate::log_history::{self, Entry};

const LEVELS: [(Level, &str); 5] = [
  (Level::Error, "Error"),
  (Level::Warn, "Warn"),
  (Level::Info, "Info"),
  (Level::Debug, "Debug"),
  (Level::Trace, "Trace")
];

#[derive(Clone)]
struct ViewState {
  visible: [bool; 5],
  entries: Vec<Arc<Entry>>
}

impl Default for ViewState {
  fn default() -> Self {
    Self {
      visible: [true; 5],
      entries: Vec::new()
    }
  }
}

fn color(level: Level) -> egui::Color32 {
  match level {
    Level::Error => theme::ERROR,
    Level::Warn => theme::WARNING,
    Level::Info => theme::TEXT,
    Level::Debug => theme::ACCENT,
    Level::Trace => theme::MUTED
  }
}

pub(super) fn draw(ui: &mut Ui) {
  let id = Id::new("andromeda.settings.log");
  let mut state = ui
    .ctx()
    .data_mut(|data| data.get_temp::<ViewState>(id).unwrap_or_default());
  if let Some(entries) = log_history::snapshot() {
    state.entries = entries;
  }
  panel(ui, &mut state);
  ui.ctx().data_mut(|data| data.insert_temp(id, state));
}

fn panel(ui: &mut Ui, state: &mut ViewState) {
  ui.label(
    RichText::new("Andromeda log")
      .font(theme::font(18.0, true))
      .color(theme::TEXT)
  );
  ui.label(
    RichText::new(format!(
      "Live session history · up to {} recent entries",
      log_history::MAX_ENTRIES
    ))
    .color(theme::MUTED)
  );
  ui.horizontal_wrapped(|ui| {
    for (index, (level, label)) in LEVELS.iter().enumerate() {
      let response = ui.checkbox(&mut state.visible[index], RichText::new(*label).color(color(*level)));
      #[cfg(test)]
      ui.ctx()
        .data_mut(|data| data.insert_temp(Id::new(("log-toggle", index)), response.rect));
      response.on_hover_text("Show or hide this level in the viewer. Captured logs are retained.");
    }
  });

  let entries: Vec<_> = state
    .entries
    .iter()
    .filter(|entry| state.visible[entry.level as usize - 1])
    .collect();
  ui.small(format!(
    "{} of {} retained entries shown",
    entries.len(),
    state.entries.len()
  ));
  let lines: Vec<_> = entries
    .iter()
    .flat_map(|entry| entry.text.lines().map(move |line| (entry.level, line)))
    .collect();
  Frame::new()
    .fill(theme::BACKGROUND)
    .stroke(egui::Stroke::new(1.0, theme::BORDER))
    .corner_radius(6.0)
    .inner_margin(10)
    .show(ui, |ui| {
      ui.set_min_width(ui.available_width());
      ui.spacing_mut().item_spacing.y = 2.0;
      let row_height = ui.text_style_height(&egui::TextStyle::Monospace);
      ScrollArea::both()
        .id_salt("andromeda.log.entries")
        .max_height(300.0)
        .auto_shrink([false, false])
        .stick_to_bottom(true)
        .show_rows(ui, row_height, lines.len().max(1), |ui, rows| {
          if lines.is_empty() {
            ui.colored_label(
              theme::MUTED,
              if state.entries.is_empty() {
                "No log entries yet."
              } else {
                "No entries match the selected levels."
              }
            );
            return;
          }
          for row in rows {
            let (level, line) = lines[row];
            ui.add(egui::Label::new(RichText::new(line).monospace().color(color(level))).extend());
          }
        });
    });
}

#[cfg(test)]
mod tests {
  use super::*;
  use egui::{Context, Event, Modifiers, PointerButton, RawInput, Rect};

  fn frame(context: &Context, state: &mut ViewState, events: Vec<Event>) -> String {
    let output = context.run(
      RawInput {
        screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0))),
        events,
        ..Default::default()
      },
      |context| {
        egui::CentralPanel::default().show(context, |ui| panel(ui, state));
      }
    );
    fn text(shape: &egui::Shape, result: &mut String) {
      match shape {
        egui::Shape::Text(shape) => {
          result.push_str(shape.galley.text());
          result.push('\n');
        }
        egui::Shape::Vec(shapes) => {
          for shape in shapes {
            text(shape, result);
          }
        }
        _ => {}
      }
    }
    let mut result = String::new();
    for shape in output.shapes {
      text(&shape.shape, &mut result);
    }
    result
  }

  fn toggle(context: &Context, state: &mut ViewState, index: usize) -> String {
    let pos = context.data(|data| data.get_temp::<Rect>(Id::new(("log-toggle", index))).unwrap().center());
    frame(
      context,
      state,
      vec![
        Event::PointerMoved(pos),
        Event::PointerButton {
          pos,
          button: PointerButton::Primary,
          pressed: true,
          modifiers: Modifiers::NONE
        },
      ]
    );
    frame(
      context,
      state,
      vec![Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE
      }]
    )
  }

  #[test]
  fn level_checkboxes_hide_and_restore_records_including_continuation_lines() {
    let context = Context::default();
    theme::install_fonts(&context);
    let mut state = ViewState::default();
    assert!(frame(&context, &mut state, Vec::new()).contains("No log entries yet."));
    state.entries = LEVELS
      .iter()
      .map(|(level, label)| {
        Arc::new(Entry {
          level: *level,
          text: format!("fixture-{label}\ncontinuation-{label}")
        })
      })
      .collect();
    frame(&context, &mut state, Vec::new());
    for index in 0..LEVELS.len() {
      let hidden = toggle(&context, &mut state, index);
      for (other, (_, label)) in LEVELS.iter().enumerate() {
        assert_eq!(hidden.contains(&format!("fixture-{label}")), other != index);
        assert_eq!(hidden.contains(&format!("continuation-{label}")), other != index);
      }
      let restored = toggle(&context, &mut state, index);
      assert!(restored.contains(&format!("fixture-{}", LEVELS[index].1)));
    }
    for index in 0..LEVELS.len() {
      toggle(&context, &mut state, index);
    }
    assert!(frame(&context, &mut state, Vec::new()).contains("No entries match the selected levels."));
    assert_eq!(state.entries.len(), 5);
  }
}
