//! Repository UI tests inject snapshots and record commands: no network or user configuration.

use super::*;
use crate::plugins::repositories::{
  CatalogReleaseSnapshot, InstallPlanPreview, PlannedRelease, RepositoryStatus, SelectedVersion
};
use egui::{Event, FullOutput, Id, Modifiers, PointerButton, Pos2, RawInput};
use std::{
  collections::BTreeMap,
  sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering}
  }
};

#[derive(Debug, PartialEq)]
enum Command {
  Add(String),
  Remove(String),
  Sync,
  Review(String, String, String),
  Confirm(String),
  Cancel
}

static COMMANDS: Mutex<Vec<Command>> = Mutex::new(Vec::new());
static REJECT_ADD: AtomicBool = AtomicBool::new(false);

fn add(url: String) -> Result<(), String> {
  if REJECT_ADD.load(Ordering::Relaxed) {
    return Err("Invalid repository URL".into());
  }
  COMMANDS.lock().unwrap().push(Command::Add(url));
  Ok(())
}
fn remove(url: String) -> Result<(), String> {
  COMMANDS.lock().unwrap().push(Command::Remove(url));
  Ok(())
}
fn sync() -> Result<(), String> {
  COMMANDS.lock().unwrap().push(Command::Sync);
  Ok(())
}
fn review(url: String, id: String, version: String) -> Result<(), String> {
  COMMANDS.lock().unwrap().push(Command::Review(url, id, version));
  Ok(())
}
fn confirm(token: String) -> Result<(), String> {
  COMMANDS.lock().unwrap().push(Command::Confirm(token));
  Ok(())
}
fn cancel() -> Result<(), String> {
  COMMANDS.lock().unwrap().push(Command::Cancel);
  Ok(())
}
fn actions() -> repository_view::Actions {
  repository_view::Actions {
    add,
    remove,
    sync,
    review,
    confirm,
    cancel
  }
}
fn commands() -> Vec<Command> {
  std::mem::take(&mut *COMMANDS.lock().unwrap())
}

fn context() -> Context {
  COMMANDS.lock().unwrap().clear();
  REJECT_ADD.store(false, Ordering::Relaxed);
  let context = Context::default();
  theme::install_fonts(&context);
  context.style_mut(|style| style.animation_time = 0.0);
  context.options_mut(|options| options.max_passes = std::num::NonZeroUsize::new(1).unwrap());
  context
}

pub(super) fn snapshot() -> crate::RepositorySnapshot {
  let release = CatalogReleaseSnapshot {
    id: "com.example.overlay".into(),
    version: "1.2.0".into(),
    name: Some("Catalog overlay".into()),
    description: Some("A useful overlay with a small dependency and a clear source.".into()),
    game_support: "Final Fantasy XIV".into(),
    repository_url: "https://example.org/repo.json".into(),
    download_url: "https://example.org/overlay.zip".into(),
    sha256: "a".repeat(64),
    dependencies: BTreeMap::from([("com.example.core".into(), "^2.0.0".into())])
  };
  let mut old = release.clone();
  old.version = "1.0.0".into();
  crate::RepositorySnapshot {
    catalog: Arc::new(vec![old, release]),
    repositories: vec![RepositoryStatus {
      url: "https://example.org/repo.json".into(),
      state: "ok".into(),
      release_count: 2,
      error: None,
      http_warning: false
    }],
    ..Default::default()
  }
}

pub(super) fn with_plan() -> crate::RepositorySnapshot {
  let mut snapshot = snapshot();
  let root = PlannedRelease {
    id: "com.example.overlay".into(),
    version: "1.2.0".into(),
    repository_url: snapshot.repositories[0].url.clone(),
    from_version: Some("1.0.0".into())
  };
  let dependency = PlannedRelease {
    id: "com.example.core".into(),
    version: "2.0.0".into(),
    repository_url: "https://core.example.org/repo.json".into(),
    from_version: None
  };
  snapshot.plan = Some(InstallPlanPreview {
    token: "exact-reviewed-token".into(),
    id: root.id.clone(),
    version: root.version.clone(),
    root: root.clone(),
    dependencies: vec![dependency.clone()],
    changed: vec![dependency, root],
    generation: 7
  });
  snapshot
}

