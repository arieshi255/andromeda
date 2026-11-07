use egui::{Align, Frame, Id, Layout, Ui};

use super::theme;
use crate::settings::{SaveState, SettingsDraft, SettingsSnapshot};

#[derive(Clone, Copy, PartialEq)]
enum Section {
  General,
  Input,
  Advanced,
  Repositories
}

#[derive(Clone, Copy, PartialEq)]
enum SaveKind {
  Ready,
  Saving,
  Saved,
  Error
}

#[derive(Clone)]
struct ViewState {
  draft: SettingsDraft,
  applied: SettingsDraft,
  pending: Option<SettingsDraft>,
  local_error: Option<String>
}

fn save_kind(state: &SaveState) -> SaveKind {
  match state {
    SaveState::Ready => SaveKind::Ready,
    SaveState::Saving => SaveKind::Saving,
    SaveState::Saved => SaveKind::Saved,
    SaveState::Error(_) => SaveKind::Error
  }
}

pub(super) fn draw(
  ui: &mut Ui,
  snapshot: &SettingsSnapshot,
  apply_fn: fn(SettingsDraft) -> Result<(), String>,
  repositories: &crate::RepositorySnapshot,
  actions: super::repository_view::Actions
) {
  let section_id = Id::new("andromeda.settings.section");
  let state_id = Id::new("andromeda.settings.view_state");
  let mut section = ui
    .ctx()
    .data(|data| data.get_temp::<Section>(section_id).unwrap_or(Section::General));
  let current_save = save_kind(&snapshot.save_state);
  let mut state = ui.ctx().data(|data| {
    data.get_temp::<ViewState>(state_id).unwrap_or_else(|| ViewState {
      draft: snapshot.applied.clone(),
      applied: snapshot.applied.clone(),
      pending: None,
      local_error: None
    })
  });

  // The accepted draft is the completion correlation boundary. This also
  // handles a worker that completes between frames, or while this view is
  // closed, where no Saving frame is observable.
  let pending_matches = state.pending.as_ref().is_some_and(|pending| {
    pending.override_host_cursor == snapshot.applied.override_host_cursor &&
      pending
        .ui_shortcut
        .parse::<andromeda_common::config::UiShortcut>()
        .is_ok_and(|shortcut| shortcut.to_string() == snapshot.applied.ui_shortcut)
  });
  if current_save == SaveKind::Saved && pending_matches {
    state.draft = snapshot.applied.clone();
    state.applied = snapshot.applied.clone();
    state.pending = None;
    state.local_error = None;
  } else if current_save == SaveKind::Error {
    state.pending = None;
  } else if state.pending.is_none() && state.draft == state.applied && current_save != SaveKind::Saving {
    state.draft = snapshot.applied.clone();
    state.applied = snapshot.applied.clone();
  }
  ui.allocate_ui_with_layout(ui.available_size(), Layout::left_to_right(Align::Min), |ui| {
    ui.allocate_ui_with_layout(
      egui::vec2(132.0, ui.available_height()),
      Layout::top_down(egui::Align::Min),
      |ui| {
        ui.label(
          egui::RichText::new("PREFERENCES")
            .font(theme::font(11.0, true))
            .color(theme::MUTED)
        );
        ui.add_space(12.0);
        for (value, label, index) in [
          (Section::General, "General", 0),
          (Section::Input, "Input", 1),
          (Section::Advanced, "Advanced", 2),
          (Section::Repositories, "Repositories", 3)
        ] {
          let response = ui.add_sized(
            [116.0, 34.0],
            egui::SelectableLabel::new(
              section == value,
              egui::RichText::new(label).font(theme::font(14.0, section == value))
            )
          );
          #[cfg(test)]
          super::test_observer::record_section(index, response.rect);
          #[cfg(test)]
          super::test_observer::record_settings_label(label);
          if response.clicked() {
            section = value;
          }
        }
      }
    );
    ui.separator();
    let content_size = ui.available_size();
    ui.allocate_ui_with_layout(content_size, Layout::top_down(Align::Min), |ui| {
      egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .max_width(content_size.x)
        .show(ui, |ui| {
          Frame::new()
            .fill(theme::CARD)
            .stroke(egui::Stroke::new(1.0, theme::BORDER))
            .corner_radius(theme::PANEL_RADIUS)
            .inner_margin(18)
            .show(ui, |ui| {
              ui.set_width(ui.available_width());
              ui.spacing_mut().item_spacing.y = 12.0;
              match section {
                Section::General => general(ui, snapshot),
                Section::Input => input(ui, snapshot, &mut state, apply_fn),
                Section::Advanced => advanced(ui, snapshot),
                Section::Repositories => super::repository_view::repositories(ui, repositories, actions)
              }
            });
        });
    });
  });

  ui.ctx().data_mut(|data| {
    data.insert_temp(section_id, section);
    data.insert_temp(state_id, state);
  });
}

pub(super) fn show_repositories(context: &egui::Context) {
  context.data_mut(|data| {
    data.insert_temp(Id::new("andromeda.workspace"), 2usize);
    data.insert_temp(Id::new("andromeda.settings.section"), Section::Repositories);
  });
}

fn heading(ui: &mut Ui, title: &str, description: &str) {
  ui.label(
    egui::RichText::new(title)
      .font(theme::font(22.0, true))
      .color(theme::TEXT)
  );
  ui.label(egui::RichText::new(description).color(theme::MUTED));
  ui.add_space(4.0);
}

