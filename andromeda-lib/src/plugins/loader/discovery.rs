use std::{
  collections::{HashMap, HashSet},
  fs,
  path::{Path, PathBuf},
  thread
};

#[cfg(test)]
use std::sync::atomic::{AtomicU64, Ordering};

use crate::plugins::packages::{manifest::validate_id, PackageStore};
use andromeda_abi::ABI_MAJOR;

use super::super::inventory::{PluginState, PluginView};
use super::{
  catalog::*,
  model::*,
  native_loader::{load_module, validate_pe_amd64},
  session::*
};

const INVALID_ACTIVE_SELECTION: &str = "\0invalid-active-selection";

#[cfg(test)]
pub(super) static NATIVE_LOAD_ATTEMPTS: AtomicU64 = AtomicU64::new(0);

pub fn stage_directory(path: PathBuf) {
  if LOADER_STARTED.set(()).is_err() {
    log_message("loader worker already staged; ignoring duplicate directory request");
    return;
  }
  if let Err(error) = thread::Builder::new()
    .name("andromeda-plugin-loader".to_string())
    .spawn(move || load_worker(path))
  {
    log_message(format!("cannot start plugin loader worker: {error}"));
  }
}

pub fn request_disable(id: &str) {
  let mut manager = lock_manager();
  // During a replacement there is no valid command generation for this ID.
  // Refuse the command rather than allowing a stale pre-stop request to land
  // on the fresh session.
  if manager.hot_updates.contains_key(id) {
    return;
  }
  if !manager.disable_requests.iter().any(|requested| requested == id) {
    manager.disable_requests.push_back(id.to_string());
  }
}

/// Queue an enable only for a record which was cooperatively disabled.  In
/// particular, quarantined and restart-required records are not converted into
/// an apparently healthy state by a stale UI request.
pub fn request_enable(id: &str) {
  let mut manager = lock_manager();
  let eligible = manager.plugins.get(id).is_some_and(enable_eligible);
  if eligible && !manager.enable_requests.iter().any(|requested| requested == id) {
    manager.enable_requests.push_back(id.to_string());
  }
}

/// Read-only enable eligibility for UI presentation.  This intentionally does
/// not enqueue work or mutate lifecycle state.
pub fn can_enable(id: &str) -> bool {
  let manager = lock_manager();
  manager.plugins.get(id).is_some_and(enable_eligible)
}