pub(super) fn plugins() -> Vec<crate::plugins::PluginView> {
  vec![crate::plugins::PluginView {
    id: "com.example.overlay".into(),
    version: Some("1.0.0".into()),
    repository_url: Some("https://example.org/repo.json".into()),
    name: "Running overlay".into(),
    description: Some("Installed local plugin".into()),
    logo: None,
    game_support: "Final Fantasy XIV".into(),
    state: crate::plugins::PluginState::Loaded,
    detail: None,
    resident: true,
    has_main_ui: true,
    has_config_ui: true
  }]
}

fn settings() -> crate::settings::SettingsSnapshot {
  crate::settings::SettingsSnapshot {
    applied: crate::settings::defaults(),
    save_state: crate::settings::SaveState::Ready,
    config_path: Some("fixture/config.json".into()),
    build_info: "UI test build".into(),
    cursor_status: "available".into()
  }
}
fn apply(_: crate::settings::SettingsDraft) -> Result<(), String> {
  Ok(())
}

pub(super) fn frame(
  context: &Context,
  snapshot: &crate::RepositorySnapshot,
  events: Vec<Event>,
  size: Vec2
) -> FullOutput {
  test_observer::clear();
  let input = RawInput {
    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
    events,
    ..Default::default()
  };
  context.run(input, |context| {
    draw_with_snapshots(context, &plugins(), &settings(), apply, snapshot, actions(), None)
  })
}
fn settle(context: &Context, snapshot: &crate::RepositorySnapshot) -> FullOutput {
  let mut output = frame(context, snapshot, Vec::new(), Vec2::new(1400.0, 900.0));
  for _ in 0..3 {
    output = frame(context, snapshot, Vec::new(), Vec2::new(1400.0, 900.0));
  }
  output
}
fn texts(output: &FullOutput) -> Vec<(String, Rect)> {
  fn collect(shape: &egui::Shape, result: &mut Vec<(String, Rect)>) {
    match shape {
      egui::Shape::Text(text) => result.push((
        text.galley.text().to_owned(),
        Rect::from_min_size(text.pos, text.galley.size())
      )),
      egui::Shape::Vec(shapes) => {
        for shape in shapes {
          collect(shape, result);
        }
      }
      _ => {}
    }
  }
  let mut result = Vec::new();
  for shape in &output.shapes {
    collect(&shape.shape, &mut result);
  }
  result
}
fn position(output: &FullOutput, label: &str) -> Pos2 {
  texts(output)
    .into_iter()
    .find(|(text, _)| text == label)
    .unwrap_or_else(|| {
      panic!(
        "missing {label:?}; text={:?}",
        texts(output).iter().map(|(text, _)| text).collect::<Vec<_>>()
      )
    })
    .1
    .center()
}
fn has(output: &FullOutput, text: &str) -> bool {
  texts(output).iter().any(|(label, _)| label.contains(text))
}
fn click(context: &Context, snapshot: &crate::RepositorySnapshot, output: &FullOutput, label: &str) {
  click_at_size(context, snapshot, output, label, Vec2::new(1400.0, 900.0));
}
fn click_at_size(
  context: &Context,
  snapshot: &crate::RepositorySnapshot,
  output: &FullOutput,
  label: &str,
  size: Vec2
) {
  let pos = position(output, label);
  frame(context, snapshot, vec![Event::PointerMoved(pos)], size);
  for pressed in [true, false] {
    frame(
      context,
      snapshot,
      vec![
        Event::PointerMoved(pos),
        Event::PointerButton {
          pos,
          button: PointerButton::Primary,
          pressed,
          modifiers: Modifiers::default()
        },
      ],
      size
    );
  }
}

