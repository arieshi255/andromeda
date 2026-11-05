use std::collections::BTreeSet;

use semver::{Version, VersionReq};
use serde::Deserialize;

use super::manifest::PluginManifest;

pub(crate) const MAX_RELEASES_PER_REPOSITORY: usize = 512;
pub(crate) const CATALOG_SCHEMA_VERSION: u32 = 1;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CatalogRelease {
  pub(crate) manifest: PluginManifest,
  pub(crate) download_url: String,
  pub(crate) sha256: String,
  pub(crate) repository_url: String
}

impl CatalogRelease {
  pub(crate) fn id(&self) -> &str {
    &self.manifest.id
  }

  pub(crate) fn version(&self) -> &Version {
    self.manifest.version.as_ref().expect("catalog release is validated")
  }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RepositoryCatalog {
  pub(crate) repository_url: String,
  pub(crate) releases: Vec<CatalogRelease>
}

#[derive(Deserialize)]
struct RepositoryFile {
  schema_version: u32,
  plugins: Vec<ReleaseFile>
}

#[derive(Deserialize)]
struct ReleaseFile {
  #[serde(flatten)]
  manifest: PluginManifest,
  download_url: String,
  sha256: String
}

pub(crate) fn parse_repository(repository_url: impl Into<String>, bytes: &[u8]) -> Result<RepositoryCatalog, String> {
  let repository_url = repository_url.into();
  if repository_url.is_empty() {
    return Err("repository URL must not be empty".to_string());
  }
  let file: RepositoryFile = serde_json::from_slice(bytes).map_err(|error| format!("repository JSON: {error}"))?;
  if file.schema_version != CATALOG_SCHEMA_VERSION {
    return Err(format!("unsupported repository schema version {}", file.schema_version));
  }
  if file.plugins.len() > MAX_RELEASES_PER_REPOSITORY {
    return Err(format!(
      "repository contains more than {MAX_RELEASES_PER_REPOSITORY} releases"
    ));
  }
  let mut seen = BTreeSet::new();
  let mut releases = Vec::with_capacity(file.plugins.len());
  for release in file.plugins {
    release.manifest.validate_managed()?;
    let version = release.manifest.managed_version()?.clone();
    if !seen.insert((release.manifest.id.clone(), version.to_string())) {
      return Err(format!("repository repeats release {}@{version}", release.manifest.id));
    }
    if release.download_url.is_empty() {
      return Err(format!(
        "release {}@{version} has an empty download URL",
        release.manifest.id
      ));
    }
    if release.sha256.len() != 64 || !release.sha256.bytes().all(|byte| byte.is_ascii_hexdigit()) {
      return Err(format!(
        "release {}@{version} has an invalid SHA-256",
        release.manifest.id
      ));
    }
    releases.push(CatalogRelease {
      manifest: release.manifest,
      download_url: release.download_url,
      sha256: release.sha256.to_ascii_lowercase(),
      repository_url: repository_url.clone()
    });
  }
  Ok(RepositoryCatalog {
    repository_url,
    releases
  })
}

pub(crate) fn exact_requirement(version: &Version) -> VersionReq {
  VersionReq::parse(&format!("={version}")).expect("rendered semver is valid")
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn permits_multiple_versions_but_rejects_duplicate_release() {
    let one = format!(
      r#"{{"schema_version":1,"plugins":[{{"id":"sample","binary":"plugin.dll","abi_major":1,"version":"1.0.0","download_url":"https://example.test/one.zip","sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}},{{"id":"sample","binary":"plugin.dll","abi_major":1,"version":"2.0.0","download_url":"https://example.test/two.zip","sha256":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"}}]}}"#
    );
    assert_eq!(
      parse_repository("https://repo.test", one.as_bytes())
        .unwrap()
        .releases
        .len(),
      2
    );
    let duplicate = r#"{"schema_version":1,"plugins":[{"id":"sample","binary":"plugin.dll","abi_major":1,"version":"1.0.0","download_url":"https://example.test/one.zip","sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"},{"id":"sample","binary":"plugin.dll","abi_major":1,"version":"1.0.0","download_url":"https://example.test/two.zip","sha256":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"}]}"#;
    assert!(parse_repository("https://repo.test", duplicate.as_bytes()).is_err());
  }
}
