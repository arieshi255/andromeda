//! Snapshot-only repository presentation. Actions enqueue work; they never wait for I/O.

use std::collections::{BTreeMap, BTreeSet};

use egui::{Frame, Id, RichText, Ui};

use super::theme;
use crate::plugins::repositories::{self, CatalogReleaseSnapshot, InstallPlanPreview, RepositorySnapshot};

#[derive(Clone, Copy)]
pub(crate) struct Actions {
  pub add: fn(String) -> Result<(), String>,
  pub remove: fn(String) -> Result<(), String>,
  pub sync: fn() -> Result<(), String>,
  pub review: fn(String, String, String) -> Result<(), String>,
  pub confirm: fn(String) -> Result<(), String>,
  pub cancel: fn() -> Result<(), String>
}

pub(crate) fn production_actions() -> Actions {
  Actions {
    add: repositories::add,
    remove: repositories::remove,
    sync: repositories::sync,
    review: repositories::review_install,
    confirm: repositories::confirm_install,
    cancel: repositories::cancel_plan
  }
}

fn truncate(value: &str, limit: usize) -> String {
  let mut chars = value.chars();
  let result: String = chars.by_ref().take(limit).collect();
  if chars.next().is_some() { format!("{result}…") } else { result }
}

fn submit(context: &egui::Context, result: Result<(), String>) -> bool {
  let accepted = result.is_ok();
  context.data_mut(|data| data.insert_temp(Id::new("andromeda.repository-error"), result.err()));
  accepted
}

pub(crate) fn status(ui: &mut Ui, snapshot: &RepositorySnapshot) {
  if snapshot.busy {
    ui.horizontal(|ui| {
      ui.spinner();
      ui.label(RichText::new(truncate(&snapshot.status, 160)).color(theme::MUTED));
    });
  }
  if snapshot.restart_required {
    ui.colored_label(
      theme::WARNING,
      "Plugin versions changed. Restart the host to use the selected versions."
    );
  }
  let local_error = ui
    .ctx()
    .data(|data| data.get_temp::<Option<String>>(Id::new("andromeda.repository-error")))
    .flatten();
  if let Some(error) = local_error.as_ref().or(snapshot.error.as_ref()) {
    ui.add(egui::Label::new(RichText::new(truncate(error, 300)).color(theme::ERROR)).wrap())
      .on_hover_text(error);
  }
}

