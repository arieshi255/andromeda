//! Installed-plugin status navigation, independent of the text search.

use egui::{Id, Ui, Vec2};

use super::navigation;
use crate::{
  RepositorySnapshot,
  plugins::{PluginState, PluginView}
};

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub(super) enum Filter {
  #[default]
  All,
  Enabled,
  Disabled,
  Failed,
  Incompatible,
  Attention
}

impl Filter {
  const ALL: [Self; 6] = [
    Self::All,
    Self::Enabled,
    Self::Disabled,
    Self::Failed,
    Self::Incompatible,
    Self::Attention
  ];

  pub(super) fn matches(self, plugin: &PluginView, repositories: &RepositorySnapshot) -> bool {
    match self {
      Self::All => true,
      Self::Enabled => plugin.state.is_loaded(),
      Self::Disabled => plugin.state == PluginState::Unloaded,
      Self::Failed => matches!(plugin.state, PluginState::Failed | PluginState::Quarantined),
      Self::Incompatible => plugin.state == PluginState::Incompatible,
      Self::Attention => {
        plugin.state.needs_attention() ||
          repositories.selections.iter().any(|selection| {
            selection.id == plugin.id && plugin.version.as_deref() != Some(selection.version.as_str())
          })
      }
    }
  }

  fn label(self) -> &'static str {
    match self {
      Self::All => "All",
      Self::Enabled => "Enabled",
      Self::Disabled => "Disabled",
      Self::Failed => "Failed",
      Self::Incompatible => "Incompatible",
      Self::Attention => "Needs attention"
    }
  }

  pub(super) fn empty_label(self) -> &'static str {
    match self {
      Self::All => "No installed plugins found.",
      Self::Enabled => "No enabled plugins.",
      Self::Disabled => "No disabled plugins.",
      Self::Failed => "No failed plugins.",
      Self::Incompatible => "No incompatible plugins.",
      Self::Attention => "All clear"
    }
  }
}

pub(super) fn draw(ui: &mut Ui, plugins: &[PluginView], repositories: &RepositorySnapshot) -> (Filter, String) {
  let filter_id = Id::new("andromeda.plugin-filter");
  let search_id = Id::new("andromeda.plugin-search");
  let mut filter = ui
    .ctx()
    .data(|data| data.get_temp::<Filter>(filter_id).unwrap_or_default());
  let mut search = ui
    .ctx()
    .data(|data| data.get_temp::<String>(search_id).unwrap_or_default());
  ui.horizontal_wrapped(|ui| {
    ui.spacing_mut().item_spacing = Vec2::new(6.0, 8.0);
    for candidate in Filter::ALL {
      let count = plugins
        .iter()
        .filter(|plugin| candidate.matches(plugin, repositories))
        .count();
      let response = navigation::button(ui, filter == candidate, candidate.label(), Some(count));
      #[cfg(test)]
      super::test_observer::record_plugin_filter(candidate.label(), count, response.id, response.rect);
      if response.clicked() {
        filter = candidate;
      }
      if candidate == Filter::Failed {
        response.on_hover_text("Failed or quarantined plugins.");
      }
    }
    // Reserve the search control's whole width before laying it out, so it
    // moves to a new line rather than shrinking between the tabs and Clear.
    ui.allocate_ui_with_layout(
      Vec2::new(300.0, 32.0),
      egui::Layout::left_to_right(egui::Align::Center),
      |ui| {
        ui.add(
          egui::TextEdit::singleline(&mut search)
            .id(search_id)
            .hint_text("Search plugins or games…")
            .margin(Vec2::new(10.0, 6.0))
            .desired_width(220.0_f32.min(ui.available_width()))
        );
        if !search.is_empty() && ui.small_button("Clear").clicked() {
          search.clear();
        }
      }
    );
  });
  ui.ctx().data_mut(|data| {
    data.insert_temp(filter_id, filter);
    data.insert_temp(search_id, search.clone());
  });
  ui.add_space(10.0);
  (filter, search)
}
