use egui::{Frame, Id, Layout, Ui, Vec2};

use crate::settings::{SaveState, SettingsDraft, SettingsSnapshot};

#[derive(Clone, Copy, PartialEq)]
enum Section {
  General,
  Input,
  Advanced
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

pub(super) fn draw(ui: &mut Ui, snapshot: &SettingsSnapshot, apply_fn: fn(SettingsDraft) -> Result<(), String>) {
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
  ui.horizontal(|ui| {
    ui.allocate_ui_with_layout(
      Vec2::new(132.0, ui.available_height()),
      Layout::top_down(egui::Align::Min),
      |ui| {
        ui.strong("Settings");
        ui.add_space(8.0);
        for (value, label, index) in [
          (Section::General, "General", 0),
          (Section::Input, "Input", 1),
          (Section::Advanced, "Advanced", 2)
        ] {
          let response = ui.add_sized([116.0, 30.0], egui::SelectableLabel::new(section == value, label));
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
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
      Frame::group(ui.style()).show(ui, |ui| match section {
        Section::General => general(ui, snapshot),
        Section::Input => input(ui, snapshot, &mut state, apply_fn),
        Section::Advanced => advanced(ui, snapshot)
      });
    });
  });

  ui.ctx().data_mut(|data| {
    data.insert_temp(section_id, section);
    data.insert_temp(state_id, state);
  });
}

fn general(ui: &mut Ui, snapshot: &SettingsSnapshot) {
  ui.heading("General");
  #[cfg(test)]
  super::test_observer::record_settings_label("General");
  ui.label("Andromeda keeps this window available from its UI shortcut.");
  ui.label(format!("Build: {}", snapshot.build_info));
  ui.label("Use the Plugins workspace to inspect installed plugin state.");
}

fn input(
  ui: &mut Ui,
  snapshot: &SettingsSnapshot,
  state: &mut ViewState,
  apply_fn: fn(SettingsDraft) -> Result<(), String>
) {
  ui.heading("Input");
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
    let apply_button = ui.add_enabled(!busy && state.draft != state.applied, egui::Button::new("Apply"));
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
    let reset = ui.add_enabled(!busy, egui::Button::new("Reset"));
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
    ui.colored_label(egui::Color32::LIGHT_RED, error);
  }
  match &snapshot.save_state {
    SaveState::Saving => {
      ui.small("Saving…");
    }
    SaveState::Error(error) => {
      ui.colored_label(egui::Color32::LIGHT_RED, error);
    }
    SaveState::Saved => {
      ui.small("Saved");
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

fn advanced(ui: &mut Ui, snapshot: &SettingsSnapshot) {
  ui.heading("Advanced");
  #[cfg(test)]
  super::test_observer::record_settings_label("Advanced");
  ui.label("Read-only diagnostics");
  ui.monospace(format!(
    "Configuration: {}",
    snapshot.config_path.as_deref().unwrap_or("Unavailable")
  ));
  ui.monospace(format!("Cursor: {}", snapshot.cursor_status));
  ui.label("Persistence runs without blocking the UI.");
}