#[test]
fn discovery_error_is_a_banner_without_an_installed_plugin_or_controls() {
  let _guard = control::test_lock();
  let context = context();
  let error = "Plugin discovery failed: active selection JSON is invalid";
  let render = || {
    context.run(
      RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1400.0, 900.0))),
        ..Default::default()
      },
      |context| {
        draw_with_snapshots(
          context,
          &[],
          &settings(),
          apply,
          &crate::RepositorySnapshot::default(),
          actions(),
          Some(error)
        )
      }
    )
  };
  test_observer::clear();
  let _ = render();
  let output = render();
  assert!(has(&output, error));
  assert!(
    test_observer::capture()
      .plugin_filters
      .iter()
      .all(|(_, count, _, _)| *count == 0)
  );
  assert!(!has(&output, "Managed plugin selection"));
  let observed = test_observer::capture();
  assert!(observed.visible_row_ids.is_empty());
  assert!(observed.plugin_controls.is_empty());
}

#[test]
fn installed_and_catalog_are_distinct_and_review_never_confirms_implicitly() {
  let _guard = control::test_lock();
  let context = context();
  let snapshot = snapshot();
  let installed = settle(&context, &snapshot);
  assert!(has(&installed, "Running overlay"));
  assert!(!has(&installed, "v1.0.0"));
  click(&context, &snapshot, &installed, "Running overlay");
  let installed = settle(&context, &snapshot);
  assert!(has(&installed, "v1.0.0"));
  click(&context, &snapshot, &installed, "All Plugins");
  let catalog = settle(&context, &snapshot);
  assert!(has(&catalog, "Catalog overlay"));
  assert!(!has(&catalog, "Running overlay"));
  assert!(has(&catalog, "1 available plugins"));
  assert!(has(&catalog, "Final Fantasy XIV"));
  assert!(has(&catalog, "Requires: com.example.core ^2.0.0"));
  click(&context, &snapshot, &catalog, "Review install");
  assert_eq!(
    commands(),
    [Command::Review(
      "https://example.org/repo.json".into(),
      "com.example.overlay".into(),
      "1.2.0".into()
    )]
  );
  assert!(!has(&catalog, "Confirm install"));
}

#[test]
fn catalog_version_selection_and_source_conflicts_gate_review() {
  let _guard = control::test_lock();
  let context = context();
  let mut snapshot = snapshot();
  context.data_mut(|data| data.insert_temp(Id::new("andromeda.workspace"), 1usize));
  let catalog = settle(&context, &snapshot);
  click(&context, &snapshot, &catalog, "v1.2.0");
  let choices = settle(&context, &snapshot);
  click(&context, &snapshot, &choices, "v1.0.0");
  let older = settle(&context, &snapshot);
  click(&context, &snapshot, &older, "Review install");
  assert!(matches!(&commands()[..], [Command::Review(_, _, version)] if version == "1.0.0"));
  let mut conflict = snapshot.catalog[0].clone();
  conflict.repository_url = "https://other.example.org/repo.json".into();
  Arc::make_mut(&mut snapshot.catalog).push(conflict);
  let output = settle(&context, &snapshot);
  assert!(has(&output, "Source conflict"));
  click(&context, &snapshot, &output, "Review install");
  assert!(commands().is_empty());
}

#[test]
fn repository_add_errors_preserve_input_and_add_remove_resync_emit_commands() {
  let _guard = control::test_lock();
  let context = context();
  let snapshot = snapshot();
  show_repositories(&context);
  let key = Id::new("andromeda.repo-url");
  context.data_mut(|data| data.insert_temp(key, "not a URL".to_string()));
  REJECT_ADD.store(true, Ordering::Relaxed);
  let output = settle(&context, &snapshot);
  click(&context, &snapshot, &output, "Add repository");
  let error = settle(&context, &snapshot);
  assert!(has(&error, "Invalid repository URL"));
  assert_eq!(
    context.data(|data| data.get_temp::<String>(key)).as_deref(),
    Some("not a URL")
  );
  REJECT_ADD.store(false, Ordering::Relaxed);
  context.data_mut(|data| data.insert_temp(key, " http://localhost/repo.json ".to_string()));
  let output = settle(&context, &snapshot);
  assert!(has(&output, "Unencrypted HTTP"));
  click(&context, &snapshot, &output, "Add repository");
  assert_eq!(commands(), [Command::Add("http://localhost/repo.json".into())]);
  assert_eq!(context.data(|data| data.get_temp::<String>(key)).as_deref(), Some(""));
  let output = settle(&context, &snapshot);
  click(&context, &snapshot, &output, "Remove");
  assert_eq!(commands(), [Command::Remove(snapshot.repositories[0].url.clone())]);
  let output = settle(&context, &snapshot);
  click(&context, &snapshot, &output, "Resync all");
  assert_eq!(commands(), [Command::Sync]);
}