pub(super) fn enable_eligible(record: &PluginRecord) -> bool {
  record.lifecycle == Lifecycle::Disabled &&
    !record.restart_required &&
    matches!(
      record.enable_eligibility,
      EnableEligibility::NeverStarted | EnableEligibility::Stopped
    ) &&
    record.session.session_quiescent()
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StageInstalledOutcome {
  Queued,
  RestartRequired,
  Failed
}

/// Stage newly selected packages and enqueue only conservatively authorized
/// resident replacements.  Native loading for a replacement is deferred until
/// the render owner has completed the old session's stop and quiescence gate.
pub fn stage_installed_outcome(plugin_root: PathBuf, ids: Vec<String>) -> StageInstalledOutcome {
  let wanted = ids.into_iter().collect::<HashSet<_>>();
  if wanted.is_empty() {
    return StageInstalledOutcome::Failed;
  }
  let selected = match PackageStore::new(&plugin_root).discover_active_manifests() {
    Ok(selected) => selected,
    Err(error) => {
      log_message(format!("targeted plugin staging failed: {error}"));
      return StageInstalledOutcome::Failed;
    }
  };
  let mut restart_required = false;
  let mut queued = false;
  let mut staged_new = false;
  let selected = dependency_order(
    selected
      .into_iter()
      .filter(|selected| wanted.contains(&selected.id))
      .collect()
  );
  for selected in selected {
    let manifest_path = selected.manifest_path.clone();
    let Some(root) = manifest_path.parent() else {
      log_message(format!("selected plugin {} has no manifest parent", selected.id));
      continue;
    };
    let binary = match resolve_binary(root, &selected.manifest.binary) {
      Ok(binary) => binary,
      Err(error) => {
        let key = inventory_key(&manifest_path);
        update_inventory(&key, path_error_state(&error), Some(error.clone()), Some(false));
        mark_blocked(&selected.id, error);
        continue;
      }
    };
    let source = ActivationSource {
      manifest: selected.manifest.clone(),
      manifest_path: manifest_path.clone(),
      binary_path: binary.clone(),
      managed: true
    };
    if !selected_source_current(&plugin_root, &source) {
      restart_required = true;
      continue;
    }
    // Reserve the identity while native loading and session binding happen.
    // The manager lock must not be held across LoadLibrary, but the reservation
    // closes the check/load/publish race with the normal discovery worker and
    // with another package-publication callback.
    let admission = {
      let mut manager = lock_manager();
      if manager.hot_updates.contains_key(&selected.id) {
        if manager
          .hot_updates
          .get(&selected.id)
          .is_some_and(|transition| !same_exact_source(&transition.request.source, &source))
        {
          if let Some(transition) = manager.hot_updates.get_mut(&selected.id) {
            transition.selection_invalid = true;
          }
        }
        1u8
      } else if let Some(in_flight) = manager.staging_ids.get(&selected.id) {
        if same_activation_source(in_flight, &source) {
          2u8
        } else {
          3u8
        }
      } else if manager.plugins.contains_key(&selected.id) ||
        manager
          .pending
          .iter()
          .any(|candidate| candidate.manifest.id == selected.id)
      {
        1u8
      } else if manager.activation_sources.contains_key(&selected.id) {
        // A checked-out render callback temporarily removes the authoritative
        // record. Its activation source remains a persistent identity fence;
        // never LoadLibrary a second generation until the record is visible.
        4u8
      } else {
        manager.staging_ids.insert(selected.id.clone(), source.clone());
        0u8
      }
    };
    if admission == 2 {
      continue;
    }
    if admission == 3 {
      // A different artifact is already being loaded by the normal discovery
      // worker. It cannot be swapped into the live process; report the same
      // restart-only outcome rather than racing a second native load.
      restart_required = true;
      continue;
    }
    if admission == 4 {
      restart_required = true;
      continue;
    }
    if admission == 1 {
      let same = lock_manager()
        .activation_sources
        .get(&selected.id)
        .is_some_and(|old| same_activation_source(old, &source));
      if !same {
        match queue_hot_update(&selected.id, source.clone(), plugin_root.clone()) {
          HotUpdateAdmission::Queued => queued = true,
          HotUpdateAdmission::RestartRequired => restart_required = true,
          HotUpdateAdmission::Failed => return StageInstalledOutcome::Failed
        }
      }
      continue;
    }

    let key = inventory_key(&manifest_path);
    let display_name = selected
      .manifest
      .name
      .clone()
      .filter(|name| !name.is_empty())
      .unwrap_or_else(|| selected.id.clone());
    let mut view = discovery_view(
      &manifest_path,
      selected.id.clone(),
      display_name,
      PluginState::Discovered,
      None
    );
    view.description = selected.manifest.description.clone();
    view.logo = super::presentation::load_logo(root, selected.manifest.logo.as_deref());
    view.game_support = super::presentation::game_support(&selected.manifest);
    view.version = selected.manifest.version.as_ref().map(ToString::to_string);
    view.repository_url = Some(selected.repository_url.clone());
    add_inventory(key.clone(), view);
    update_inventory(&key, PluginState::Loading, None, None);
    let module = match unsafe { load_module(&binary) } {
      Ok(module) => module,
      Err(error) => {
        release_stage_reservation(&selected.id);
        update_inventory(
          &key,
          if error.incompatible {
            PluginState::Incompatible
          } else {
            PluginState::Failed
          },
          Some(error.detail.clone()),
          Some(error.resident)
        );
        mark_blocked(&selected.id, error.detail);
        continue;
      }
    };
    if !selected_source_current(&plugin_root, &source) {
      release_stage_reservation(&selected.id);
      restart_required = true;
      continue;
    }
    let session = match create_plugin_session(&selected.manifest, manifest_path.clone(), binary.clone()) {
      Ok(session) => session,
      Err(status) => {
        release_stage_reservation(&selected.id);
        let reason = format!("lifecycle session binding failed: status {status}");
        update_inventory(&key, PluginState::Failed, Some(reason.clone()), Some(true));
        mark_blocked(&selected.id, reason);
        continue;
      }
    };
    lock_manager().activation_sources.insert(selected.id.clone(), source);
    lock_manager().pending.push_back(LoadedCandidate {
      version: selected.manifest.version.clone(),
      dependencies: selected.manifest.dependencies.clone(),
      manifest: selected.manifest,
      module,
      session,
      inventory_key: key
    });
    staged_new = true;
    release_stage_reservation(&selected.id);
  }
  if restart_required {
    StageInstalledOutcome::RestartRequired
  } else if queued || staged_new {
    StageInstalledOutcome::Queued
  } else {
    StageInstalledOutcome::Failed
  }
}

/// Compatibility facade for the package lane until it consumes the explicit
/// outcome.  `true` retains the historical meaning: a restart is required;
/// queued and failed transitions are both non-restart booleans and must be
/// observed through `stage_installed_outcome`.
pub fn stage_installed(plugin_root: PathBuf, ids: Vec<String>) -> bool {
  matches!(
    stage_installed_outcome(plugin_root, ids),
    StageInstalledOutcome::RestartRequired
  )
}

fn same_activation_source(left: &ActivationSource, right: &ActivationSource) -> bool {
  left.manifest_path == right.manifest_path &&
    left.binary_path == right.binary_path &&
    left.manifest.version == right.manifest.version
}

pub(super) fn same_exact_source(left: &ActivationSource, right: &ActivationSource) -> bool {
  left.manifest_path == right.manifest_path && left.binary_path == right.binary_path && left.manifest == right.manifest
}

/// Hot replacement is intentionally limited to audited single-DLL packages.
/// We do not attempt to prove PE import closure here: any additional DLL under
/// the selected package root is conservatively treated as a private companion
/// dependency and requires restart-based loading instead.
pub(super) fn has_companion_private_dll(source: &ActivationSource) -> bool {
  let Some(root) = source.manifest_path.parent() else {
    return true;
  };
  let Ok(primary) = source.binary_path.canonicalize() else {
    return true;
  };
  let mut pending = vec![root.to_path_buf()];
  while let Some(directory) = pending.pop() {
    let Ok(entries) = std::fs::read_dir(&directory) else {
      return true;
    };
    for entry in entries.flatten() {
      let path = entry.path();
      if path.is_dir() {
        pending.push(path);
      } else if path
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("dll")) &&
        path.canonicalize().ok().as_ref() != Some(&primary)
      {
        return true;
      }
    }
  }
  false
}