pub(crate) fn catalog(ui: &mut Ui, snapshot: &RepositorySnapshot, actions: Actions) {
  let search_id = Id::new("andromeda.catalog-search");
  let mut search = ui
    .ctx()
    .data(|data| data.get_temp::<String>(search_id).unwrap_or_default());
  let count = snapshot
    .catalog
    .iter()
    .map(|release| &release.id)
    .collect::<BTreeSet<_>>()
    .len();
  ui.horizontal(|ui| {
    ui.label(RichText::new(format!("{count} available plugins")).color(theme::MUTED));
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
      if ui.add_enabled(!snapshot.busy, egui::Button::new("Resync")).clicked() {
        submit(ui.ctx(), (actions.sync)());
      }
      ui.add(
        egui::TextEdit::singleline(&mut search)
          .id(search_id)
          .hint_text("Search names or games…")
          .desired_width(200.0_f32.min(ui.available_width()))
          .margin(egui::vec2(10.0, 6.0))
      );
    });
  });
  ui.ctx().data_mut(|data| data.insert_temp(search_id, search.clone()));
  ui.add_space(10.0);
  let query = search.trim().to_lowercase();
  let mut groups: BTreeMap<&str, Vec<&CatalogReleaseSnapshot>> = BTreeMap::new();
  for release in snapshot.catalog.iter() {
    groups.entry(&release.id).or_default().push(release);
  }
  groups.retain(|_, releases| {
    releases.iter().any(|release| {
      query.is_empty() ||
        [
          &release.id,
          release.name.as_deref().unwrap_or(""),
          &release.game_support
        ]
        .iter()
        .any(|value| value.to_lowercase().contains(&query))
    })
  });
  egui::ScrollArea::vertical()
    .id_salt("andromeda.remote-catalog")
    .auto_shrink([false, false])
    .show(ui, |ui| {
      if groups.is_empty() {
        ui.add_space(28.0);
        ui.vertical_centered(|ui| {
          let title = if snapshot.repositories.is_empty() {
            "No repositories configured"
          } else if query.is_empty() {
            "No plugins available"
          } else {
            "No catalog matches"
          };
          ui.label(RichText::new(title).font(theme::font(18.0, true)));
          ui.label(
            RichText::new("Add trusted sources in Settings → Repositories, or resync to try again.")
              .color(theme::MUTED)
          );
          if ui.button("Manage repositories").clicked() {
            super::main_window::show_repositories(ui.ctx());
          }
        });
      }
      for (id, mut releases) in groups {
        releases.sort_by(|left, right| parsed_version(right).cmp(&parsed_version(left)));
        let default = releases
          .iter()
          .find(|release| parsed_version(release).is_some_and(|version| version.pre.is_empty()))
          .copied()
          .unwrap_or(releases[0]);
        let key = Id::new(("catalog-version", id));
        let mut version = ui
          .ctx()
          .data(|data| data.get_temp::<String>(key).unwrap_or_else(|| default.version.clone()));
        if !releases.iter().any(|release| release.version == version) {
          version = default.version.clone();
        }
        let selected = snapshot.selections.iter().find(|selection| selection.id == id);
        let sources = releases
          .iter()
          .map(|release| &release.repository_url)
          .collect::<BTreeSet<_>>();
        let retained_source_conflict =
          selected.is_some_and(|selection| sources.iter().any(|source| source.as_str() != selection.repository_url));
        let conflict = sources.len() > 1 || retained_source_conflict;
        ui.push_id(id, |ui| {
          Frame::new()
            .fill(theme::CARD)
            .stroke(egui::Stroke::new(1.0, theme::BORDER))
            .corner_radius(theme::PANEL_RADIUS)
            .inner_margin(14)
            .show(ui, |ui| {
              let width = ui.available_width();
              ui.horizontal_top(|ui| {
                let release = releases
                  .iter()
                  .find(|release| release.version == version)
                  .copied()
                  .unwrap_or(default);
                ui.allocate_ui_with_layout(
                  egui::vec2((width - 164.0).max(1.0), 0.0),
                  egui::Layout::top_down(egui::Align::Min),
                  |ui| {
                    ui.set_width((width - 164.0).max(1.0));
                    ui.add(
                      egui::Label::new(
                        RichText::new(truncate(release.name.as_deref().unwrap_or(id), 120))
                          .font(theme::font(18.0, true))
                      )
                      .wrap()
                    );
                    ui.add(
                      egui::Label::new(
                        RichText::new(truncate(
                          release.description.as_deref().unwrap_or("No description."),
                          240
                        ))
                        .color(theme::MUTED)
                      )
                      .wrap()
                    );
                    ui.add(
                      egui::Label::new(
                        RichText::new(truncate(&release.game_support, 160))
                          .small()
                          .color(theme::BLUE)
                      )
                      .wrap()
                    );
                    ui.add(
                      egui::Label::new(
                        RichText::new(truncate(&release.repository_url, 100))
                          .small()
                          .color(theme::MUTED)
                      )
                      .wrap()
                    )
                    .on_hover_text(&release.repository_url);
                    if !release.dependencies.is_empty() {
                      let dependencies = release
                        .dependencies
                        .iter()
                        .map(|(id, requirement)| format!("{id} {requirement}"))
                        .collect::<Vec<_>>()
                        .join(", ");
                      ui.add(
                        egui::Label::new(
                          RichText::new(format!("Requires: {}", truncate(&dependencies, 200)))
                            .small()
                            .color(theme::MUTED)
                        )
                        .wrap()
                      );
                    }
                  }
                );
                ui.vertical(|ui| {
                  ui.set_width(148.0);
                  egui::ComboBox::from_id_salt(key)
                    .width(138.0)
                    .selected_text(format!("v{version}"))
                    .show_ui(ui, |ui| {
                      for release in &releases {
                        ui.selectable_value(&mut version, release.version.clone(), format!("v{}", release.version));
                      }
                    });
                  let release = releases
                    .iter()
                    .find(|release| release.version == version)
                    .copied()
                    .unwrap_or(default);
                  let same = selected.is_some_and(|selection| {
                    selection.version == version && selection.repository_url == release.repository_url
                  });
                  if let Some(selected) = selected {
                    ui.add(
                      egui::Label::new(
                        RichText::new(format!("Selected v{}", selected.version))
                          .small()
                          .color(theme::SUCCESS)
                      )
                      .wrap()
                    );
                    if selected.repository_url != release.repository_url {
                      ui.add(
                        egui::Label::new(
                          RichText::new("Installed from another repository")
                            .small()
                            .color(theme::WARNING)
                        )
                        .wrap()
                      )
                      .on_hover_text(&selected.repository_url);
                    }
                  }
                  let label = if same {
                    "Selected"
                  } else if selected.is_some() {
                    "Review update"
                  } else {
                    "Review install"
                  };
                  if ui
                    .add_enabled(
                      !snapshot.busy && !conflict && !same,
                      egui::Button::new(label).fill(theme::ACCENT_FILL)
                    )
                    .clicked()
                  {
                    submit(
                      ui.ctx(),
                      (actions.review)(
                        release.repository_url.clone(),
                        release.id.clone(),
                        release.version.clone()
                      )
                    );
                  }
                  if conflict {
                    ui.colored_label(theme::WARNING, "Source conflict");
                  }
                });
              });
            });
        });
        ui.ctx().data_mut(|data| data.insert_temp(key, version));
        ui.add_space(8.0);
      }
    });
  if let Some(plan) = &snapshot.plan {
    review_modal(ui, snapshot, plan, actions);
  }
}

