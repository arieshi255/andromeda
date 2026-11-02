use std::{fs, io::Write};

use log::{error, info};
use serde::{Deserialize, Serialize};

use crate::config::ui_shortcut::UiShortcut;
use crate::errors::AndromedaError;

#[derive(Default, Debug, Serialize, Deserialize)]
pub struct AndromedaPlugin {
  enabled: bool,
  name: String,
  id: String
}

/// The installation tuple used when authorizing a native plugin message route.
/// These values are intentionally not display labels: the loader compares all
/// three fields exactly after it has canonicalized the discovered paths.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct PluginMessageInstallation {
  #[serde(rename = "manifestId", default)]
  pub manifest_id: String,
  #[serde(rename = "manifestPath", default)]
  pub manifest_path: std::path::PathBuf,
  #[serde(rename = "binaryPath", default)]
  pub binary_path: std::path::PathBuf
}

/// One host-owned publisher route.  A route is usable only when `publish` is
/// explicitly true and its selected receiver is present with `receive` true.
/// Duplicate publisher tuples are rejected by the loader rather than resolved
/// by ordering.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct PluginMessageRoute {
  pub publisher: PluginMessageInstallation,
  #[serde(default)]
  pub publish: bool,
  #[serde(default)]
  pub receiver: Option<PluginMessageInstallation>,
  #[serde(default)]
  pub receive: bool
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AndromedaConfig {
  #[serde(rename = "devBuild")]
  dev_build: bool,
  #[serde(rename = "latestVersion")]
  latest_version: String,
  #[serde(rename = "checkForUpdates")]
  check_for_updates: bool,
  #[serde(rename = "plugins")]
  plugins: Vec<AndromedaPlugin>,
  #[serde(rename = "seenPlugins")]
  seen_plugins: Vec<String>,
  #[serde(rename = "uiShortcut", default)]
  ui_shortcut: UiShortcut,
  #[serde(rename = "overrideHostCursor", default = "default_override_host_cursor")]
  override_host_cursor: bool,
  #[serde(rename = "pluginMessages", default)]
  plugin_messages: Vec<PluginMessageRoute>
}

fn default_override_host_cursor() -> bool {
  true
}

impl Default for AndromedaConfig {
  fn default() -> Self {
    Self {
      dev_build: true,
      latest_version: "0.0.1".to_string(),
      check_for_updates: true,
      plugins: Default::default(),
      seen_plugins: Default::default(),
      ui_shortcut: UiShortcut::default(),
      override_host_cursor: true,
      plugin_messages: Vec::new()
    }
  }
}

impl AndromedaConfig {
  pub fn ui_shortcut(&self) -> &UiShortcut {
    &self.ui_shortcut
  }

  pub fn override_host_cursor(&self) -> bool {
    self.override_host_cursor
  }

  pub fn plugin_messages(&self) -> &[PluginMessageRoute] {
    &self.plugin_messages
  }
}

pub fn get_andromeda_loader_path(config: AndromedaConfig) -> Option<std::path::PathBuf> {
  get_andromeda_config_path().map(|path| {
    path
      .join("loader")
      .join(if config.dev_build { "dev".into() } else { config.latest_version })
  })
}

pub fn get_andromeda_log_path() -> Option<std::path::PathBuf> {
  let path = get_andromeda_config_path().map(|c| c.join("logs"))?;
  fs::create_dir_all(&path).ok()?;
  Some(path)
}

pub fn get_andromeda_config_path() -> Option<std::path::PathBuf> {
  let path = dirs::config_dir().map(|dir| dir.join("Andromeda").to_path_buf());
  if let Some(ref andromeda_path) = path {
    fs::create_dir_all(andromeda_path).ok()?
  }
  path
}

pub fn get_andromeda_config() -> Option<AndromedaConfig> {
  if let Some(andromeda_path) = get_andromeda_config_path() &&
    let Ok(true) = fs::exists(andromeda_path.join("andromeda_config.json"))
  {
    let file = fs::File::open(andromeda_path.join("andromeda_config.json")).ok()?;
    return match serde_json::from_reader(file) {
      Ok(config) => Some(config),
      Err(error) => {
        error!("Failed to parse Andromeda configuration: {error}");
        None
      }
    };
  }
  None
}

pub fn create_andromeda_config() -> Result<AndromedaConfig, AndromedaError> {
  if let Some(andromeda_path) = get_andromeda_config_path() {
    let file_path = andromeda_path.join("andromeda_config.json");
    fs::create_dir_all(&andromeda_path)?;
    if let Ok(false) = fs::exists(&file_path) {
      info!("File path: {}", file_path.to_str().unwrap());
      let mut file = fs::File::create(file_path)?;
      let default_config = serde_json::to_string_pretty(&AndromedaConfig::default())?;
      file.write_all(default_config.as_bytes())?;
    }
  }

  Ok(AndromedaConfig::default())
}

#[cfg(test)]
mod tests {
  use super::AndromedaConfig;
  use crate::config::UiShortcut;
  use serde_json::{Value, json};

  fn legacy_config() -> &'static str {
    r#"{
      "devBuild": false,
      "latestVersion": "1.2.3",
      "checkForUpdates": false,
      "plugins": [{"enabled": true, "name": "Legacy", "id": "legacy.plugin"}],
      "seenPlugins": ["legacy.plugin"]
    }"#
  }

  #[test]
  fn default_and_missing_shortcut_serialize_as_f12() {
    let default_value = serde_json::to_value(AndromedaConfig::default()).unwrap();
    assert_eq!(default_value["uiShortcut"], "F12");
    assert_eq!(default_value["overrideHostCursor"], true);

    let config: AndromedaConfig = serde_json::from_str(legacy_config()).unwrap();
    assert_eq!(config.ui_shortcut(), &UiShortcut::default());
    let value = serde_json::to_value(config).unwrap();
    assert_eq!(value["devBuild"], false);
    assert_eq!(value["latestVersion"], "1.2.3");
    assert_eq!(value["checkForUpdates"], false);
    assert_eq!(value["plugins"][0]["id"], "legacy.plugin");
    assert_eq!(value["seenPlugins"][0], "legacy.plugin");
    assert_eq!(value["uiShortcut"], "F12");
    assert_eq!(value["overrideHostCursor"], true);
  }

  #[test]
  fn custom_shortcut_round_trips_with_canonical_modifiers() {
    let mut value: Value = serde_json::from_str(legacy_config()).unwrap();
    value["uiShortcut"] = json!("shift+alt+ctrl+f10");
    let config: AndromedaConfig = serde_json::from_value(value).unwrap();
    assert_eq!(config.ui_shortcut().virtual_key(), 0x79);
    assert!(config.ui_shortcut().ctrl());
    assert!(config.ui_shortcut().alt());
    assert!(config.ui_shortcut().shift());
    assert_eq!(
      serde_json::to_value(config).unwrap()["uiShortcut"],
      "Ctrl+Alt+Shift+F10"
    );
  }

  #[test]
  fn invalid_shortcut_does_not_deserialize_as_default() {
    let mut value: Value = serde_json::from_str(legacy_config()).unwrap();
    value["uiShortcut"] = json!("Win+F12");
    assert!(serde_json::from_value::<AndromedaConfig>(value).is_err());
  }
}