pub(super) enum HotUpdateAdmission {
  Queued,
  RestartRequired,
  Failed
}

fn manifest_hot_update(manifest: &PluginManifest) -> bool {
  manifest.hot_update
}

pub(super) fn has_active_or_pending_dependents(id: &str, manager: &Manager) -> bool {
  manager
    .plugins
    .values()
    .any(|record| record.lifecycle == Lifecycle::Active && record.dependencies.contains_key(id)) ||
    manager
      .pending
      .iter()
      .any(|candidate| candidate.dependencies.contains_key(id))
}

/// Compare the complete selected managed source with the current atomic
/// selection.  This is metadata/file validation only; it performs no network
/// work and prevents an old package publication from being activated after a
/// newer selection has won the package-store race.
pub(super) fn selected_source_current(root: &Path, expected: &ActivationSource) -> bool {
  let Ok(selected) = PackageStore::new(root).discover_active_manifests() else {
    return false;
  };
  let Some(current) = selected
    .into_iter()
    .find(|candidate| candidate.id == expected.manifest.id)
  else {
    return false;
  };
  let Some(current_root) = current.manifest_path.parent() else {
    return false;
  };
  let Ok(binary) = resolve_binary(current_root, &current.manifest.binary) else {
    return false;
  };
  current.manifest_path == expected.manifest_path &&
    binary == expected.binary_path &&
    current.manifest == expected.manifest
}

