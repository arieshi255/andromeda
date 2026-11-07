use std::{
  collections::BTreeMap,
  path::{Component, Path, PathBuf}
};

use semver::{Version, VersionReq};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct RequiredInterface {
  pub(crate) name: String,
  pub(crate) major: u32,
  pub(crate) min_minor: u32,
  pub(crate) min_size: u32
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct GameConstraint {
  #[serde(default)]
  pub(crate) name: Option<String>,
  #[serde(default)]
  pub(crate) id: Option<String>,
  #[serde(default)]
  pub(crate) version: Option<String>,
  #[serde(default)]
  pub(crate) fingerprint: Option<String>
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct PluginManifest {
  pub(crate) id: String,
  pub(crate) binary: PathBuf,
  pub(crate) abi_major: u32,
  /// Request the conservative native hot-replacement path when supported.
  /// Missing fields retain the safe restart-only behavior.
  #[serde(default)]
  pub(crate) hot_update: bool,
  #[serde(default)]
  pub(crate) name: Option<String>,
  #[serde(default)]
  pub(crate) description: Option<String>,
  #[serde(default)]
  pub(crate) logo: Option<PathBuf>,
  #[serde(default)]
  pub(crate) required_interfaces: Vec<RequiredInterface>,
  #[serde(default)]
  pub(crate) games: Option<Vec<GameConstraint>>,
  #[serde(default)]
  pub(crate) fingerprint: Option<String>,
  #[serde(default)]
  pub(crate) version: Option<Version>,
  #[serde(default)]
  pub(crate) dependencies: BTreeMap<String, VersionReq>
}

impl PluginManifest {
  /// Validate the stricter form required for repository-managed packages.
  pub(crate) fn validate_managed(&self) -> Result<(), String> {
    validate_id(&self.id)?;
    if self.abi_major != 1 {
      return Err(format!(
        "plugin {} declares unsupported ABI major {}",
        self.id, self.abi_major
      ));
    }
    if self.version.is_none() {
      return Err(format!("managed plugin {} must declare a version", self.id));
    }
    validate_local_path(&self.binary, "binary")?;
    if let Some(logo) = &self.logo {
      validate_local_path(logo, "logo")?;
    }
    for dependency in self.dependencies.keys() {
      validate_id(dependency).map_err(|error| format!("dependency {dependency}: {error}"))?;
    }
    Ok(())
  }

  pub(crate) fn validate_unmanaged(&self) -> Result<(), String> {
    validate_id(&self.id)?;
    validate_local_path(&self.binary, "binary")?;
    if let Some(logo) = &self.logo {
      validate_local_path(logo, "logo")?;
    }
    Ok(())
  }

  pub(crate) fn managed_version(&self) -> Result<&Version, String> {
    self
      .version
      .as_ref()
      .ok_or_else(|| format!("plugin {} has no managed version", self.id))
  }
}

pub(crate) fn validate_id(id: &str) -> Result<(), String> {
  if id.is_empty() || id.len() > 128 {
    return Err("plugin ID must be 1..=128 characters".to_string());
  }
  if !id
    .bytes()
    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'.' | b'-' | b'_'))
  {
    return Err(format!("plugin ID {id:?} contains an invalid character"));
  }
  if id
    .as_bytes()
    .first()
    .is_some_and(|byte| !byte.is_ascii_lowercase() && !byte.is_ascii_digit()) ||
    id.as_bytes()
      .last()
      .is_some_and(|byte| !byte.is_ascii_lowercase() && !byte.is_ascii_digit())
  {
    return Err(format!("plugin ID {id:?} may not start or end with punctuation"));
  }
  if id.split(['.', '-', '_']).any(is_reserved_windows_component) {
    return Err(format!("plugin ID {id:?} contains a reserved Windows component"));
  }
  Ok(())
}

pub(crate) fn validate_local_path(path: &Path, label: &str) -> Result<(), String> {
  let text = path.to_str().ok_or_else(|| format!("{label} path is not UTF-8"))?;
  if text.is_empty() ||
    text.contains('\0') ||
    text.contains('\\') ||
    text.contains(':') ||
    text.contains("//") ||
    text.ends_with('/')
  {
    return Err(format!("{label} path is not a portable relative path"));
  }
  if path.is_absolute() {
    return Err(format!("{label} path must be relative"));
  }
  let mut normal = false;
  for component in path.components() {
    match component {
      Component::Normal(value) => {
        let component = value.to_str().ok_or_else(|| format!("{label} path is not UTF-8"))?;
        if component.is_empty() ||
          component.ends_with(' ') ||
          component.ends_with('.') ||
          is_reserved_windows_component(component)
        {
          return Err(format!("{label} path contains an unsafe component"));
        }
        normal = true;
      }
      _ => return Err(format!("{label} path contains a non-normal component"))
    }
  }
  normal.then_some(()).ok_or_else(|| format!("{label} path is empty"))
}

pub(crate) fn is_reserved_windows_component(component: &str) -> bool {
  let stem = component.split('.').next().unwrap_or(component).to_ascii_lowercase();
  matches!(stem.as_str(), "con" | "prn" | "aux" | "nul") ||
    stem
      .strip_prefix("com")
      .is_some_and(|number| matches!(number, "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9")) ||
    stem
      .strip_prefix("lpt")
      .is_some_and(|number| matches!(number, "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9"))
}

#[cfg(test)]
mod tests {
  use super::*;

  fn manifest(id: &str) -> PluginManifest {
    PluginManifest {
      id: id.to_string(),
      binary: PathBuf::from("bin/plugin.dll"),
      abi_major: 1,
      hot_update: false,
      name: None,
      description: None,
      logo: None,
      required_interfaces: Vec::new(),
      games: None,
      fingerprint: None,
      version: Some(Version::new(1, 0, 0)),
      dependencies: BTreeMap::new()
    }
  }

  #[test]
  fn ids_and_paths_are_portable() {
    assert!(validate_id("sample.plugin_1").is_ok());
    assert!(validate_id(".sample").is_err());
    assert!(validate_id("sample/").is_err());
    assert!(validate_id("con.plugin").is_err());
    assert!(validate_local_path(Path::new("bin\\plugin.dll"), "binary").is_err());
    assert!(validate_local_path(Path::new("../plugin.dll"), "binary").is_err());
    assert!(manifest("sample").validate_managed().is_ok());
  }

  #[test]
  fn omitted_hot_update_defaults_to_restart_only() {
    let manifest: PluginManifest =
      serde_json::from_str(r#"{"id":"sample","binary":"plugin.dll","abi_major":1}"#).unwrap();
    assert!(!manifest.hot_update);
  }
}