#[test]
fn confirmation_uses_exact_token_lists_each_change_once_and_busy_blocks_actions() {
  let _guard = control::test_lock();
  let context = context();
  let mut snapshot = with_plan();
  context.data_mut(|data| data.insert_temp(Id::new("andromeda.workspace"), 1usize));
  let output = settle(&context, &snapshot);
  assert_eq!(
    texts(&output)
      .iter()
      .filter(|(text, _)| text == "com.example.core  2.0.0")
      .count(),
    1
  );
  assert!(has(&output, "1.0.0 → 1.2.0"));
  assert!(has(
    &output,
    "attempts to stage new packages for activation in this session"
  ));
  assert!(has(&output, "restart is required"));
  click(&context, &snapshot, &output, "Confirm install");
  assert_eq!(commands(), [Command::Confirm("exact-reviewed-token".into())]);
  snapshot.busy = true;
  snapshot.status = "Downloading packages".into();
  let output = settle(&context, &snapshot);
  click(&context, &snapshot, &output, "Confirm install");
  click(&context, &snapshot, &output, "Cancel");
  assert!(commands().is_empty());
  snapshot.busy = false;
  let output = settle(&context, &snapshot);
  click(&context, &snapshot, &output, "Cancel");
  assert_eq!(commands(), [Command::Cancel]);
}

#[test]
fn narrow_views_keep_window_size_and_pending_version_is_not_current_version() {
  let _guard = control::test_lock();
  let context = context();
  let mut snapshot = snapshot();
  snapshot.selections.push(SelectedVersion {
    id: "com.example.overlay".into(),
    version: "1.2.0".into(),
    repository_url: snapshot.repositories[0].url.clone()
  });
  snapshot.restart_required = true;
  let size = Vec2::new(640.0, 800.0);
  for _ in 0..4 {
    frame(&context, &snapshot, vec![], size);
  }
  let installed = frame(&context, &snapshot, vec![], size);
  assert!(!has(&installed, "Installed local plugin"));
  assert_eq!(test_observer::capture().plugin_card_rects[0].height(), 80.0);
  click_at_size(&context, &snapshot, &installed, "Running overlay", size);
  let installed = frame(&context, &snapshot, vec![], size);
  assert!(has(&installed, "v1.0.0"));
  assert!(has(&installed, "Selected v1.2.0 · runtime status unchanged"));
  let observed = test_observer::capture();
  let card = observed.plugin_card_rects[0];
  let action_top = observed.plugin_controls[0].2.top();
  for (text, bounds) in texts(&installed) {
    if text == "Installed local plugin" || text.starts_with("v1.0.0") {
      assert!(
        card.contains_rect(bounds),
        "expanded text must fit the narrow card: {text}"
      );
      assert!(
        bounds.bottom() < action_top,
        "expanded text must clear the controls: {text}"
      );
    }
  }
  let baseline = test_observer::capture().window_rect.unwrap();
  for workspace in [1usize, 2, 0] {
    if workspace == 2 {
      show_repositories(&context);
    } else {
      context.data_mut(|data| data.insert_temp(Id::new("andromeda.workspace"), workspace));
    }
    for _ in 0..4 {
      frame(&context, &snapshot, vec![], size);
    }
    assert_eq!(test_observer::capture().window_rect, Some(baseline));
  }
}

