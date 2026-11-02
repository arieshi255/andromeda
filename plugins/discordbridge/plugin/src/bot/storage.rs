//! Bounded plaintext DiscordBridge configuration storage.
//!
//! This follows the upstream configuration policy: the bot token is stored in
//! `config.json`, while webhook IDs are metadata and webhook tokens are never
//! persisted.  The token is therefore *not confidential at rest*.  This
//! adapter makes no DPAPI or owner-only ACL claim.

use andromeda_discord_bridge::bot_core::{AvatarUrl, BotConfig};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

const CONFIG_NAME: &str = "config.json";
const MAX_CONFIG_BYTES: usize = 128 * 1024;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StorageError {
  Unavailable,
  NotFound,
  InsecurePath,
  InvalidConfig,
  TooLarge,
  Io
}

impl std::fmt::Display for StorageError {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.write_str(match self {
      Self::Unavailable => "bot configuration storage unavailable",
      Self::NotFound => "bot configuration not found",
      Self::InsecurePath => "bot configuration path is untrusted",
      Self::InvalidConfig => "bot configuration is invalid",
      Self::TooLarge => "bot configuration is too large",
      Self::Io => "bot configuration storage I/O failed"
    })
  }
}

impl std::error::Error for StorageError {}

/// Runtime-loaded configuration. Webhook values are IDs only; webhook tokens
/// are deliberately not represented by this type.
#[derive(Clone)]
pub struct StoredBotConfig {
  pub config: BotConfig,
  bot_token: String,
  webhook_ids: BTreeMap<String, u64>
}

impl StoredBotConfig {
  pub fn new(
    bot_token: impl Into<String>,
    config: BotConfig,
    webhook_ids: BTreeMap<String, u64>
  ) -> Result<Self, StorageError> {
    let value = Self { config, bot_token: bot_token.into(), webhook_ids };
    validate_document(&value)?;
    Ok(value)
  }

  pub fn bot_token(&self) -> &str { &self.bot_token }

  pub fn webhook_ids(&self) -> impl Iterator<Item = (&str, u64)> {
    self.webhook_ids.iter().map(|(label, id)| (label.as_str(), *id))
  }
}

impl Drop for StoredBotConfig {
  fn drop(&mut self) {
    wipe_string(&mut self.bot_token);
  }
}

fn wipe_string(value: &mut String) {
  unsafe {
    for byte in std::slice::from_raw_parts_mut(value.as_mut_ptr(), value.len()) {
      std::ptr::write_volatile(byte, 0);
    }
  }
  std::sync::atomic::compiler_fence(std::sync::atomic::Ordering::SeqCst);
}

fn wipe_bytes(value: &mut [u8]) {
  unsafe {
    for byte in value {
      std::ptr::write_volatile(byte, 0);
    }
  }
  std::sync::atomic::compiler_fence(std::sync::atomic::Ordering::SeqCst);
}

fn wipe_json(value: &mut serde_json::Value) {
  match value {
    serde_json::Value::String(text) => wipe_string(text),
    serde_json::Value::Array(values) => values.iter_mut().for_each(wipe_json),
    serde_json::Value::Object(values) => values.values_mut().for_each(wipe_json),
    _ => {}
  }
}

struct WipedToken(Option<String>);

impl WipedToken {
  fn take(&mut self) -> String { self.0.take().unwrap_or_default() }
}

impl Drop for WipedToken {
  fn drop(&mut self) {
    if let Some(value) = &mut self.0 { wipe_string(value); }
  }
}

#[derive(Clone)]
pub struct SecureStore {
  root: std::path::PathBuf,
  state: Arc<Mutex<Option<StoredBotConfig>>>
}

impl SecureStore {
  /// Open the fixed production location under the Windows LocalAppData known
  /// folder. No environment, CWD, CLI, or caller-selected production path is
  /// accepted.
  pub fn open() -> Result<Self, StorageError> {
    #[cfg(windows)]
    { Ok(Self { root: known_local_app_data()?.join("Andromeda").join("DiscordBridge").join("bot-v1"), state: Arc::new(Mutex::new(None)) }) }
    #[cfg(not(windows))]
    { Err(StorageError::Unavailable) }
  }