pub(super) fn queue_hot_update(id: &str, source: ActivationSource, selection_root: PathBuf) -> HotUpdateAdmission {
  let admission_guard = hot_update_admission().try_lock();
  if admission_guard.is_err() {
    let mut manager = lock_manager();
    if let Some(transition) = manager.hot_updates.get_mut(id) {
      transition.selection_invalid = true;
    }
    return HotUpdateAdmission::RestartRequired;
  }
  let _admission_guard = admission_guard.expect("hot update admission lock checked");
  let mut manager = lock_manager();
  let Some(old_source) = manager.activation_sources.get(id).cloned() else {
    return HotUpdateAdmission::RestartRequired;
  };
  let Some(record) = manager.plugins.get(id) else {
    return HotUpdateAdmission::RestartRequired;
  };
  let single_dll = !has_companion_private_dll(&old_source) && !has_companion_private_dll(&source);
  let authorized = old_source.managed &&
    source.managed &&
    manifest_hot_update(&old_source.manifest) &&
    manifest_hot_update(&source.manifest) &&
    old_source.manifest.version != source.manifest.version &&
    old_source.binary_path != source.binary_path &&
    single_dll &&
    record.lifecycle == Lifecycle::Active &&
    !record.session.is_revoked() &&
    !has_active_or_pending_dependents(id, &manager);
  if !authorized || manager.hot_updates.contains_key(id) || manager.staging_ids.contains_key(id) {
    let detail = if !single_dll {
      "selected package changed; hot replacement requires an audited single-DLL package; restart required"
    } else if old_source.managed &&
      source.managed &&
      manifest_hot_update(&old_source.manifest) &&
      manifest_hot_update(&source.manifest)
    {
      "selected package changed; hot replacement conditions were not met; restart required"
    } else {
      "selected package changed; restart required"
    };
    let inventory_key = record.inventory_key.clone();
    drop(manager);
    mark_restart_required(id, &inventory_key, detail.to_string());
    return HotUpdateAdmission::RestartRequired;
  }
  let inventory_key = record.inventory_key.clone();
  let old_session_id = record.session.id;
  // A command addressed to the old generation must not leak into the fresh
  // generation.  UI requests already carry the session ID; disable requests
  // are discarded here and requests made while fenced are ignored below.
  manager.disable_requests.retain(|requested| requested != id);
  manager.enable_requests.retain(|requested| requested != id);
  manager.ui_requests.retain(|(requested, _, _)| requested != id);
  manager.hot_updates.insert(
    id.to_string(),
    HotUpdateTransition {
      request: HotUpdateRequest {
        id: id.to_string(),
        source,
        inventory_key,
        old_session_id,
        selection_root
      },
      old: None,
      phase: HotUpdatePhase::StopPending,
      selection_invalid: false
    }
  );
  HotUpdateAdmission::Queued
}

pub(super) fn mark_restart_required(id: &str, inventory_key: &str, detail: String) {
  let changed = {
    let mut manager = lock_manager();
    if let Some(record) = manager.plugins.get_mut(id) {
      record.restart_required = true;
      record.detail = Some(detail.clone());
      Some((record.has_main_ui, record.has_config_ui, record.module._handle != 0))
    } else {
      None
    }
  };
  if let Some((has_main_ui, has_config_ui, resident)) = changed {
    update_inventory(
      inventory_key,
      PluginState::RestartRequired,
      Some(detail),
      Some(resident)
    );
    if let Some(view) = lock_manager().inventory.get_mut(inventory_key) {
      view.has_main_ui = has_main_ui;
      view.has_config_ui = has_config_ui;
    }
  }
}

fn release_stage_reservation(id: &str) {
  lock_manager().staging_ids.remove(id);
}

fn dependency_order(
  mut selected: Vec<crate::plugins::packages::ActiveManifest>
) -> Vec<crate::plugins::packages::ActiveManifest> {
  selected.sort_by(|left, right| left.id.cmp(&right.id));
  let mut ordered = Vec::with_capacity(selected.len());
  while !selected.is_empty() {
    let position = selected.iter().position(|candidate| {
      !candidate
        .manifest
        .dependencies
        .keys()
        .any(|dependency| selected.iter().any(|other| &other.id == dependency))
    });
    let Some(position) = position else {
      // Active selection validation rejects dependency cycles. Keep a stable
      // fallback for a concurrently edited/test-provided selection.
      ordered.append(&mut selected);
      break;
    };
    ordered.push(selected.remove(position));
  }
  ordered
}

