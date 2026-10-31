//! Bounded, failure-preserving persistence for the two host settings owned by
//! the payload UI.  This module deliberately updates a JSON object instead of
//! deserializing the whole configuration so unknown plugin data survives.

use std::{
  collections::hash_map::DefaultHasher,
  fs::{self, OpenOptions},
  hash::{Hash, Hasher},
  io::Write,
  path::{Path, PathBuf},
  sync::atomic::{AtomicU64, Ordering}
};

use serde_json::{Map, Value};

use super::{AndromedaConfig, UiShortcut};

static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(1);

#[derive(Default)]
struct PersistHooks<'a> {
  fail_write: bool,
  fail_sync: bool,
  fail_replace: bool,
  before_final_check: Option<&'a dyn Fn()>
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FileFingerprint {
  pub(crate) length: u64,
  pub(crate) digest: u64
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoadedSettings {
  pub ui_shortcut: UiShortcut,
  pub override_host_cursor: bool,
  pub fingerprint: Option<FileFingerprint>
}

#[derive(Debug, Eq, PartialEq)]
pub enum SettingsStoreError {
  Io(String),
  Malformed(String),
  InterveningChange,
  TemporaryUnavailable,
  ReplaceFailed(String)
}

impl std::fmt::Display for SettingsStoreError {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match self {
      Self::Io(error) => write!(f, "configuration I/O failed: {error}"),
      Self::Malformed(error) => write!(f, "configuration is malformed: {error}"),
      Self::InterveningChange => f.write_str("configuration changed while saving"),
      Self::TemporaryUnavailable => f.write_str("configuration temporary file is unavailable"),
      Self::ReplaceFailed(error) => write!(f, "configuration replacement failed: {error}")
    }
  }
}

impl std::error::Error for SettingsStoreError {}

fn fingerprint(bytes: &[u8]) -> FileFingerprint {
  let mut hasher = DefaultHasher::new();
  bytes.hash(&mut hasher);
  FileFingerprint {
    length: bytes.len() as u64,
    digest: hasher.finish()
  }
}

fn default_override_host_cursor() -> bool {
  true
}

fn parse_bytes(bytes: &[u8]) -> Result<LoadedSettings, SettingsStoreError> {
  let value: Value = serde_json::from_slice(bytes).map_err(|error| SettingsStoreError::Malformed(error.to_string()))?;
  let object = value
    .as_object()
    .ok_or_else(|| SettingsStoreError::Malformed("top-level value must be an object".to_string()))?;
  let shortcut = match object.get("uiShortcut") {
    None => UiShortcut::default(),
    Some(value) => {
      let text = value
        .as_str()
        .ok_or_else(|| SettingsStoreError::Malformed("uiShortcut must be a string".to_string()))?;
      text
        .parse()
        .map_err(|error: super::UiShortcutParseError| SettingsStoreError::Malformed(error.to_string()))?
    }
  };
  let override_host_cursor = match object.get("overrideHostCursor") {
    None => default_override_host_cursor(),
    Some(value) => value
      .as_bool()
      .ok_or_else(|| SettingsStoreError::Malformed("overrideHostCursor must be a boolean".to_string()))?
  };
  Ok(LoadedSettings {
    ui_shortcut: shortcut,
    override_host_cursor,
    fingerprint: Some(fingerprint(bytes))
  })
}

fn default_object() -> Result<Map<String, Value>, SettingsStoreError> {
  serde_json::to_value(AndromedaConfig::default())
    .map_err(|error| SettingsStoreError::Malformed(error.to_string()))?
    .as_object()
    .cloned()
    .ok_or_else(|| SettingsStoreError::Malformed("default configuration is not an object".to_string()))
}

pub fn load(path: &Path) -> Result<LoadedSettings, SettingsStoreError> {
  let bytes = match fs::read(path) {
    Ok(bytes) => bytes,
    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
      return Ok(LoadedSettings {
        ui_shortcut: UiShortcut::default(),
        override_host_cursor: default_override_host_cursor(),
        fingerprint: None
      });
    }
    Err(error) => return Err(SettingsStoreError::Io(error.to_string()))
  };
  parse_bytes(&bytes)
}