  /// Test-only root injection. Production code cannot call this constructor.
  #[cfg(test)]
  pub(crate) fn from_scratch_root(root: std::path::PathBuf) -> Self { Self { root, state: Arc::new(Mutex::new(None)) } }

  pub fn load(&self) -> Result<StoredBotConfig, StorageError> {
    let mut bytes = self.read_config_bytes()?;
    let mut value: serde_json::Value = match serde_json::from_slice(&bytes) {
      Ok(value) => value,
      Err(_) => { wipe_bytes(&mut bytes); return Err(StorageError::InvalidConfig); }
    };
    let document = ConfigWire::from_json(&value).and_then(ConfigWire::into_document);
    wipe_json(&mut value);
    wipe_bytes(&mut bytes);
    let document = document?;
    self.state.lock().map_err(|_| StorageError::Io)?.replace(document.clone());
    Ok(document)
  }

  /// Compatibility view for callers that only need policy configuration.
  /// Callers that need the complete persisted state must use [`Self::load`].
  pub fn load_config(&self) -> Result<BotConfig, StorageError> {
    self.load().map(|document| document.config.clone())
  }

  /// Missing configuration is disabled in memory and does not create a file.
  pub fn load_or_default(&self, owner_id: u64) -> Result<BotConfig, StorageError> {
    match self.load() {
      Ok(document) => Ok(document.config.clone()),
      Err(StorageError::NotFound) => BotConfig::new(owner_id).map_err(|_| StorageError::InvalidConfig),
      Err(error) => Err(error)
    }
  }

  pub fn persist(&self, document: &StoredBotConfig) -> Result<(), StorageError> {
    validate_document(document)?;
    let mut wire = ConfigWire::from_document(document);
    let mut value = wire.to_json();
    let result = serde_json::to_vec(&value).map_err(|_| StorageError::InvalidConfig);
    wipe_json(&mut value);
    wipe_string(&mut wire.bot_token);
    let bytes = result?;
    if bytes.len() > MAX_CONFIG_BYTES { return Err(StorageError::TooLarge); }
    self.atomic_replace(&bytes)?;
    self.state.lock().map_err(|_| StorageError::Io)?.replace(document.clone());
    Ok(())
  }

  fn read_config_bytes(&self) -> Result<Vec<u8>, StorageError> {
    #[cfg(windows)]
    { return read_file_checked(&self.root.join(CONFIG_NAME)); }
    #[cfg(not(windows))]
    { Err(StorageError::Unavailable) }
  }

  fn atomic_replace(&self, bytes: &[u8]) -> Result<(), StorageError> {
    #[cfg(windows)]
    { return atomic_replace_config(&self.root, bytes); }
    #[cfg(not(windows))]
    { let _ = bytes; Err(StorageError::Unavailable) }
  }
}

fn validate_document(document: &StoredBotConfig) -> Result<(), StorageError> {
  if document.bot_token.is_empty() || document.bot_token.len() > 4096 || document.bot_token.chars().any(|c| c.is_control()) {
    return Err(StorageError::InvalidConfig);
  }
  validate_config(&document.config)?;
  if document.webhook_ids.len() > 256 { return Err(StorageError::InvalidConfig); }
  for (label, id) in &document.webhook_ids {
    validate_label(label)?;
    if *id == 0 { return Err(StorageError::InvalidConfig); }
  }
  Ok(())
}

fn validate_label(value: &str) -> Result<(), StorageError> {
  if value.is_empty() || value.len() > 128 || value.chars().any(|c| c.is_control()) {
    Err(StorageError::InvalidConfig)
  } else {
    Ok(())
  }
}