fn request_ui_action(id: &str, action: UiAction) {
  let mut manager = lock_manager();
  let eligible = manager.plugins.get(id).is_some_and(|record| {
    record.lifecycle == Lifecycle::Active &&
      !record.session.is_revoked() &&
      match action {
        UiAction::Main => record.has_main_ui,
        UiAction::Config => record.has_config_ui
      }
  });
  if eligible &&
    !manager
      .ui_requests
      .iter()
      .any(|(requested, pending, _)| requested == id && *pending == action)
  {
    let session_id = manager.plugins.get(id).map_or(0, |record| record.session.id);
    manager.ui_requests.push_back((id.to_string(), action, session_id));
  }
}

pub fn request_open_main_ui(id: &str) {
  request_ui_action(id, UiAction::Main);
}
pub fn request_open_config_ui(id: &str) {
  request_ui_action(id, UiAction::Config);
}

pub(super) fn manifest_file_id(path: &Path) -> String {
  path
    .file_name()
    .map(|value| value.to_string_lossy().into_owned())
    .filter(|value| !value.is_empty())
    .unwrap_or_else(|| "unknown-plugin".to_string())
}

pub(super) fn inventory_key(path: &Path) -> String {
  format!("manifest:{}", path.to_string_lossy())
}

pub(super) fn discovery_view(
  _path: &Path,
  id: String,
  name: String,
  state: PluginState,
  detail: Option<String>
) -> PluginView {
  PluginView {
    id,
    version: None,
    repository_url: None,
    name,
    description: None,
    logo: None,
    game_support: "Game support unknown".into(),
    state,
    detail,
    resident: false,
    has_main_ui: false,
    has_config_ui: false
  }
}

pub(super) fn path_error_state(detail: &str) -> PluginState {
  if detail.contains("Windows AMD64 PE32+") {
    PluginState::Incompatible
  } else {
    PluginState::Failed
  }
}

pub(super) struct ManifestInput {
  pub(super) path: PathBuf,
  pub(super) root: PathBuf,
  pub(super) managed: bool,
  pub(super) repository_url: Option<String>,
  pub(super) manifest: Result<PluginManifest, String>
}

pub(super) struct PreparedManifest {
  pub(super) path: PathBuf,
  pub(super) root: PathBuf,
  pub(super) managed: bool,
  pub(super) repository_url: Option<String>,
  pub(super) manifest: PluginManifest
}