#[test]
fn empty_catalog_navigates_to_repositories_and_busy_settings_block_commands() {
  let _guard = control::test_lock();
  let context = context();
  let empty = crate::RepositorySnapshot::default();
  context.data_mut(|data| data.insert_temp(Id::new("andromeda.workspace"), 1usize));
  let output = settle(&context, &empty);
  assert!(has(&output, "No repositories configured"));
  click(&context, &empty, &output, "Manage repositories");
  let settings = settle(&context, &empty);
  assert!(has(&settings, "Adding it automatically resyncs metadata."));

  let mut snapshot = snapshot();
  snapshot.busy = true;
  snapshot.status = "Synchronizing metadata".into();
  snapshot.repositories[0].error = Some("Source returned HTTP 503".into());
  context.data_mut(|data| {
    data.insert_temp(
      Id::new("andromeda.repo-url"),
      "https://new.example.org/repo.json".to_string()
    )
  });
  let output = settle(&context, &snapshot);
  assert!(has(&output, "Synchronizing metadata"));
  assert!(has(&output, "Source returned HTTP 503"));
  for label in ["Add repository", "Resync all", "Remove"] {
    click(&context, &snapshot, &output, label);
  }
  assert!(commands().is_empty());
}

#[test]
fn newly_installed_plugin_is_visible_but_never_claimed_running() {
  let _guard = control::test_lock();
  let context = context();
  let mut snapshot = snapshot();
  snapshot.selections.push(SelectedVersion {
    id: "com.example.new-plugin".into(),
    version: "1.0.0".into(),
    repository_url: snapshot.repositories[0].url.clone()
  });
  snapshot.restart_required = true;
  let output = settle(&context, &snapshot);
  let filters = test_observer::capture().plugin_filters;
  assert!(filters.iter().any(|(label, count, _, _)| label == "All" && *count == 2));
  assert!(
    filters
      .iter()
      .any(|(label, count, _, _)| label == "Enabled" && *count == 1)
  );
  assert!(has(&output, "New Plugin"));
  assert!(has(&output, "Unloaded"));
  let pending = pending_installations(&plugins(), &snapshot);
  assert_eq!(pending.len(), 1);
  assert!(!pending[0].resident);
  assert!(!pending[0].state.is_loaded());
  assert!(!pending[0].has_main_ui);
  assert!(!pending[0].has_config_ui);

  snapshot.restart_required = false;
  let queued = pending_installations(&plugins(), &snapshot);
  assert_eq!(queued[0].state, crate::plugins::PluginState::Unloaded);
  assert!(
    queued[0]
      .detail
      .as_deref()
      .is_some_and(|detail| detail.contains("has not reported"))
  );
}

#[test]
fn absent_selection_does_not_inherit_unrelated_repository_lifecycle_state() {
  let _guard = control::test_lock();
  let mut snapshot = snapshot();
  snapshot.selections.push(SelectedVersion {
    id: "com.example.unrelated-new-plugin".into(),
    version: "1.0.0".into(),
    repository_url: snapshot.repositories[0].url.clone()
  });
  snapshot.restart_required = true;
  snapshot.error = Some("A previous update failed".into());

  let pending = pending_installations(&plugins(), &snapshot);
  assert_eq!(pending.len(), 1);
  assert_eq!(pending[0].state, crate::plugins::PluginState::Unloaded);
  assert!(
    pending[0]
      .detail
      .as_deref()
      .is_some_and(|detail| detail.contains("has not reported"))
  );
  assert!(!pending[0].detail.as_deref().unwrap().contains("restart"));
  assert!(!pending[0].detail.as_deref().unwrap().contains("failed"));
}