fn validate_config(config: &BotConfig) -> Result<(), StorageError> {
  if config.prefix.is_empty() || config.prefix.len() > 32 || config.prefix.chars().any(|c| c.is_control()) ||
    config.cf_prefix.is_empty() || config.cf_prefix.len() > 128 || config.cf_prefix.chars().any(|c| c.is_control()) {
    return Err(StorageError::InvalidConfig);
  }
  for (key, value) in &config.channel_mappings { validate_label(key)?; validate_label(value)?; }
  for (key, value) in &config.chat_type_names { validate_label(key)?; validate_label(value)?; }
  for (key, value) in &config.avatar_overrides {
    validate_label(key)?;
    AvatarUrl::parse(value.as_str().to_owned()).map_err(|_| StorageError::InvalidConfig)?;
  }
  if let Some(avatar) = &config.avatar { AvatarUrl::parse(avatar.as_str().to_owned()).map_err(|_| StorageError::InvalidConfig)?; }
  Ok(())
}

struct ConfigWire {
  bot_token: String,
  owner_id: u64,
  enabled: bool,
  guild_id: Option<u64>,
  control_channel_id: Option<u64>,
  allow_dm: bool,
  prefix: String,
  channel_mappings: BTreeMap<String, String>,
  chat_type_names: BTreeMap<String, String>,
  deduplicate: bool,
  duplicate_ms: u64,
  embed: bool,
  sender: bool,
  default_name_avatar: bool,
  avatar: Option<String>,
  avatar_overrides: BTreeMap<String, String>,
  cf_prefix: String,
  webhook_ids: BTreeMap<String, u64>
}

impl ConfigWire {
  fn from_document(document: &StoredBotConfig) -> Self {
    let config = &document.config;
    Self {
      bot_token: document.bot_token.clone(), owner_id: config.owner_id.get(), enabled: config.enabled,
      guild_id: config.guild_id.map(|value| value.get()), control_channel_id: config.control_channel_id.map(|value| value.get()),
      allow_dm: config.allow_dm, prefix: config.prefix.clone(), channel_mappings: config.channel_mappings.clone(),
      chat_type_names: config.chat_type_names.clone(), deduplicate: config.deduplicate, duplicate_ms: config.duplicate_ms,
      embed: config.embed, sender: config.sender, default_name_avatar: config.default_name_avatar,
      avatar: config.avatar.as_ref().map(|value| value.as_str().to_owned()), avatar_overrides: config.avatar_overrides.iter()
        .map(|(key, value)| (key.clone(), value.as_str().to_owned())).collect(), cf_prefix: config.cf_prefix.clone(),
      webhook_ids: document.webhook_ids.clone()
    }
  }

  fn to_json(&self) -> serde_json::Value {
    serde_json::json!({
      "bot_token": self.bot_token, "owner_id": self.owner_id, "enabled": self.enabled, "guild_id": self.guild_id,
      "control_channel_id": self.control_channel_id, "allow_dm": self.allow_dm, "prefix": self.prefix,
      "channel_mappings": self.channel_mappings, "chat_type_names": self.chat_type_names, "deduplicate": self.deduplicate,
      "duplicate_ms": self.duplicate_ms, "embed": self.embed, "sender": self.sender, "default_name_avatar": self.default_name_avatar,
      "avatar": self.avatar, "avatar_overrides": self.avatar_overrides, "cf_prefix": self.cf_prefix, "webhook_ids": self.webhook_ids
    })
  }