pub(super) fn load_worker(path: PathBuf) {
  let Ok(root) = path.canonicalize() else {
    log_message(format!("plugin directory does not exist: {}", path.display()));
    return;
  };
  let (mut inputs, managed_blocked_ids) = discover_manifests(&root);
  inputs.sort_by(|left, right| left.path.to_string_lossy().cmp(&right.path.to_string_lossy()));
  let mut parsed = Vec::new();
  for input in inputs {
    let key = inventory_key(&input.path);
    let fallback_id = manifest_file_id(&input.path);
    let manifest = match input.manifest {
      Ok(manifest) => manifest,
      Err(error) => {
        add_inventory(
          key,
          discovery_view(
            &input.path,
            fallback_id.clone(),
            fallback_id,
            PluginState::Failed,
            Some(error)
          )
        );
        continue;
      }
    };
    parsed.push(PreparedManifest {
      path: input.path,
      root: input.root,
      managed: input.managed,
      repository_url: input.repository_url,
      manifest
    });
  }

  // Complete identity, dependency, version and cycle checks happen before any
  // native module is loaded.  This keeps one discovery batch transactional.
  let preflight = preflight_manifests(&parsed);
  let mut loadable = Vec::new();
  for candidate in parsed {
    let manifest_path = candidate.path.clone();
    let manifest = candidate.manifest.clone();
    let key = inventory_key(&manifest_path);
    let fallback_id = manifest_file_id(&manifest_path);
    let display_id = if manifest.id.is_empty() {
      fallback_id.clone()
    } else {
      manifest.id.clone()
    };
    let display_name = manifest
      .name
      .clone()
      .filter(|name| !name.is_empty())
      .unwrap_or_else(|| display_id.clone());
    let logo = super::presentation::load_logo(&candidate.root, manifest.logo.as_deref());
    let game_support = super::presentation::game_support(&manifest);
    let manifest_view = |state, detail| {
      let mut view = discovery_view(&manifest_path, display_id.clone(), display_name.clone(), state, detail);
      view.description = manifest
        .description
        .clone()
        .filter(|description| !description.trim().is_empty());
      view.logo = logo.clone();
      view.game_support = game_support.clone();
      view.version = manifest.version.as_ref().map(ToString::to_string);
      view.repository_url = candidate.repository_url.clone();
      view
    };
    if manifest.id.is_empty() {
      add_inventory(
        key,
        manifest_view(PluginState::Failed, Some("manifest id is empty".to_string()))
      );
      continue;
    }
    if !candidate.managed && managed_blocked_ids.contains(INVALID_ACTIVE_SELECTION) {
      let reason = "managed selection is invalid; legacy discovery is disabled".to_string();
      add_inventory(key, manifest_view(PluginState::Failed, Some(reason.clone())));
      mark_blocked(&manifest.id, reason);
      continue;
    }
    if !candidate.managed && managed_blocked_ids.contains(&manifest.id) {
      let reason = format!(
        "managed selection for plugin {} failed; legacy duplicate is disabled",
        manifest.id
      );
      add_inventory(key, manifest_view(PluginState::Failed, Some(reason.clone())));
      mark_blocked(&manifest.id, reason);
      continue;
    }
    if let Some(reason) = preflight.blocked_paths.get(&manifest_path) {
      let state = if reason.contains("duplicate plugin id") {
        // Preserve the established inventory contract for ambiguous identity:
        // it is an incompatibility, not a transient DLL load failure.
        PluginState::Incompatible
      } else {
        PluginState::Failed
      };
      add_inventory(key, manifest_view(state, Some(reason.clone())));
      mark_blocked(&manifest.id, reason.clone());
      continue;
    }
    if manifest.abi_major != ABI_MAJOR {
      let reason = format!("unsupported ABI major: {}", manifest.abi_major);
      add_inventory(key, manifest_view(PluginState::Incompatible, Some(reason.clone())));
      mark_blocked(&manifest.id, reason);
      continue;
    }
    add_inventory(key.clone(), manifest_view(PluginState::Discovered, None));
    update_inventory(&key, PluginState::Loading, None, None);
    let binary = match resolve_binary(&candidate.root, &manifest.binary) {
      Ok(binary) => binary,
      Err(error) => {
        update_inventory(&key, path_error_state(&error), Some(error.clone()), Some(false));
        mark_blocked(&manifest.id, error);
        continue;
      }
    };
    loadable.push((candidate, key, binary));
  }

  // Native failures are independent, but successful candidates are published
  // to the render owner atomically rather than racing one another.
  let mut pending = Vec::new();
  let mut reserved_ids = Vec::new();
  for (candidate, key, binary) in loadable {
    let manifest = candidate.manifest.clone();
    let source = ActivationSource {
      manifest: manifest.clone(),
      manifest_path: candidate.path.clone(),
      binary_path: binary.clone(),
      managed: candidate.managed
    };
    let reserved = {
      let mut manager = lock_manager();
      if manager.staging_ids.contains_key(&manifest.id) ||
        manager.hot_updates.contains_key(&manifest.id) ||
        manager.activation_sources.contains_key(&manifest.id) ||
        manager.plugins.contains_key(&manifest.id) ||
        manager
          .pending
          .iter()
          .any(|candidate| candidate.manifest.id == manifest.id)
      {
        false
      } else {
        manager.staging_ids.insert(manifest.id.clone(), source.clone());
        true
      }
    };
    if !reserved {
      // A targeted publication (or another discovery worker) owns this
      // identity's check/load/publish reservation.
      continue;
    }
    #[cfg(test)]
    NATIVE_LOAD_ATTEMPTS.fetch_add(1, Ordering::Relaxed);
    let module = match unsafe { load_module(&binary) } {
      Ok(module) => module,
      Err(error) => {
        release_stage_reservation(&manifest.id);
        update_inventory(
          &key,
          if error.incompatible {
            PluginState::Incompatible
          } else {
            PluginState::Failed
          },
          Some(error.detail.clone()),
          Some(error.resident)
        );
        mark_blocked(&manifest.id, error.detail);
        continue;
      }
    };
    update_inventory(&key, PluginState::Loading, None, Some(true));
    let session = match create_plugin_session(&manifest, candidate.path.clone(), binary.clone()) {
      Ok(session) => session,
      Err(status) => {
        release_stage_reservation(&manifest.id);
        let reason = format!("lifecycle session binding failed: status {status}");
        update_inventory(&key, PluginState::Failed, Some(reason.clone()), Some(true));
        mark_blocked(&manifest.id, reason);
        continue;
      }
    };
    pending.push(LoadedCandidate {
      version: manifest.version.clone(),
      dependencies: manifest.dependencies.clone(),
      manifest: manifest.clone(),
      module,
      session,
      inventory_key: key
    });
    lock_manager().activation_sources.insert(manifest.id.clone(), source);
    reserved_ids.push(manifest.id);
  }
  if !pending.is_empty() {
    lock_manager().pending.extend(pending);
  }
  for id in reserved_ids {
    release_stage_reservation(&id);
  }
}