fn parsed_version(release: &CatalogReleaseSnapshot) -> Option<semver::Version> {
  semver::Version::parse(&release.version).ok()
}

fn review_modal(ui: &mut Ui, snapshot: &RepositorySnapshot, plan: &InstallPlanPreview, actions: Actions) {
  crate::ui::input::claim_keyboard();
  let response = egui::Modal::new(Id::new("andromeda.install-review")).show(ui.ctx(), |ui| {
    theme::style(ui);
    ui.set_width((ui.ctx().screen_rect().width() - 64.0).clamp(240.0, 540.0));
    ui.label(RichText::new("Review installation").font(theme::font(22.0, true)));
    ui.add(
      egui::Label::new(RichText::new(format!("{} · v{}", plan.root.id, plan.root.version)).color(theme::ACCENT)).wrap()
    );
    ui.label("These packages contain native code. Install only from sources you trust.");
    let has_new_install = plan.changed.iter().any(|item| item.from_version.is_none());
    let has_update = plan.changed.iter().any(|item| item.from_version.is_some());
    let activation_note = match (has_new_install, has_update) {
      (true, true) => "Andromeda attempts to stage new packages for activation in this session after confirmation. Updates may hot-update when eligible; otherwise a restart is required. New packages are not Active until runtime inventory reports Loaded.",
      (true, false) => "Andromeda attempts to stage new packages for activation in this session after confirmation. They are not Active until runtime inventory reports Loaded; if staging is not eligible, a restart may be required.",
      (false, true) => "Updates may hot-update when eligible; otherwise a restart is required. Active status appears only after runtime inventory reports Loaded.",
      (false, false) => "Nothing will be activated until runtime inventory reports Loaded."
    };
    ui.label(RichText::new(activation_note).color(theme::MUTED));
    status(ui, snapshot);
    ui.separator();
    egui::ScrollArea::vertical()
      .id_salt("andromeda.plan-changes")
      .max_height(240.0)
      .show(ui, |ui| {
        for item in &plan.changed {
          let version = item
            .from_version
            .as_deref()
            .map(|old| format!("{old} → {}", item.version))
            .unwrap_or_else(|| item.version.clone());
          ui.add(egui::Label::new(RichText::new(format!("{}  {version}", item.id)).strong()).wrap());
          ui.add(
            egui::Label::new(
              RichText::new(truncate(&item.repository_url, 180))
                .small()
                .color(theme::MUTED)
            )
            .wrap()
          )
          .on_hover_text(&item.repository_url);
        }
      });
    if plan
      .changed
      .iter()
      .any(|item| item.repository_url.starts_with("http://"))
    {
      ui.colored_label(
        theme::WARNING,
        "Unencrypted HTTP: package metadata is not authenticated."
      );
    }
    let mut submitted = false;
    ui.horizontal(|ui| {
      if ui
        .add_enabled(
          !snapshot.busy && !plan.changed.is_empty(),
          egui::Button::new("Confirm install").fill(theme::ACCENT_FILL)
        )
        .clicked()
      {
        submitted = submit(ui.ctx(), (actions.confirm)(plan.token.clone()));
      }
      if ui.add_enabled(!snapshot.busy, egui::Button::new("Cancel")).clicked() {
        submitted = submit(ui.ctx(), (actions.cancel)());
      }
    });
    submitted
  });
  crate::ui::input::record_interactive_rect(response.backdrop_response.rect);
  crate::ui::input::record_interactive_rect(response.response.rect);
  if !snapshot.busy && !response.inner && response.should_close() {
    submit(ui.ctx(), (actions.cancel)());
  }
}