  fn from_json(value: &serde_json::Value) -> Result<Self, StorageError> {
    let object = value.as_object().ok_or(StorageError::InvalidConfig)?;
    const FIELDS: &[&str] = &[
      "bot_token", "owner_id", "enabled", "guild_id", "control_channel_id", "allow_dm", "prefix", "channel_mappings",
      "chat_type_names", "deduplicate", "duplicate_ms", "embed", "sender", "default_name_avatar", "avatar",
      "avatar_overrides", "cf_prefix", "webhook_ids"
    ];
    if object.keys().any(|key| !FIELDS.contains(&key.as_str())) { return Err(StorageError::InvalidConfig); }
    fn required<'a>(o: &'a serde_json::Map<String, serde_json::Value>, key: &str) -> Result<&'a serde_json::Value, StorageError> { o.get(key).ok_or(StorageError::InvalidConfig) }
    fn text(o: &serde_json::Map<String, serde_json::Value>, key: &str) -> Result<String, StorageError> { required(o, key)?.as_str().map(str::to_owned).ok_or(StorageError::InvalidConfig) }
    fn boolean(o: &serde_json::Map<String, serde_json::Value>, key: &str) -> Result<bool, StorageError> { required(o, key)?.as_bool().ok_or(StorageError::InvalidConfig) }
    fn id(o: &serde_json::Map<String, serde_json::Value>, key: &str) -> Result<Option<u64>, StorageError> { match o.get(key) { Some(v) if !v.is_null() => v.as_u64().map(Some).ok_or(StorageError::InvalidConfig), _ => Ok(None) } }
    fn text_map(o: &serde_json::Map<String, serde_json::Value>, key: &str) -> Result<BTreeMap<String, String>, StorageError> {
      required(o, key)?.as_object().ok_or(StorageError::InvalidConfig)?.iter().map(|(k, v)| Ok((k.clone(), v.as_str().ok_or(StorageError::InvalidConfig)?.to_owned()))).collect()
    }
    fn id_map(o: &serde_json::Map<String, serde_json::Value>, key: &str) -> Result<BTreeMap<String, u64>, StorageError> {
      required(o, key)?.as_object().ok_or(StorageError::InvalidConfig)?.iter().map(|(k, v)| Ok((k.clone(), v.as_u64().ok_or(StorageError::InvalidConfig)?))).collect()
    }
    let avatar = match object.get("avatar") { Some(v) if !v.is_null() => Some(v.as_str().ok_or(StorageError::InvalidConfig)?.to_owned()), _ => None };
    Ok(Self {
      bot_token: text(object, "bot_token")?, owner_id: required(object, "owner_id")?.as_u64().ok_or(StorageError::InvalidConfig)?,
      enabled: boolean(object, "enabled")?, guild_id: id(object, "guild_id")?, control_channel_id: id(object, "control_channel_id")?,
      allow_dm: boolean(object, "allow_dm")?, prefix: text(object, "prefix")?, channel_mappings: text_map(object, "channel_mappings")?,
      chat_type_names: text_map(object, "chat_type_names")?, deduplicate: boolean(object, "deduplicate")?,
      duplicate_ms: required(object, "duplicate_ms")?.as_u64().ok_or(StorageError::InvalidConfig)?, embed: boolean(object, "embed")?,
      sender: boolean(object, "sender")?, default_name_avatar: boolean(object, "default_name_avatar")?, avatar,
      avatar_overrides: text_map(object, "avatar_overrides")?, cf_prefix: text(object, "cf_prefix")?, webhook_ids: id_map(object, "webhook_ids")?
    })
  }

  fn into_document(self) -> Result<StoredBotConfig, StorageError> {
    let mut bot_token = WipedToken(Some(self.bot_token));
    let mut config = BotConfig::new(self.owner_id).map_err(|_| StorageError::InvalidConfig)?;
    config.enabled = self.enabled; config.guild_id = nonzero(self.guild_id)?; config.control_channel_id = nonzero(self.control_channel_id)?;
    config.allow_dm = self.allow_dm; config.prefix = self.prefix; config.channel_mappings = self.channel_mappings;
    config.chat_type_names = self.chat_type_names; config.deduplicate = self.deduplicate; config.duplicate_ms = self.duplicate_ms;
    config.embed = self.embed; config.sender = self.sender; config.default_name_avatar = self.default_name_avatar;
    config.avatar = self.avatar.map(AvatarUrl::parse).transpose().map_err(|_| StorageError::InvalidConfig)?;
    config.avatar_overrides = self.avatar_overrides.into_iter().map(|(key, value)| { validate_label(&key)?; Ok((key, AvatarUrl::parse(value).map_err(|_| StorageError::InvalidConfig)?)) }).collect::<Result<_, StorageError>>()?;
    config.cf_prefix = self.cf_prefix;
    StoredBotConfig::new(bot_token.take(), config, self.webhook_ids)
  }
}