fn general(ui: &mut Ui, snapshot: &SettingsSnapshot) {
  heading(ui, "General", "You can configure Andromeda settings here, view logs, and add repositories.");
  #[cfg(test)]
  super::test_observer::record_settings_label("General");
  ui.label(format!(
    "Press {} to show or hide this window.",
    snapshot.applied.ui_shortcut
  ));
  ui.label("Filter Installed Plugins by status. Needs attention brings errors, pending updates, and required restarts together.");
  ui.separator();
  ui.label(egui::RichText::new(format!("Build: {}", snapshot.build_info)).color(theme::MUTED));
}

fn input(
  ui: &mut Ui,
  snapshot: &SettingsSnapshot,
  state: &mut ViewState,
  apply_fn: fn(SettingsDraft) -> Result<(), String>
) {
  heading(ui, "Input", "Choose how you open and interact with Andromeda.");
  #[cfg(test)]
  super::test_observer::record_settings_label("Input");
  let before = state.draft.clone();
  let busy = matches!(snapshot.save_state, SaveState::Saving) || state.pending.is_some();
  #[cfg(test)]
  super::test_observer::record_settings_editing_enabled(!busy);
  ui.add_enabled_ui(!busy, |ui| {
    ui.horizontal(|ui| {
      ui.label("UI shortcut");
      let response = ui.add(egui::TextEdit::singleline(&mut state.draft.ui_shortcut).desired_width(180.0));
      #[cfg(test)]
      super::test_observer::record_settings_control(response.rect);
    });
    let response = ui.checkbox(
      &mut state.draft.override_host_cursor,
      "Allow Andromeda to manage the OS cursor in this UI"
    );
    #[cfg(test)]
    super::test_observer::record_settings_control(response.rect);
  });
  if state.draft != before {
    state.local_error = None;
  }

  ui.horizontal(|ui| {
    let apply_button = ui.add_enabled(
      !busy && state.draft != state.applied,
      egui::Button::new("Apply")
        .fill(theme::ACCENT_FILL)
        .min_size(egui::vec2(78.0, 32.0))
    );
    #[cfg(test)]
    super::test_observer::record_settings_control(apply_button.rect);
    #[cfg(test)]
    super::test_observer::record_settings_apply_enabled(apply_button.enabled());
    if apply_button.clicked() {
      state.local_error = None;
      #[cfg(test)]
      super::test_observer::record_settings_action("Apply");
      let submitted = state.draft.clone();
      match apply_fn(submitted.clone()) {
        Ok(()) => state.pending = Some(submitted),
        Err(error) => state.local_error = Some(error)
      }
    }
    let reset = ui
      .add_enabled(
        !busy,
        egui::Button::new("Reset defaults").min_size(egui::vec2(110.0, 32.0))
      )
      .on_hover_text("Restore the default values in this form. Select Apply to save them.");
    #[cfg(test)]
    super::test_observer::record_settings_control(reset.rect);
    if reset.clicked() {
      state.draft = crate::settings::defaults();
      state.local_error = None;
      #[cfg(test)]
      super::test_observer::record_settings_action("Reset");
    }
  });
  if let Some(error) = &state.local_error {
    ui.colored_label(theme::ERROR, error);
  }
  match &snapshot.save_state {
    SaveState::Saving => {
      ui.small("Saving…");
    }
    SaveState::Error(error) => {
      ui.colored_label(theme::ERROR, error);
    }
    SaveState::Saved => {
      ui.colored_label(theme::SUCCESS, "Saved");
    }
    SaveState::Ready => {}
  }
}

#[cfg(test)]
pub(super) fn test_set_draft(ui: &egui::Context, draft: SettingsDraft) {
  let id = Id::new("andromeda.settings.view_state");
  ui.data_mut(|data| {
    if let Some(mut state) = data.get_temp::<ViewState>(id) {
      state.draft = draft;
      data.insert_temp(id, state);
    }
  });
}

#[cfg(test)]
pub(super) fn test_draft(ui: &egui::Context) -> Option<SettingsDraft> {
  ui.data(|data| {
    data
      .get_temp::<ViewState>(Id::new("andromeda.settings.view_state"))
      .map(|state| state.draft)
  })
}

#[cfg(test)]
pub(super) fn test_set_input_section(ui: &egui::Context) {
  ui.data_mut(|data| data.insert_temp(Id::new("andromeda.settings.section"), Section::Input));
}

#[cfg(test)]
pub(super) fn test_set_section(ui: &egui::Context, index: usize) {
  let section = match index {
    1 => Section::Input,
    2 => Section::Advanced,
    3 => Section::Repositories,
    _ => Section::General
  };
  ui.data_mut(|data| data.insert_temp(Id::new("andromeda.settings.section"), section));
}

fn advanced(ui: &mut Ui, snapshot: &SettingsSnapshot) {
  heading(ui, "Advanced", "Read-only diagnostics for this session.");
  #[cfg(test)]
  super::test_observer::record_settings_label("Advanced");
  ui.monospace(format!(
    "Configuration: {}",
    snapshot.config_path.as_deref().unwrap_or("Unavailable")
  ));
  ui.monospace(format!("Cursor: {}", snapshot.cursor_status));
  ui.label("Persistence runs without blocking the UI.");
  ui.separator();
  crate::ui::log_view::draw(ui);
}