pub(crate) fn repositories(ui: &mut Ui, snapshot: &RepositorySnapshot, actions: Actions) {
  ui.label(RichText::new("Repositories").font(theme::font(22.0, true)));
  ui.add(
    egui::Label::new(
      RichText::new("Add the direct JSON URL of a source you trust. Adding it automatically resyncs metadata.")
        .color(theme::MUTED)
    )
    .wrap()
  );
  ui.colored_label(
    theme::WARNING,
    "Repositories can distribute native code that runs in the host process."
  );
  status(ui, snapshot);
  let key = Id::new("andromeda.repo-url");
  let mut url = ui.ctx().data(|data| data.get_temp::<String>(key).unwrap_or_default());
  ui.add(
    egui::TextEdit::singleline(&mut url)
      .id(key)
      .hint_text("https://example.org/repo.json")
      .desired_width(ui.available_width())
      .margin(egui::vec2(8.0, 6.0))
  );
  ui.horizontal_wrapped(|ui| {
    if ui
      .add_enabled(
        !snapshot.busy && !url.trim().is_empty(),
        egui::Button::new("Add repository").fill(theme::ACCENT_FILL)
      )
      .clicked() &&
      submit(ui.ctx(), (actions.add)(url.trim().to_owned()))
    {
      url.clear();
    }
    if ui
      .add_enabled(!snapshot.busy, egui::Button::new("Resync all"))
      .clicked()
    {
      submit(ui.ctx(), (actions.sync)());
    }
  });
  if url.trim().starts_with("http://") || snapshot.repositories.iter().any(|source| source.http_warning) {
    ui.add(
      egui::Label::new(
        RichText::new("Unencrypted HTTP is not authenticated; repository metadata may be altered in transit.")
          .color(theme::WARNING)
      )
      .wrap()
    );
  }
  ui.ctx().data_mut(|data| data.insert_temp(key, url));
  for source in &snapshot.repositories {
    ui.add_space(8.0);
    Frame::new()
      .fill(theme::BUTTON)
      .inner_margin(10)
      .corner_radius(theme::PANEL_RADIUS)
      .show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.add(egui::Label::new(truncate(&source.url, 180)).wrap())
          .on_hover_text(&source.url);
        ui.horizontal_wrapped(|ui| {
          ui.label(RichText::new(format!("{} releases · {}", source.release_count, source.state)).color(theme::MUTED));
          if ui.add_enabled(!snapshot.busy, egui::Button::new("Remove")).clicked() {
            submit(ui.ctx(), (actions.remove)(source.url.clone()));
          }
        });
        if let Some(error) = &source.error {
          ui.add(egui::Label::new(RichText::new(truncate(error, 240)).color(theme::ERROR)).wrap());
        }
      });
  }
}
