use std::{
  collections::{HashMap, HashSet},
  fs,
  path::{Path, PathBuf},
  thread
};

#[cfg(test)]
use std::sync::atomic::{AtomicU64, Ordering};

use crate::plugins::packages::{PackageStore, manifest::validate_id};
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
  if !manager.disable_requests.iter().any(|requested| requested == id) {
    manager.disable_requests.push_back(id.to_string());
  }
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
      .any(|(requested, pending)| requested == id && *pending == action)
  {
    manager.ui_requests.push_back((id.to_string(), action));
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
  for (candidate, key, binary) in loadable {
    let manifest = candidate.manifest.clone();
    #[cfg(test)]
    NATIVE_LOAD_ATTEMPTS.fetch_add(1, Ordering::Relaxed);
    let module = match unsafe { load_module(&binary) } {
      Ok(module) => module,
      Err(error) => {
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
        let reason = format!("lifecycle session binding failed: status {status}");
        update_inventory(&key, PluginState::Failed, Some(reason.clone()), Some(true));
        mark_blocked(&manifest.id, reason);
        continue;
      }
    };
    pending.push(LoadedCandidate {
      version: manifest.version.clone(),
      dependencies: manifest.dependencies.clone(),
      manifest,
      module,
      session,
      inventory_key: key
    });
  }
  if !pending.is_empty() {
    lock_manager().pending.extend(pending);
  }
}

pub(super) fn discover_manifests(root: &Path) -> (Vec<ManifestInput>, HashSet<String>) {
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
      let key = format!("managed-selection:{}", root.display());
      add_inventory(
        key,
        discovery_view(
          root,
          "managed-selection".into(),
          "Managed plugin selection".into(),
          PluginState::Failed,
          Some(error.clone())
        )
      );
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