#[test]
fn attention_filter_includes_pending_updates_without_changing_running_state() {
  let _guard = control::test_lock();
  let context = context();
  let mut snapshot = snapshot();
  snapshot.selections.push(SelectedVersion {
    id: "com.example.overlay".into(),
    version: "1.2.0".into(),
    repository_url: snapshot.repositories[0].url.clone()
  });
  snapshot.restart_required = true;
  let installed = settle(&context, &snapshot);
  click(&context, &snapshot, &installed, "Needs attention");
  let attention = settle(&context, &snapshot);
  assert!(has(&attention, "Running overlay"));
  click(&context, &snapshot, &attention, "Running overlay");
  let attention = settle(&context, &snapshot);
  assert!(has(&attention, "v1.0.0"));
  assert!(has(&attention, "Selected v1.2.0 · runtime status unchanged"));
  assert!(
    test_observer::capture()
      .plugin_filters
      .iter()
      .any(|(label, count, _, _)| label == "Enabled" && *count == 1)
  );
  assert!(!has(&attention, "All clear"));
  assert!(!has(
    &attention,
    "No plugin errors, pending updates, or required restarts"
  ));
  let observation = test_observer::capture();
  assert_eq!(observation.visible_row_ids, ["com.example.overlay"]);
  for action in ["open", "settings"] {
    assert!(
      observation
        .plugin_controls
        .iter()
        .any(|(id, kind, _)| id == "com.example.overlay" && kind == action)
    );
  }
  assert!(pending_installations(&plugins(), &snapshot).is_empty());
  assert_eq!(plugins()[0].state, crate::plugins::PluginState::Loaded);

  // Search can hide this row, but must not turn a pending update into all-clear.
  context.data_mut(|data| data.insert_temp(Id::new("andromeda.plugin-search"), "no-match".to_string()));
  let searched = settle(&context, &snapshot);
  assert!(!has(&searched, "All clear"));
  assert!(has(&searched, "No plugins match your search."));
  context.data_mut(|data| data.insert_temp(Id::new("andromeda.plugin-search"), String::new()));
  snapshot.selections[0].version = "1.0.0".into();
  snapshot.restart_required = false;
  let clear = settle(&context, &snapshot);
  assert!(has(&clear, "All clear"));
  assert!(has(&clear, "No plugin errors, pending updates, or required restarts"));
}

#[test]
fn removed_repository_provenance_blocks_same_version_catalog_takeover() {
  let _guard = control::test_lock();
  let context = context();
  let mut snapshot = snapshot();
  let retained_source = snapshot.repositories[0].url.clone();
  snapshot.selections.push(SelectedVersion {
    id: "com.example.overlay".into(),
    version: "1.2.0".into(),
    repository_url: retained_source.clone()
  });
  // Source A was removed, but its installed package and provenance are retained.
  // Source B now claims the identical ID/version; no simultaneous sources exist.
  let replacement = "https://replacement.example.org/repo.json";
  snapshot.repositories[0].url = replacement.into();
  for release in Arc::make_mut(&mut snapshot.catalog) {
    release.repository_url = replacement.into();
  }
  context.data_mut(|data| data.insert_temp(Id::new("andromeda.workspace"), 1usize));
  let catalog = settle(&context, &snapshot);
  assert!(has(&catalog, "Source conflict"));
  assert!(has(&catalog, "Installed from another repository"));
  assert!(!has(&catalog, "Selected for next start"));
  click(&context, &snapshot, &catalog, "Review update");
  assert!(
    commands().is_empty(),
    "retained ownership must disable source switching"
  );
  assert_eq!(snapshot.selections[0].repository_url, retained_source);

  // Restoring the original source makes this exact selected release truthful.
  snapshot.repositories[0].url = retained_source.clone();
  for release in Arc::make_mut(&mut snapshot.catalog) {
    release.repository_url = retained_source.clone();
  }
  let original = settle(&context, &snapshot);
  assert!(has(&original, "Selected"));
  assert!(!has(&original, "Source conflict"));
  assert!(!has(&original, "Installed from another repository"));

  // An additional conflicting source still blocks review, but must not claim
  // the currently displayed original release came from somewhere else.
  let mut additional = snapshot.catalog[1].clone();
  additional.repository_url = replacement.into();
  Arc::make_mut(&mut snapshot.catalog).push(additional);
  let ambiguous = settle(&context, &snapshot);
  assert!(has(&ambiguous, "Source conflict"));
  assert!(!has(&ambiguous, "Installed from another repository"));
  click(&context, &snapshot, &ambiguous, "Selected");
  assert!(commands().is_empty());
}