fn nonzero(value: Option<u64>) -> Result<Option<andromeda_discord_bridge::bot_core::DiscordId>, StorageError> {
  value.map(|number| std::num::NonZeroU64::new(number).ok_or(StorageError::InvalidConfig)).transpose()
}

#[cfg(windows)]
mod platform {
  use super::*;
  use std::ffi::OsStr;
  use std::io::{Read, Write};
  use std::os::windows::ffi::OsStrExt;
  use std::os::windows::io::{FromRawHandle, IntoRawHandle};
  use std::ptr::{null, null_mut};
  use std::sync::{Mutex, OnceLock};
  use std::sync::atomic::{AtomicU64, Ordering};
  use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, HANDLE, INVALID_HANDLE_VALUE, ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND};
  use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_BACKUP_SEMANTICS,
    FILE_FLAG_OPEN_REPARSE_POINT, FILE_GENERIC_READ, FILE_GENERIC_WRITE, FILE_ID_INFO, FILE_SHARE_READ, FILE_SHARE_WRITE,
    FileAttributeTagInfo, FileIdInfo, FILE_STANDARD_INFO, FileStandardInfo, GetFileInformationByHandleEx,
    GetFinalPathNameByHandleW, MoveFileExW, OPEN_EXISTING, CREATE_NEW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH,
    FILE_ATTRIBUTE_TAG_INFO
  };
  use windows_sys::Win32::System::Com::CoTaskMemFree;
  use windows_sys::Win32::UI::Shell::{FOLDERID_LocalAppData, SHGetKnownFolderPath};

  static WRITE_LOCK: OnceLock<Mutex<()>> = OnceLock::new();
  static TEMP_COUNTER: AtomicU64 = AtomicU64::new(1);

  pub(super) fn known_local_app_data() -> Result<std::path::PathBuf, StorageError> {
    let mut pointer = null_mut();
    let status = unsafe { SHGetKnownFolderPath(&FOLDERID_LocalAppData, 0, null_mut(), &mut pointer) };
    if status < 0 || pointer.is_null() { return Err(StorageError::Unavailable); }
    let mut length = 0;
    unsafe { while *pointer.add(length) != 0 && length < 32768 { length += 1; } }
    let result = String::from_utf16(unsafe { std::slice::from_raw_parts(pointer, length) }).map_err(|_| StorageError::Unavailable);
    unsafe { CoTaskMemFree(pointer as _); }
    result.map(std::path::PathBuf::from)
  }

  fn wide(path: &std::path::Path) -> Vec<u16> { OsStr::new(path).encode_wide().chain(std::iter::once(0)).collect() }

  struct Handle(HANDLE);
  impl Drop for Handle { fn drop(&mut self) { if self.0 != INVALID_HANDLE_VALUE && !self.0.is_null() { unsafe { CloseHandle(self.0); } } } }

  fn open(path: &std::path::Path, access: u32, creation: u32, flags: u32) -> Result<Handle, StorageError> {
    let name = wide(path);
    let handle = unsafe { CreateFileW(name.as_ptr(), access, FILE_SHARE_READ | FILE_SHARE_WRITE, null(), creation, flags, null_mut()) };
    if handle == INVALID_HANDLE_VALUE || handle.is_null() {
      return Err(match unsafe { GetLastError() } {
        ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND => StorageError::NotFound,
        _ => StorageError::Io
      });
    }
    Ok(Handle(handle))
  }

  fn verify_handle(handle: HANDLE, expected: &std::path::Path, directory: bool) -> Result<(), StorageError> {
    let mut tag = FILE_ATTRIBUTE_TAG_INFO::default();
    let mut standard = FILE_STANDARD_INFO::default();
    let mut identity = FILE_ID_INFO::default();
    if unsafe { GetFileInformationByHandleEx(handle, FileAttributeTagInfo, &mut tag as *mut _ as _, std::mem::size_of_val(&tag) as u32) } == 0 ||
      unsafe { GetFileInformationByHandleEx(handle, FileStandardInfo, &mut standard as *mut _ as _, std::mem::size_of_val(&standard) as u32) } == 0 ||
      unsafe { GetFileInformationByHandleEx(handle, FileIdInfo, &mut identity as *mut _ as _, std::mem::size_of_val(&identity) as u32) } == 0 ||
      tag.FileAttributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 || standard.Directory != directory || standard.DeletePending ||
      standard.NumberOfLinks != 1 || identity.VolumeSerialNumber == 0 || identity.FileId.Identifier == [0; 16] {
      return Err(StorageError::InsecurePath);
    }
    let mut buffer = vec![0u16; 32768];
    let length = unsafe { GetFinalPathNameByHandleW(handle, buffer.as_mut_ptr(), buffer.len() as u32, 0) } as usize;
    if length == 0 || length >= buffer.len() { return Err(StorageError::InsecurePath); }
    let actual_raw = String::from_utf16_lossy(&buffer[..length]);
    let actual = actual_raw.strip_prefix("\\\\?\\").unwrap_or(&actual_raw).replace('/', "\\").to_ascii_lowercase();
    let wanted = expected.to_string_lossy().replace('/', "\\").to_ascii_lowercase();
    if actual != wanted { return Err(StorageError::InsecurePath); }
    Ok(())
  }

  fn ensure_directory(root: &std::path::Path) -> Result<(), StorageError> {
    std::fs::create_dir_all(root).map_err(|_| StorageError::Io)?;
    let handle = open(root, FILE_GENERIC_READ | FILE_GENERIC_WRITE, OPEN_EXISTING, FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)?;
    verify_handle(handle.0, root, true)
  }

  pub(super) fn read_file_checked(path: &std::path::Path) -> Result<Vec<u8>, StorageError> {
    let handle = open(path, FILE_GENERIC_READ, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OPEN_REPARSE_POINT)?;
    verify_handle(handle.0, path, false)?;
    let raw = handle.0; std::mem::forget(handle);
    let mut file = unsafe { std::fs::File::from_raw_handle(raw) };
    let mut bytes = Vec::new();
    (&mut file).take(MAX_CONFIG_BYTES as u64 + 1).read_to_end(&mut bytes).map_err(|_| StorageError::Io)?;
    let raw = file.into_raw_handle(); unsafe { CloseHandle(raw as HANDLE); }
    if bytes.len() > MAX_CONFIG_BYTES { return Err(StorageError::TooLarge); }
    Ok(bytes)
  }

  pub(super) fn atomic_replace_config(root: &std::path::Path, bytes: &[u8]) -> Result<(), StorageError> {
    let lock = WRITE_LOCK.get_or_init(|| Mutex::new(()));
    let _guard = lock.lock().map_err(|_| StorageError::Io)?;
    ensure_directory(root)?;
    let destination = root.join(CONFIG_NAME);
    if destination.exists() {
      let handle = open(&destination, FILE_GENERIC_READ, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OPEN_REPARSE_POINT)?;
      verify_handle(handle.0, &destination, false)?;
    }
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let temporary = root.join(format!(".{CONFIG_NAME}.tmp-{counter:016x}"));
    let handle = open(&temporary, FILE_GENERIC_READ | FILE_GENERIC_WRITE, CREATE_NEW, FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OPEN_REPARSE_POINT)?;
    verify_handle(handle.0, &temporary, false)?;
    let raw = handle.0; std::mem::forget(handle);
    let mut file = unsafe { std::fs::File::from_raw_handle(raw) };
    let write_result = (|| { file.write_all(bytes).map_err(|_| StorageError::Io)?; file.flush().map_err(|_| StorageError::Io)?; file.sync_all().map_err(|_| StorageError::Io) })();
    let raw = file.into_raw_handle(); unsafe { CloseHandle(raw as HANDLE); }
    if let Err(error) = write_result { let _ = std::fs::remove_file(&temporary); return Err(error); }
    let old = wide(&temporary); let new = wide(&destination);
    if unsafe { MoveFileExW(old.as_ptr(), new.as_ptr(), MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH) } == 0 {
      let _ = std::fs::remove_file(&temporary);
      return Err(StorageError::Io);
    }
    Ok(())
  }
}

