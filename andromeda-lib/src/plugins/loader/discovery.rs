use std::{
  collections::HashSet,
  fs,
  path::{Path, PathBuf},
  thread
};

use super::super::inventory::{PluginState, PluginView};
use super::{
  catalog::*,
  model::*,
  native_loader::{load_module, validate_pe_amd64},
  session::*
};
use andromeda_abi::ABI_MAJOR;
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
    name,
    state,
    detail,
    resident: false
  }
}

pub(super) fn path_error_state(detail: &str) -> PluginState {
  if detail.contains("Windows AMD64 PE32+") {
    PluginState::Incompatible
  } else {
    PluginState::Failed
  }
}

pub(super) fn load_worker(path: PathBuf) {
  let Ok(root) = path.canonicalize() else {
    log_message(format!("plugin directory does not exist: {}", path.display()));
    return;
  };
  let mut manifests = match fs::read_dir(&root) {
    Ok(entries) => entries
      .filter_map(Result::ok)
      .map(|entry| entry.path())
      .filter(|path| {
        path
          .extension()
          .is_some_and(|extension| extension.eq_ignore_ascii_case("json"))
      })
      .collect::<Vec<_>>(),
    Err(error) => {
      log_message(format!("cannot scan plugin directory {}: {error}", root.display()));
      return;
    }
  };
  manifests.sort_by(|left, right| left.to_string_lossy().cmp(&right.to_string_lossy()));
  let mut ids = HashSet::new();
  for manifest_path in manifests {
    let key = inventory_key(&manifest_path);
    let fallback_id = manifest_file_id(&manifest_path);
    let contents = match fs::read_to_string(&manifest_path) {
      Ok(contents) => contents,
      Err(error) => {
        add_inventory(
          key,
          discovery_view(
            &manifest_path,
            fallback_id.clone(),
            fallback_id,
            PluginState::Failed,
            Some(format!("cannot read manifest: {error}"))
          )
        );
        continue;
      }
    };
    let manifest = match serde_json::from_str::<PluginManifest>(&contents) {
      Ok(manifest) => manifest,
      Err(error) => {
        add_inventory(
          key,
          discovery_view(
            &manifest_path,
            fallback_id.clone(),
            fallback_id,
            PluginState::Failed,
            Some(format!("invalid manifest: {error}"))
          )
        );
        continue;
      }
    };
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
    if manifest.id.is_empty() {
      add_inventory(
        key,
        discovery_view(
          &manifest_path,
          display_id,
          display_name,
          PluginState::Failed,
          Some("manifest id is empty".to_string())
        )
      );
      continue;
    }
    if manifest.abi_major != ABI_MAJOR {
      add_inventory(
        key,
        discovery_view(
          &manifest_path,
          display_id,
          display_name,
          PluginState::Incompatible,
          Some(format!("unsupported ABI major: {}", manifest.abi_major))
        )
      );
      continue;
    }
    if !ids.insert(manifest.id.clone()) {
      let duplicate_id = format!("{}#duplicate-{}", manifest.id, fallback_id);
      add_inventory(
        key,
        discovery_view(
          &manifest_path,
          duplicate_id,
          display_name,
          PluginState::Incompatible,
          Some(format!("duplicate plugin id: {}", manifest.id))
        )
      );
      continue;
    }
    add_inventory(
      key.clone(),
      discovery_view(&manifest_path, display_id, display_name, PluginState::Discovered, None)
    );
    update_inventory(&key, PluginState::Loading, None, None);
    let binary = match resolve_binary(&root, &manifest.binary) {
      Ok(binary) => binary,
      Err(error) => {
        update_inventory(&key, path_error_state(&error), Some(error.clone()), Some(false));
        log_message(format!("plugin {} binary rejected: {error}", manifest.id));
        continue;
      }
    };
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
        log_message(format!("plugin {} failed to load: {}", manifest.id, error.detail));
        continue;
      }
    };
    update_inventory(&key, PluginState::Loading, None, Some(true));
    let session = match create_session() {
      Ok(session) => session,
      Err(status) => {
        update_inventory(
          &key,
          PluginState::Failed,
          Some(format!("lifecycle session binding failed: status {status}")),
          Some(true)
        );
        log_message(format!(
          "plugin {} retained resident after lifecycle session binding failure: status {status}",
          manifest.id
        ));
        continue;
      }
    };
    lock_manager().pending.push_back(LoadedCandidate {
      manifest,
      module,
      session,
      inventory_key: key
    });
  }
}

pub(super) fn resolve_binary(root: &Path, relative: &Path) -> Result<PathBuf, String> {
  if relative.is_absolute() {
    return Err("binary path must be relative".to_string());
  }
  let candidate = root.join(relative).canonicalize().map_err(|error| error.to_string())?;
  let root_string = root.to_string_lossy().to_ascii_lowercase();
  let candidate_string = candidate.to_string_lossy().to_ascii_lowercase();
  let root_prefix = format!("{}{}", root_string, std::path::MAIN_SEPARATOR);
  if candidate_string != root_string && !candidate_string.starts_with(&root_prefix) {
    return Err("binary escapes plugin directory".to_string());
  }
  validate_pe_amd64(&candidate)?;
  Ok(candidate)
}
