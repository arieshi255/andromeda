//! EgUI-independent host settings API and its single bounded persistence worker.

use std::path::Path;
use std::sync::{
  Mutex, OnceLock,
  mpsc::{SyncSender, TrySendError, sync_channel}
};

use andromeda_common::{
  config::settings_store::{FileFingerprint, SettingsStoreError},
  config::{AndromedaConfig, UiShortcut, andromeda_config::get_andromeda_config_path, settings_store}
};

use crate::platform::win32;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SettingsDraft {
  pub ui_shortcut: String,
  pub override_host_cursor: bool
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum SaveState {
  Ready,
  Saving,
  Saved,
  Error(String)
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SettingsSnapshot {
  pub applied: SettingsDraft,
  pub save_state: SaveState,
  pub config_path: Option<String>,
  pub build_info: String,
  pub cursor_status: String
}

struct RuntimeState {
  applied: SettingsDraft,
  save_state: SaveState,
  fingerprint: Option<FileFingerprint>,
  config_path: Option<std::path::PathBuf>
}

struct SaveRequest {
  draft: SettingsDraft,
  shortcut: UiShortcut
}

struct Runtime {
  state: Mutex<RuntimeState>,
  sender: SyncSender<SaveRequest>
}

static RUNTIME: OnceLock<Runtime> = OnceLock::new();

pub(crate) fn defaults() -> SettingsDraft {
  SettingsDraft {
    ui_shortcut: UiShortcut::default().to_string(),
    override_host_cursor: true
  }
}

fn draft_from_loaded(loaded: &settings_store::LoadedSettings) -> SettingsDraft {
  SettingsDraft {
    ui_shortcut: loaded.ui_shortcut.to_string(),
    override_host_cursor: loaded.override_host_cursor
  }
}

fn error_text(error: SettingsStoreError) -> String {
  error.to_string()
}

fn persist_then_apply<P, A>(
  path: &Path,
  request: &SaveRequest,
  persist: P,
  apply_runtime: A
) -> Result<FileFingerprint, SettingsStoreError>
where
  P: FnOnce(&Path, UiShortcut, bool) -> Result<FileFingerprint, SettingsStoreError>,
  A: FnOnce(FileFingerprint) -> Result<(), SettingsStoreError>
{
  let fingerprint = persist(path, request.shortcut, request.draft.override_host_cursor)?;
  apply_runtime(fingerprint)?;
  Ok(fingerprint)
}

pub(crate) fn initialize(config: Option<&AndromedaConfig>) -> Result<(), String> {
  if RUNTIME.get().is_some() {
    return Ok(());
  }
  let config_path = get_andromeda_config_path().map(|path| path.join("andromeda_config.json"));
  let loaded = config_path.as_deref().map(settings_store::load);
  let (applied, fingerprint, initial_state) = match loaded {
    Some(Ok(loaded)) => (draft_from_loaded(&loaded), loaded.fingerprint, SaveState::Ready),
    Some(Err(error)) => (defaults(), None, SaveState::Error(error_text(error))),
    None => (
      config
        .map(|config| SettingsDraft {
          ui_shortcut: config.ui_shortcut().to_string(),
          override_host_cursor: config.override_host_cursor()
        })
        .unwrap_or_else(defaults),
      None,
      SaveState::Ready
    )
  };
  let initial_shortcut: UiShortcut = applied
    .ui_shortcut
    .parse()
    .map_err(|error: andromeda_common::config::UiShortcutParseError| error.to_string())?;
  let (sender, receiver) = sync_channel::<SaveRequest>(1);
  let state = RuntimeState {
    applied: applied.clone(),
    save_state: initial_state,
    fingerprint,
    config_path: config_path.clone()
  };
  let runtime = Runtime {
    state: Mutex::new(state),
    sender
  };
  if RUNTIME.set(runtime).is_err() {
    return Ok(());
  }

  let worker_path = config_path.clone();
  let worker = std::thread::Builder::new()
    .name("andromeda-settings".to_string())
    .spawn(move || {
      while let Ok(request) = receiver.recv() {
        let result = worker_path
          .as_deref()
          .ok_or_else(|| SettingsStoreError::Io("configuration path unavailable".to_string()))
          .and_then(|path| {
            persist_then_apply(path, &request, settings_store::persist_latest, |fingerprint| {
              let Some(runtime) = RUNTIME.get() else {
                return Err(SettingsStoreError::Io("settings runtime unavailable".to_string()));
              };
              let mut state = runtime
                .state
                .lock()
                .map_err(|_| SettingsStoreError::Io("settings state unavailable".to_string()))?;
              state.applied = request.draft.clone();
              state.fingerprint = Some(fingerprint);
              state.save_state = SaveState::Saved;
              crate::ui::control::configure_shortcut(request.shortcut);
              win32::set_override_host_cursor(request.draft.override_host_cursor);
              Ok(())
            })
          });
        if let Err(error) = result {
          let Some(runtime) = RUNTIME.get() else { break };
          let Ok(mut state) = runtime.state.lock() else { break };
          state.save_state = SaveState::Error(error_text(error));
        }
      }
    });
  if let Err(error) = worker {
    let message = format!("settings worker could not start: {error}");
    if let Some(runtime) = RUNTIME.get() {
      if let Ok(mut state) = runtime.state.lock() {
        state.save_state = SaveState::Error(message.clone());
      }
    }
    return Err(message);
  }

  win32::initialize_cursor_hook();
  win32::set_override_host_cursor(applied.override_host_cursor);
  crate::ui::control::configure_shortcut(initial_shortcut);

  Ok(())
}

fn runtime() -> Option<&'static Runtime> {
  RUNTIME.get()
}

pub(crate) fn snapshot() -> SettingsSnapshot {
  let Some(runtime) = runtime() else {
    return SettingsSnapshot {
      applied: defaults(),
      save_state: SaveState::Ready,
      config_path: None,
      build_info: env!("CARGO_PKG_VERSION").to_string(),
      cursor_status: win32::cursor_status()
    };
  };
  let Ok(state) = runtime.state.lock() else {
    return SettingsSnapshot {
      applied: defaults(),
      save_state: SaveState::Error("settings state unavailable".to_string()),
      config_path: None,
      build_info: env!("CARGO_PKG_VERSION").to_string(),
      cursor_status: win32::cursor_status()
    };
  };
  SettingsSnapshot {
    applied: state.applied.clone(),
    save_state: state.save_state.clone(),
    config_path: state.config_path.as_ref().map(|path| path.display().to_string()),
    build_info: env!("CARGO_PKG_VERSION").to_string(),
    cursor_status: win32::cursor_status()
  }
}

pub(crate) fn apply(mut draft: SettingsDraft) -> Result<(), String> {
  let shortcut: UiShortcut = draft
    .ui_shortcut
    .parse()
    .map_err(|error: andromeda_common::config::UiShortcutParseError| error.to_string())?;
  draft.ui_shortcut = shortcut.to_string();
  let runtime = runtime().ok_or_else(|| "settings are not initialized".to_string())?;
  let mut state = runtime
    .state
    .lock()
    .map_err(|_| "settings state unavailable".to_string())?;
  if matches!(state.save_state, SaveState::Saving) {
    return Err("settings save already in progress".to_string());
  }
  let request = SaveRequest { shortcut, draft };
  match runtime.sender.try_send(request) {
    Ok(()) => {
      state.save_state = SaveState::Saving;
      Ok(())
    }
    Err(TrySendError::Full(_)) => Err("settings save queue is full".to_string()),
    Err(TrySendError::Disconnected(_)) => {
      state.save_state = SaveState::Error("settings worker stopped".to_string());
      Err("settings worker stopped".to_string())
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH}
  };

  fn owned_path(name: &str) -> PathBuf {
    let target = std::env::var_os("CARGO_TARGET_DIR")
      .map(PathBuf::from)
      .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../target"));
    let root = target.join("cursor-settings/persistence-revision-2");
    fs::create_dir_all(&root).unwrap();
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    root.join(format!("settings-worker-{name}-{}-{stamp}.json", std::process::id()))
  }

  fn request() -> SaveRequest {
    SaveRequest {
      draft: SettingsDraft {
        ui_shortcut: "Ctrl+F10".to_string(),
        override_host_cursor: false
      },
      shortcut: "Ctrl+F10".parse().unwrap()
    }
  }

  #[test]
  fn worker_helper_persists_bytes_before_runtime_callback() {
    let path = owned_path("success");
    fs::write(&path, br#"{"plugins":{"keep":true},"uiShortcut":"F12"}"#).unwrap();
    let applied = std::cell::Cell::new(0);
    let current_path = path.clone();
    let result = persist_then_apply(&path, &request(), settings_store::persist_latest, |_| {
      let value: serde_json::Value = serde_json::from_slice(&fs::read(&current_path).unwrap()).unwrap();
      assert_eq!(value["uiShortcut"], "Ctrl+F10");
      assert_eq!(value["overrideHostCursor"], false);
      assert_eq!(value["plugins"]["keep"], true);
      applied.set(applied.get() + 1);
      Ok(())
    });
    assert!(result.is_ok());
    assert_eq!(applied.get(), 1);
    let _ = fs::remove_file(path);
  }

  #[test]
  fn worker_helper_does_not_apply_runtime_after_persistence_errors() {
    for (name, error) in [
      ("write", SettingsStoreError::Io("injected write failure".to_string())),
      ("sync", SettingsStoreError::Io("injected sync failure".to_string())),
      (
        "replace",
        SettingsStoreError::ReplaceFailed("injected replacement failure".to_string())
      )
    ] {
      let path = owned_path(name);
      let applied = std::cell::Cell::new(0);
      let result = persist_then_apply(
        &path,
        &request(),
        move |_, _, _| Err(error),
        |_| {
          applied.set(applied.get() + 1);
          Ok(())
        }
      );
      assert!(result.is_err());
      assert_eq!(applied.get(), 0);
      assert!(!path.exists());
    }
  }
}