#[cfg(windows)]
use platform::{known_local_app_data, read_file_checked, atomic_replace_config};

impl super::worker::ConfigStorage for SecureStore {
  fn persist(&self, config: &BotConfig) -> bool {
    let Ok(state) = self.state.lock() else { return false; };
    let Some(mut document) = state.as_ref().cloned() else { return false; };
    drop(state);
    document.config = config.clone();
    self.persist(&document).is_ok()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn missing_store_default_is_disabled_without_creation() {
    #[cfg(windows)]
    {
      let root = std::env::temp_dir().join(format!("andromeda-discordbridge-missing-{}", std::process::id()));
      let _ = std::fs::remove_dir_all(&root);
      let store = SecureStore::from_scratch_root(root.clone());
      let config = store.load_or_default(42).unwrap();
      assert!(!config.enabled);
      assert_eq!(config.owner_id.get(), 42);
      assert!(!root.exists());
    }
  }

  #[cfg(windows)]
  #[test]
  fn synthetic_plaintext_document_round_trip_has_only_webhook_ids() {
    let root = std::env::temp_dir().join(format!("andromeda-discordbridge-roundtrip-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let store = SecureStore::from_scratch_root(root.clone());
    let config = BotConfig::new(42).unwrap();
    let mut webhook_ids = BTreeMap::new();
    webhook_ids.insert("chat".to_owned(), 7);
    let document = StoredBotConfig::new("synthetic-bot-token", config, webhook_ids).unwrap();
    store.persist(&document).unwrap();
    let mut loaded = store.load().unwrap();
    assert_eq!(loaded.bot_token(), "synthetic-bot-token");
    assert_eq!(loaded.webhook_ids().collect::<Vec<_>>(), vec![("chat", 7)]);
    let first_bytes = std::fs::read(root.join(CONFIG_NAME)).unwrap();
    assert!(first_bytes.windows(b"synthetic-webhook-token".len()).all(|window| window != b"synthetic-webhook-token"));
    assert!(!first_bytes.windows(b"webhook_tokens".len()).any(|window| window == b"webhook_tokens"));
    loaded.config.owner_id = std::num::NonZeroU64::new(99).unwrap();
    store.persist(&loaded).unwrap();
    let second_bytes = std::fs::read(root.join(CONFIG_NAME)).unwrap();
    assert_ne!(first_bytes, second_bytes);
    let mutated = store.load().unwrap();
    assert_eq!(mutated.config.owner_id.get(), 99);
    assert_eq!(mutated.webhook_ids().collect::<Vec<_>>(), vec![("chat", 7)]);
    let _ = std::fs::remove_dir_all(root);
  }

  #[cfg(windows)]
  #[test]
  fn corrupt_config_fails_closed_and_oversize_write_preserves_bytes() {
    let root = std::env::temp_dir().join(format!("andromeda-discordbridge-corrupt-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let store = SecureStore::from_scratch_root(root.clone());
    let document = StoredBotConfig::new("synthetic-bot-token", BotConfig::new(42).unwrap(), BTreeMap::new()).unwrap();
    store.persist(&document).unwrap();
    let path = root.join(CONFIG_NAME);
    let committed = std::fs::read(&path).unwrap();
    std::fs::write(&path, b"not-json").unwrap();
    assert!(matches!(store.load(), Err(StorageError::InvalidConfig)));
    std::fs::write(&path, &committed).unwrap();

    let mut oversized_config = BotConfig::new(42).unwrap();
    for index in 0..2000 {
      oversized_config.channel_mappings.insert(format!("channel-{index}"), "x".repeat(128));
    }
    let oversized = StoredBotConfig::new("synthetic-bot-token", oversized_config, BTreeMap::new()).unwrap();
    assert!(matches!(store.persist(&oversized), Err(StorageError::TooLarge)));
    assert_eq!(std::fs::read(&path).unwrap(), committed);
    let _ = std::fs::remove_dir_all(root);
  }
}