pub(super) fn discover_manifests(root: &Path) -> (Vec<ManifestInput>, HashSet<String>) {
  lock_manager().discovery_error = None;
  let mut inputs = Vec::new();
  let mut managed_blocked_ids = HashSet::new();
  let store = PackageStore::new(root);
  match store.discover_active_manifests() {
    Ok(selected) => {
      for selected in selected {
        let path = selected.manifest_path;
        inputs.push(ManifestInput {
          root: path.parent().unwrap_or(root).to_path_buf(),
          path,
          managed: true,
          repository_url: Some(selected.repository_url),
          manifest: Ok(selected.manifest)
        });
      }
    }
    Err(error) => {
      match store.load_active() {
        Ok(active) => managed_blocked_ids.extend(active.entries().keys().cloned()),
        Err(_) => {
          // load_active returns an empty map for an absent file. Every error
          // means identities are unknown, even if metadata access also failed.
          // Never turn an I/O error into permission to load a legacy duplicate.
          managed_blocked_ids.insert(INVALID_ACTIVE_SELECTION.to_string());
        }
      }
      lock_manager().discovery_error = Some(format!("Plugin discovery failed: {error}"));
      log_message(format!("managed plugin selection rejected: {error}"));
    }
  }
  let Ok(entries) = fs::read_dir(root) else {
    log_message(format!("cannot scan plugin directory {}", root.display()));
    return (inputs, managed_blocked_ids);
  };
  for entry in entries.filter_map(Result::ok) {
    let path = entry.path();
    if !path.is_file() ||
      path.file_name().is_some_and(|name| name == "active.json") ||
      !path
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("json"))
    {
      continue;
    }
    let canonical = match path.canonicalize() {
      Ok(path) => path,
      Err(error) => {
        inputs.push(ManifestInput {
          path,
          root: root.to_path_buf(),
          managed: false,
          repository_url: None,
          manifest: Err(format!("cannot canonicalize manifest: {error}"))
        });
        continue;
      }
    };
    let manifest = fs::read_to_string(&canonical)
      .map_err(|error| format!("cannot read manifest: {error}"))
      .and_then(|contents| {
        serde_json::from_str::<PluginManifest>(&contents).map_err(|error| format!("invalid manifest: {error}"))
      });
    inputs.push(ManifestInput {
      path: canonical,
      root: root.to_path_buf(),
      managed: false,
      repository_url: None,
      manifest
    });
  }
  (inputs, managed_blocked_ids)
}

#[derive(Default)]
pub(super) struct DiscoveryPreflight {
  pub(super) blocked_paths: HashMap<PathBuf, String>
}