fn read_current(path: &Path) -> Result<Option<(Vec<u8>, FileFingerprint)>, SettingsStoreError> {
  match fs::read(path) {
    Ok(bytes) => {
      let stamp = fingerprint(&bytes);
      Ok(Some((bytes, stamp)))
    }
    Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
    Err(error) => Err(SettingsStoreError::Io(error.to_string()))
  }
}

fn same_fingerprint(expected: Option<FileFingerprint>, current: Option<FileFingerprint>) -> bool {
  expected == current
}

fn temporary_path(path: &Path, sequence: u64) -> PathBuf {
  let name = path
    .file_name()
    .and_then(|name| name.to_str())
    .unwrap_or("andromeda_config.json");
  path.with_file_name(format!(".{name}.andromeda-{sequence}.tmp"))
}

#[cfg(windows)]
fn replace_file(temp: &Path, target: &Path) -> Result<(), SettingsStoreError> {
  use std::os::windows::ffi::OsStrExt;

  #[link(name = "kernel32")]
  unsafe extern "system" {
    fn MoveFileExW(existing: *const u16, replacement: *const u16, flags: u32) -> i32;
  }

  let existing = temp
    .as_os_str()
    .encode_wide()
    .chain(std::iter::once(0))
    .collect::<Vec<_>>();
  let replacement = target
    .as_os_str()
    .encode_wide()
    .chain(std::iter::once(0))
    .collect::<Vec<_>>();
  let ok = unsafe { MoveFileExW(existing.as_ptr(), replacement.as_ptr(), 0x1 | 0x8) } != 0;
  ok.then_some(())
    .ok_or_else(|| SettingsStoreError::ReplaceFailed("MoveFileExW failed".to_string()))
}

#[cfg(not(windows))]
fn replace_file(temp: &Path, target: &Path) -> Result<(), SettingsStoreError> {
  fs::rename(temp, target).map_err(|error| SettingsStoreError::ReplaceFailed(error.to_string()))
}

pub fn persist(
  path: &Path,
  expected: Option<FileFingerprint>,
  ui_shortcut: UiShortcut,
  override_host_cursor: bool
) -> Result<FileFingerprint, SettingsStoreError> {
  persist_impl(
    path,
    expected,
    ui_shortcut,
    override_host_cursor,
    &PersistHooks::default()
  )
}

fn persist_impl(
  path: &Path,
  expected: Option<FileFingerprint>,
  ui_shortcut: UiShortcut,
  override_host_cursor: bool,
  hooks: &PersistHooks<'_>
) -> Result<FileFingerprint, SettingsStoreError> {
  let current = read_current(path)?;
  let current_fingerprint = current.as_ref().map(|(_, stamp)| *stamp);
  if !same_fingerprint(expected, current_fingerprint) {
    return Err(SettingsStoreError::InterveningChange);
  }

  let mut object = match current {
    Some((bytes, _)) => {
      // Validate the settings fields as well as the JSON envelope.  A direct
      // persist call must not turn a malformed configuration into a valid one.
      parse_bytes(&bytes)?;
      serde_json::from_slice::<Value>(&bytes)
        .map_err(|error| SettingsStoreError::Malformed(error.to_string()))?
        .as_object()
        .cloned()
        .ok_or_else(|| SettingsStoreError::Malformed("top-level value must be an object".to_string()))?
    }
    None => default_object()?
  };
  object.insert("uiShortcut".to_string(), Value::String(ui_shortcut.to_string()));
  object.insert("overrideHostCursor".to_string(), Value::Bool(override_host_cursor));
  let encoded = serde_json::to_vec_pretty(&Value::Object(object))
    .map_err(|error| SettingsStoreError::Malformed(error.to_string()))?;

  let parent = path
    .parent()
    .ok_or_else(|| SettingsStoreError::Io("configuration has no parent".to_string()))?;
  fs::create_dir_all(parent).map_err(|error| SettingsStoreError::Io(error.to_string()))?;
  let mut temp = None;
  for _ in 0..8 {
    let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let candidate = temporary_path(path, sequence);
    match OpenOptions::new().write(true).create_new(true).open(&candidate) {
      Ok(file) => {
        temp = Some((candidate, file));
        break;
      }
      Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
      Err(error) => return Err(SettingsStoreError::Io(error.to_string()))
    }
  }
  let Some((temp, mut file)) = temp else {
    return Err(SettingsStoreError::TemporaryUnavailable);
  };
  let result = (|| {
    if hooks.fail_write {
      return Err(SettingsStoreError::Io("injected write failure".to_string()));
    }
    file
      .write_all(&encoded)
      .map_err(|error| SettingsStoreError::Io(error.to_string()))?;
    if hooks.fail_sync {
      return Err(SettingsStoreError::Io("injected sync failure".to_string()));
    }
    file
      .sync_all()
      .map_err(|error| SettingsStoreError::Io(error.to_string()))?;
    drop(file);
    if let Some(hook) = hooks.before_final_check {
      hook();
    }
    let latest = read_current(path)?.map(|(_, stamp)| stamp);
    if !same_fingerprint(expected, latest) {
      return Err(SettingsStoreError::InterveningChange);
    }
    if hooks.fail_replace {
      return Err(SettingsStoreError::ReplaceFailed(
        "injected replacement failure".to_string()
      ));
    }
    replace_file(&temp, path)?;
    Ok(fingerprint(&encoded))
  })();
  if result.is_err() {
    let _ = fs::remove_file(&temp);
  }
  result
}

