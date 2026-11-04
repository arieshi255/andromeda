use andromeda_richpresence_core::Config;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const MAX_CONFIG_BYTES: usize = 64 * 1024;
const MAX_PATH_BYTES: usize = 1024;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct AssetConfig {
  #[serde(default)]
  pub large_image: Option<String>,
  #[serde(default)]
  pub small_image: Option<String>
}

impl Default for AssetConfig {
  fn default() -> Self {
    Self {
      large_image: None,
      small_image: None
    }
  }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct PluginConfig {
  #[serde(default = "default_version")]
  pub version: u32,
  /// Deliberately empty: the user must enter the Discord application ID.
  #[serde(default)]
  pub app_id: String,
  #[serde(default)]
  pub assets: AssetConfig,
  // Retained only so older files remain readable.  The shared data service
  // owns game-data access; new files must not persist a private game path.
  #[serde(default, skip_serializing)]
  pub game_path: String,
  #[serde(default = "default_language")]
  pub language: String,
  #[serde(default)]
  pub policy: Config
}

const fn default_version() -> u32 {
  1
}
fn default_language() -> String {
  "English".to_owned()
}

impl Default for PluginConfig {
  fn default() -> Self {
    let mut policy = Config::default();
    // Ward/instance are optional ABI projections. Keep the generated default
    // useful when those projections are absent instead of inventing values.
    policy.large_image_text_template = "{location}".to_owned();
    Self {
      version: 1,
      app_id: String::new(),
      assets: AssetConfig::default(),
      game_path: String::new(),
      language: default_language(),
      policy
    }
  }
}

impl PluginConfig {
  pub fn validate(&self) -> Result<(), String> {
    if self.version != 1 {
      return Err(format!("unsupported Rich Presence config version {}", self.version));
    }
    self.policy.validate().map_err(|error| error.to_string())?;
    if !self.app_id.is_empty() && !valid_application_id(&self.app_id) {
      return Err("app_id must be a numeric Discord application ID".to_owned());
    }
    for asset in [&self.assets.large_image, &self.assets.small_image] {
      if asset
        .as_ref()
        .is_some_and(|value| value.len() > 128 || value.is_empty())
      {
        return Err("asset keys must be non-empty and at most 128 bytes".to_owned());
      }
    }
    if self.game_path.len() > MAX_PATH_BYTES {
      return Err("game_path is too long".to_owned());
    }
    if parse_language(&self.language).is_none() {
      return Err(format!("unsupported game-data language {:?}", self.language));
    }
    Ok(())
  }

  pub fn publishing_ready(&self) -> bool {
    valid_application_id(&self.app_id) && self.validate().is_ok()
  }
}

fn valid_application_id(value: &str) -> bool {
  (17..=20).contains(&value.len()) &&
    value.bytes().all(|byte| byte.is_ascii_digit()) &&
    value.bytes().any(|byte| byte != b'0')
}

/// Parse the shared service language IDs.  IDs 0..=7 are the only supported
/// values; the legacy/Taiwanese ID 8 is intentionally unsupported.
pub fn parse_language(value: &str) -> Option<u32> {
  match value.trim().to_ascii_lowercase().as_str() {
    "none" => Some(0),
    "japanese" | "ja" => Some(1),
    "english" | "en" => Some(2),
    "german" | "de" => Some(3),
    "french" | "fr" => Some(4),
    "chinesesimplified" | "zh-cn" => Some(5),
    "chinesetraditional" | "zh-tw" => Some(6),
    "korean" | "ko" => Some(7),
    // ID 8 was a legacy reader value, not a shared-service language.
    "traditionalchinese" => None,
    _ => None
  }
}

pub fn config_path() -> Option<PathBuf> {
  let root = std::env::var_os("APPDATA")
    .or_else(|| std::env::var_os("LOCALAPPDATA"))
    .map(PathBuf::from)
    .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
  Some(root.join("Andromeda").join("RichPresence").join("config.json"))
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LoadResult {
  Missing,
  Loaded(PluginConfig),
  Invalid(String),
  FutureVersion(u32)
}

pub fn load(path: &Path) -> LoadResult {
  let bytes = match fs::read(path) {
    Ok(bytes) => bytes,
    Err(error) if error.kind() == io::ErrorKind::NotFound => return LoadResult::Missing,
    Err(error) => return LoadResult::Invalid(error.to_string())
  };
  if bytes.len() > MAX_CONFIG_BYTES {
    return LoadResult::Invalid("config file exceeds the bounded 64 KiB limit".to_owned());
  }
  let value: serde_json::Value = match serde_json::from_slice(&bytes) {
    Ok(value) => value,
    Err(error) => return LoadResult::Invalid(error.to_string())
  };
  if let Some(version) = value.get("version").and_then(serde_json::Value::as_u64) {
    if version > 1 {
      return LoadResult::FutureVersion(version as u32);
    }
  }
  match serde_json::from_value::<PluginConfig>(value) {
    Ok(config) => match config.validate() {
      Ok(()) => LoadResult::Loaded(config),
      Err(error) => LoadResult::Invalid(error)
    },
    Err(error) => LoadResult::Invalid(error.to_string())
  }
}

pub fn save(path: &Path, config: &PluginConfig) -> io::Result<()> {
  config.validate().map_err(io::Error::other)?;
  let parent = path
    .parent()
    .ok_or_else(|| io::Error::other("config path has no parent"))?;
  fs::create_dir_all(parent)?;
  let temporary = path.with_extension("json.tmp");
  let text = serde_json::to_vec_pretty(config).map_err(io::Error::other)?;
  if text.len() > MAX_CONFIG_BYTES {
    return Err(io::Error::other("config exceeds the bounded 64 KiB limit"));
  }
  fs::write(&temporary, text)?;
  replace_file(&temporary, path)
}

#[cfg(not(windows))]
fn replace_file(temporary: &Path, destination: &Path) -> io::Result<()> {
  fs::rename(temporary, destination)
}

#[cfg(windows)]
fn replace_file(temporary: &Path, destination: &Path) -> io::Result<()> {
  use std::os::windows::ffi::OsStrExt;
  use windows_sys::Win32::Storage::FileSystem::{
    MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW, ReplaceFileW
  };
  let mut source: Vec<u16> = temporary.as_os_str().encode_wide().collect();
  let mut target: Vec<u16> = destination.as_os_str().encode_wide().collect();
  source.push(0);
  target.push(0);
  let replaced = unsafe {
    ReplaceFileW(
      target.as_ptr(),
      source.as_ptr(),
      std::ptr::null(),
      0,
      std::ptr::null_mut(),
      std::ptr::null()
    )
  };
  if replaced != 0 {
    return Ok(());
  }
  let moved = unsafe {
    MoveFileExW(
      source.as_ptr(),
      target.as_ptr(),
      MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH
    )
  };
  if moved != 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
}