pub(super) fn preflight_manifests(manifests: &[PreparedManifest]) -> DiscoveryPreflight {
  let mut blocked_paths = HashMap::new();
  let mut ids: HashMap<String, Vec<usize>> = HashMap::new();
  for (index, candidate) in manifests.iter().enumerate() {
    ids.entry(candidate.manifest.id.clone()).or_default().push(index);
    let validation = if candidate.managed {
      candidate.manifest.validate_managed()
    } else {
      candidate.manifest.validate_unmanaged().and_then(|()| {
        candidate
          .manifest
          .dependencies
          .keys()
          .try_for_each(|id| validate_id(id).map_err(|error| format!("dependency {id}: {error}")))
      })
    };
    if let Err(error) = validation {
      blocked_paths.insert(candidate.path.clone(), error);
    }
  }
  let mut unique = HashMap::new();
  for (id, indices) in ids {
    if indices.len() > 1 {
      for index in indices {
        blocked_paths.insert(manifests[index].path.clone(), format!("duplicate plugin id: {id}"));
      }
    } else {
      unique.insert(id, indices[0]);
    }
  }
  for (index, candidate) in manifests.iter().enumerate() {
    if blocked_paths.contains_key(&candidate.path) || !unique.values().any(|value| *value == index) {
      continue;
    }
    for (dependency, requirement) in &candidate.manifest.dependencies {
      let Some(dependency_index) = unique.get(dependency).copied() else {
        blocked_paths.insert(candidate.path.clone(), format!("missing dependency {dependency}"));
        continue;
      };
      if manifests[dependency_index]
        .manifest
        .version
        .as_ref()
        .is_none_or(|version| !requirement.matches(version))
      {
        blocked_paths.insert(
          candidate.path.clone(),
          format!("dependency {dependency} does not satisfy {requirement}")
        );
      }
    }
  }
  let mut visiting = HashSet::new();
  let mut visited = HashSet::new();
  let mut stack = Vec::new();
  let ids = unique.keys().cloned().collect::<Vec<_>>();
  let blocked_snapshot = blocked_paths.clone();
  for id in ids {
    detect_cycle(
      &id,
      manifests,
      &unique,
      &blocked_snapshot,
      &mut visiting,
      &mut visited,
      &mut stack,
      &mut blocked_paths
    );
  }
  DiscoveryPreflight { blocked_paths }
}

fn detect_cycle(
  id: &str,
  manifests: &[PreparedManifest],
  unique: &HashMap<String, usize>,
  blocked: &HashMap<PathBuf, String>,
  visiting: &mut HashSet<String>,
  visited: &mut HashSet<String>,
  stack: &mut Vec<String>,
  blocked_paths: &mut HashMap<PathBuf, String>
) {
  if visited.contains(id) {
    return;
  }
  if !visiting.insert(id.to_string()) {
    if let Some(start) = stack.iter().position(|old| old == id) {
      for cycle_id in &stack[start..] {
        if let Some(index) = unique.get(cycle_id) {
          blocked_paths.insert(
            manifests[*index].path.clone(),
            format!("dependency cycle involving {id}")
          );
        }
      }
    }
    return;
  }
  let index = unique[id];
  if blocked.contains_key(&manifests[index].path) {
    visiting.remove(id);
    visited.insert(id.to_string());
    return;
  }
  stack.push(id.to_string());
  for dependency in manifests[index].manifest.dependencies.keys() {
    if unique.contains_key(dependency) {
      detect_cycle(
        dependency,
        manifests,
        unique,
        blocked,
        visiting,
        visited,
        stack,
        blocked_paths
      );
    }
  }
  stack.pop();
  visiting.remove(id);
  visited.insert(id.to_string());
}

fn mark_blocked(id: &str, reason: String) {
  lock_manager().blocked_plugins.insert(id.to_string(), reason);
}

pub(super) fn resolve_binary(root: &Path, relative: &Path) -> Result<PathBuf, String> {
  if relative.is_absolute() {
    return Err("binary path must be relative".to_string());
  }
  let candidate = root.join(relative).canonicalize().map_err(|error| error.to_string())?;
  let root = root.canonicalize().map_err(|error| error.to_string())?;
  if !candidate.starts_with(&root) {
    return Err("binary escapes plugin directory".to_string());
  }
  validate_pe_amd64(&candidate)?;
  Ok(candidate)
}