/// Persist a job against the configuration that exists when the job starts.
///
/// The worker must not use the stamp captured when the UI was initialized:
/// external edits made before a job starts are the latest object to preserve.
/// `persist` then performs the second read after writing the temporary file so
/// edits observed during the transaction refuse replacement.
pub fn persist_latest(
  path: &Path,
  ui_shortcut: UiShortcut,
  override_host_cursor: bool
) -> Result<FileFingerprint, SettingsStoreError> {
  let latest = load(path)?;
  persist(path, latest.fingerprint, ui_shortcut, override_host_cursor)
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::time::{SystemTime, UNIX_EPOCH};

  fn temp_path(name: &str) -> PathBuf {
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let target = std::env::var_os("CARGO_TARGET_DIR")
      .map(PathBuf::from)
      .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../target"));
    let root = target.join("cursor-settings/persistence-revision-2");
    fs::create_dir_all(&root).unwrap();
    root.join(format!("{name}-{}-{stamp}.json", std::process::id()))
  }

  #[test]
  fn preserves_unknown_data_and_defaults_missing_cursor_preference() {
    let path = temp_path("preserve");
    fs::write(&path, br#"{"plugins":{"nested":true},"uiShortcut":"F12"}"#).unwrap();
    let loaded = load(&path).unwrap();
    assert!(loaded.override_host_cursor);
    persist(&path, loaded.fingerprint, "Ctrl+F10".parse().unwrap(), false).unwrap();
    let value: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(value["plugins"]["nested"], true);
    assert_eq!(value["uiShortcut"], "Ctrl+F10");
    assert_eq!(value["overrideHostCursor"], false);
    let _ = fs::remove_file(path);
  }

  #[test]
  fn malformed_and_intervening_files_refuse_overwrite() {
    let path = temp_path("failure");
    fs::write(&path, b"not json").unwrap();
    assert!(matches!(load(&path), Err(SettingsStoreError::Malformed(_))));
    fs::write(&path, br#"{"uiShortcut":"F12"}"#).unwrap();
    let loaded = load(&path).unwrap();
    fs::write(&path, br#"{"uiShortcut":"F11"}"#).unwrap();
    assert_eq!(
      persist(&path, loaded.fingerprint, UiShortcut::default(), true),
      Err(SettingsStoreError::InterveningChange)
    );
    assert_eq!(
      serde_json::from_slice::<Value>(&fs::read(&path).unwrap()).unwrap()["uiShortcut"],
      "F11"
    );
    let _ = fs::remove_file(path);
  }

  #[test]
  fn missing_file_gets_a_loader_readable_default_document() {
    let path = temp_path("missing");
    let _ = fs::remove_file(&path);

    persist_latest(&path, "Ctrl+F10".parse().unwrap(), false).unwrap();

    let value: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(value["devBuild"], true);
    assert_eq!(value["latestVersion"], "0.0.1");
    assert_eq!(value["checkForUpdates"], true);
    assert_eq!(value["plugins"], Value::Array(Vec::new()));
    assert_eq!(value["seenPlugins"], Value::Array(Vec::new()));
    assert_eq!(value["uiShortcut"], "Ctrl+F10");
    assert_eq!(value["overrideHostCursor"], false);
    let _: AndromedaConfig = serde_json::from_value(value).unwrap();
    let _ = fs::remove_file(path);
  }

  #[test]
  fn latest_job_adopts_external_edit_and_preserves_nested_data() {
    let path = temp_path("latest");
    fs::write(&path, br#"{"plugins":{"nested":{"keep":true}},"uiShortcut":"F11"}"#).unwrap();
    let stale_startup = load(&path).unwrap();
    fs::write(
      &path,
      br#"{"loader":{"keep":42},"plugins":{"nested":{"keep":true}},"uiShortcut":"F11"}"#
    )
    .unwrap();

    assert_eq!(
      persist(&path, stale_startup.fingerprint, "F10".parse().unwrap(), true),
      Err(SettingsStoreError::InterveningChange)
    );
    persist_latest(&path, "Alt+F10".parse().unwrap(), true).unwrap();
    let value: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(value["loader"]["keep"], 42);
    assert_eq!(value["plugins"]["nested"]["keep"], true);
    assert_eq!(value["uiShortcut"], "Alt+F10");
    let _ = fs::remove_file(path);
  }

  #[test]
  fn edit_during_transaction_refuses_replacement_and_cleans_temp() {
    let path = temp_path("during");
    let original = br#"{"nested":{"keep":true},"uiShortcut":"F11"}"#;
    let external = br#"{"external":true,"uiShortcut":"F10"}"#;
    fs::write(&path, original).unwrap();
    let loaded = load(&path).unwrap();
    let external_path = path.clone();
    let hook = || fs::write(&external_path, external).unwrap();

    assert_eq!(
      persist_impl(
        &path,
        loaded.fingerprint,
        UiShortcut::default(),
        true,
        &PersistHooks {
          before_final_check: Some(&hook),
          ..Default::default()
        }
      ),
      Err(SettingsStoreError::InterveningChange)
    );
    assert_eq!(fs::read(&path).unwrap(), external);
    let prefix = format!(".{}.", path.file_name().unwrap().to_string_lossy());
    assert!(
      !fs::read_dir(path.parent().unwrap())
        .unwrap()
        .filter_map(Result::ok)
        .any(|entry| entry.file_name().to_string_lossy().starts_with(&prefix))
    );
    let _ = fs::remove_file(path);
  }

  fn assert_injected_failure_preserves_bytes(kind: &str, hooks: PersistHooks<'_>) {
    let path = temp_path(kind);
    let original = br#"{"nested":{"keep":true},"uiShortcut":"F11"}"#;
    fs::write(&path, original).unwrap();
    let loaded = load(&path).unwrap();

    assert!(persist_impl(&path, loaded.fingerprint, UiShortcut::default(), true, &hooks).is_err());
    assert_eq!(fs::read(&path).unwrap(), original);
    let prefix = format!(".{}.", path.file_name().unwrap().to_string_lossy());
    assert!(
      !fs::read_dir(path.parent().unwrap())
        .unwrap()
        .filter_map(Result::ok)
        .any(|entry| entry.file_name().to_string_lossy().starts_with(&prefix))
    );
    let _ = fs::remove_file(path);
  }

  #[test]
  fn injected_write_sync_and_replace_failures_preserve_original_and_cleanup_temp() {
    assert_injected_failure_preserves_bytes(
      "write-failure",
      PersistHooks {
        fail_write: true,
        ..Default::default()
      }
    );
    assert_injected_failure_preserves_bytes(
      "sync-failure",
      PersistHooks {
        fail_sync: true,
        ..Default::default()
      }
    );
    assert_injected_failure_preserves_bytes(
      "replace-failure",
      PersistHooks {
        fail_replace: true,
        ..Default::default()
      }
    );
  }
}
