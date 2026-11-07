use std::{
  collections::{BTreeMap, BTreeSet},
  fs::{self, File, OpenOptions},
  io::{Cursor, Read, Write},
  path::{Path, PathBuf},
  sync::atomic::{AtomicU64, Ordering},
  time::{SystemTime, UNIX_EPOCH}
};

use semver::Version;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use zip::ZipArchive;

use super::{
  catalog::CatalogRelease,
  manifest::{is_reserved_windows_component, validate_id, validate_local_path, PluginManifest}
};

const MAX_COMPRESSED_BYTES: u64 = 64 * 1024 * 1024;
const MAX_EXPANDED_BYTES: u64 = 256 * 1024 * 1024;
const MAX_ARCHIVE_BYTES: usize = MAX_COMPRESSED_BYTES as usize;
const MAX_ENTRIES: usize = 2048;
const ACTIVE_FILE: &str = "active.json";
const RECEIPT_FILE: &str = ".installed.json";
const LOCK_FILE: &str = ".active.lock";
static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(1);

#[cfg(test)]
static FORCED_TEMP_NAME: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
#[cfg(test)]
static FORCE_REPLACE_TARGET: std::sync::Mutex<Option<PathBuf>> = std::sync::Mutex::new(None);

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub(crate) struct ActiveEntry {
  pub(crate) version: Version,
  pub(crate) repository_url: String
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(transparent)]
pub(crate) struct ActiveMap {
  plugins: BTreeMap<String, ActiveEntry>
}

impl ActiveMap {
  pub(crate) fn new(entries: BTreeMap<String, ActiveEntry>) -> Result<Self, String> {
    let map = Self { plugins: entries };
    map.validate()?;
    Ok(map)
  }

  pub(crate) fn entries(&self) -> &BTreeMap<String, ActiveEntry> {
    &self.plugins
  }

  pub(crate) fn insert(&mut self, id: String, entry: ActiveEntry) -> Result<(), String> {
    validate_id(&id)?;
    if entry.repository_url.is_empty() {
      return Err("active selection has an empty repository URL".to_string());
    }
    self.plugins.insert(id, entry);
    Ok(())
  }

  fn validate(&self) -> Result<(), String> {
    for (id, entry) in &self.plugins {
      validate_id(id)?;
      if entry.repository_url.is_empty() {
        return Err(format!("active selection {id} has an empty repository URL"));
      }
    }
    Ok(())
  }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub(crate) struct InstallReceipt {
  pub(crate) id: String,
  pub(crate) version: Version,
  pub(crate) sha256: String,
  pub(crate) size: u64,
  pub(crate) download_url: String,
  pub(crate) repository_url: String
}

#[derive(Clone, Debug)]
pub(crate) struct InstalledPackage {
  pub(crate) id: String,
  pub(crate) version: Version,
  pub(crate) manifest: PluginManifest,
  pub(crate) receipt: InstallReceipt,
  pub(crate) root: PathBuf
}

/// A managed manifest selected by the atomic active map.  Discovery never
/// scans inactive version directories; this is the loader-facing boundary.
#[derive(Clone, Debug)]
pub(crate) struct ActiveManifest {
  pub(crate) id: String,
  pub(crate) version: Version,
  pub(crate) manifest_path: PathBuf,
  pub(crate) manifest: PluginManifest,
  pub(crate) repository_url: String,
  pub(crate) receipt: InstallReceipt
}

#[derive(Debug)]
pub(crate) struct PreparedPackage {
  release: CatalogRelease,
  staged_root: Option<PathBuf>
}

impl PreparedPackage {
  pub(crate) fn release(&self) -> &CatalogRelease {
    &self.release
  }
}

pub(crate) struct PackageStore {
  root: PathBuf
}

impl PackageStore {
  pub(crate) fn new(root: impl Into<PathBuf>) -> Self {
    Self { root: root.into() }
  }

  pub(crate) fn root(&self) -> &Path {
    &self.root
  }

  pub(crate) fn load_active(&self) -> Result<ActiveMap, String> {
    let path = self.root.join(ACTIVE_FILE);
    reject_links_within(&self.root, &path)?;
    reject_symlink(&path)?;
    let bytes = match fs::read(&path) {
      Ok(bytes) => bytes,
      Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(ActiveMap::default()),
      Err(error) => return Err(format!("read active selection: {error}"))
    };
    let map: ActiveMap = serde_json::from_slice(&bytes).map_err(|error| format!("active selection JSON: {error}"))?;
    map.validate()?;
    Ok(map)
  }

  pub(crate) fn read_installed_manifests(&self) -> Result<BTreeMap<String, InstalledPackage>, String> {
    let mut installed = BTreeMap::new();
    reject_links_within(&self.root, &self.root)?;
    let root = match fs::read_dir(&self.root) {
      Ok(entries) => entries,
      Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(installed),
      Err(error) => return Err(format!("read package root: {error}"))
    };
    for id_entry in root {
      let id_entry = id_entry.map_err(|error| format!("read package directory: {error}"))?;
      let id_path = id_entry.path();
      if id_path.file_name().is_some_and(|name| name == ACTIVE_FILE) ||
        id_path.file_name().is_some_and(|name| name == ".staging") ||
        id_path.file_name().is_some_and(|name| name == LOCK_FILE) ||
        id_path
          .file_name()
          .is_some_and(|name| name.to_string_lossy().starts_with(".active.json."))
      {
        continue;
      }
      reject_symlink(&id_path)?;
      if !id_path.is_dir() {
        continue;
      }
      let id = id_path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| "package ID directory is not UTF-8".to_string())?
        .to_string();
      validate_id(&id)?;
      for version_entry in fs::read_dir(&id_path).map_err(|error| format!("read versions for {id}: {error}"))? {
        let version_entry = version_entry.map_err(|error| format!("read package version: {error}"))?;
        let version_path = version_entry.path();
        reject_symlink(&version_path)?;
        if !version_path.is_dir() {
          continue;
        }
        let version_text = version_path
          .file_name()
          .and_then(|name| name.to_str())
          .ok_or_else(|| format!("version directory for {id} is not UTF-8"))?;
        let version = Version::parse(version_text)
          .map_err(|error| format!("invalid installed version {id}/{version_text}: {error}"))?;
        let manifest = read_manifest(&self.root, &version_path)?;
        manifest.validate_managed()?;
        if manifest.id != id || manifest.version.as_ref() != Some(&version) {
          return Err(format!("installed manifest does not match {id}/{version}"));
        }
        let receipt = read_receipt(&self.root, &version_path)?;
        validate_receipt(&receipt, &id, &version)?;
        ensure_binary(&self.root, &version_path, &manifest)?;
        let key = format!("{id}@{version}");
        if installed
          .insert(
            key.clone(),
            InstalledPackage {
              id: id.clone(),
              version,
              manifest,
              receipt,
              root: version_path
            }
          )
          .is_some()
        {
          return Err(format!("duplicate installed package {key}"));
        }
      }
    }
    Ok(installed)
  }

  /// Resolve exactly the managed versions named by active.json.  Inactive
  /// directories, staging directories, and arbitrary version directories are
  /// intentionally invisible to this API.
  pub(crate) fn discover_active_manifests(&self) -> Result<Vec<ActiveManifest>, String> {
    let active = self.load_active()?;
    let mut selected = Vec::with_capacity(active.entries().len());
    for (id, entry) in active.entries() {
      let version_root = self.root.join(id).join(entry.version.to_string());
      reject_links_within(&self.root, &version_root)?;
      reject_symlink(&version_root)?;
      if !version_root.is_dir() {
        return Err(format!("active selection {id}@{} is not installed", entry.version));
      }
      let manifest_path = version_root.join("plugin.json");
      let manifest = read_manifest(&self.root, &version_root)?;
      manifest.validate_managed()?;
      if manifest.id != *id || manifest.version.as_ref() != Some(&entry.version) {
        return Err(format!("active manifest does not match {id}@{}", entry.version));
      }
      let receipt = read_receipt(&self.root, &version_root)?;
      validate_receipt(&receipt, id, &entry.version)?;
      if receipt.repository_url != entry.repository_url {
        return Err(format!("active provenance does not match {id}@{}", entry.version));
      }
      ensure_binary(&self.root, &version_root, &manifest)?;
      selected.push(ActiveManifest {
        id: id.clone(),
        version: entry.version.clone(),
        manifest_path,
        manifest,
        repository_url: entry.repository_url.clone(),
        receipt
      });
    }
    Ok(selected)
  }

  /// Return only the selected plugin.json paths, in deterministic ID order.
  pub(crate) fn discover_active_manifest_paths(&self) -> Result<Vec<PathBuf>, String> {
    Ok(
      self
        .discover_active_manifests()?
        .into_iter()
        .map(|selected| selected.manifest_path)
        .collect()
    )
  }

  /// Download, hash-check, validate, and extract one release into a private
  /// staging directory.  Existing immutable versions are only reused after
  /// their exact manifest has been read and checked.
  pub(crate) fn prepare_package<F>(&self, release: &CatalogRelease, get: F) -> Result<PreparedPackage, String>
  where
    F: Fn(&str) -> Result<Vec<u8>, String>
  {
    release.manifest.validate_managed()?;
    let destination = self.root.join(&release.manifest.id).join(release.version().to_string());
    reject_links_within(&self.root, &destination)?;
    if path_exists(&destination) {
      return self.reuse_existing(release, &destination);
    }
    let bytes = get(&release.download_url).map_err(|error| format!("download {}: {error}", release.download_url))?;
    self.prepare_bytes(release, &bytes)
  }

  /// Publish all prepared immutable versions, then replace the complete
  /// active selection in one atomic file operation.  A failed replacement
  /// never changes an existing active.json; staged/orphaned versions are safe.
  pub(crate) fn publish(
    &self,
    packages: Vec<PreparedPackage>,
    expected: &ActiveMap,
    final_map: &ActiveMap
  ) -> Result<(), String> {
    let _lock = self.acquire_lock()?;
    let current = self.load_active()?;
    if current != *expected {
      return Err("active selection changed while the package transaction was prepared".to_string());
    }
    final_map.validate()?;
    self.validate_final_map(&packages, final_map)?;
    for package in packages {
      let version = package.release.manifest.managed_version()?;
      let destination = self.root.join(&package.release.manifest.id).join(version.to_string());
      reject_links_within(&self.root, &destination)?;
      if path_exists(&destination) {
        if let Some(staging) = package.staged_root {
          let _ = fs::remove_dir_all(staging);
          return Err(format!(
            "refusing to overwrite immutable package {}",
            destination.display()
          ));
        }
        self.reuse_existing(&package.release, &destination)?;
        continue;
      }
      let Some(staging) = package.staged_root else {
        return Err(format!(
          "reused package disappeared before publish: {}",
          destination.display()
        ));
      };
      let parent = destination
        .parent()
        .ok_or_else(|| "package destination has no parent".to_string())?;
      reject_links_within(&self.root, parent)?;
      fs::create_dir_all(parent).map_err(|error| format!("create package parent: {error}"))?;
      fs::rename(&staging, &destination).map_err(|error| format!("publish {}: {error}", destination.display()))?;
    }
    self.write_active(final_map)
  }

  fn acquire_lock(&self) -> Result<StoreLock, String> {
    reject_links_within(&self.root, &self.root)?;
    fs::create_dir_all(&self.root).map_err(|error| format!("create package root: {error}"))?;
    reject_links_within(&self.root, &self.root)?;
    let path = self.root.join(LOCK_FILE);
    reject_links_within(&self.root, &path)?;
    let file = OpenOptions::new()
      .read(true)
      .write(true)
      .create(true)
      .open(&path)
      .map_err(|error| format!("open package store lock: {error}"))?;
    let lock = StoreLock::acquire(file)?;
    #[cfg(test)]
    if let Ok(marker) = std::env::var("ANDROMEDA_STORE_TEST_LOCK_MARKER") {
      let _ = File::create(marker);
    }
    #[cfg(test)]
    if let Some(milliseconds) = std::env::var("ANDROMEDA_STORE_TEST_HOLD_LOCK_MS")
      .ok()
      .and_then(|value| value.parse::<u64>().ok())
    {
      std::thread::sleep(std::time::Duration::from_millis(milliseconds));
    }
    Ok(lock)
  }

  fn validate_final_map(&self, packages: &[PreparedPackage], final_map: &ActiveMap) -> Result<(), String> {
    let mut prepared = BTreeMap::new();
    for package in packages {
      let release = &package.release;
      release.manifest.validate_managed()?;
      let key = (release.id().to_string(), release.version().clone());
      if prepared.insert(key.clone(), package).is_some() {
        return Err(format!("duplicate prepared package {}@{}", key.0, key.1));
      }
      let entry = final_map
        .entries()
        .get(&key.0)
        .ok_or_else(|| format!("prepared package {}@{} is not selected", key.0, key.1))?;
      if entry.version != key.1 || entry.repository_url != release.repository_url {
        return Err(format!(
          "prepared package {}@{} does not match final selection",
          key.0, key.1
        ));
      }
    }

    let mut manifests = BTreeMap::new();
    for (id, entry) in final_map.entries() {
      let version_root = self.root.join(id).join(entry.version.to_string());
      reject_links_within(&self.root, &version_root)?;
      let package = prepared.get(&(id.clone(), entry.version.clone()));
      if let Some(package) = package {
        if let Some(staging) = &package.staged_root {
          reject_links_within(&self.root, staging)?;
          validate_package_at(&self.root, staging, Some(&package.release), Some(entry), Some(id))?;
        }
      }
      if path_exists(&version_root) {
        validate_package_at(
          &self.root,
          &version_root,
          package.map(|value| &value.release),
          Some(entry),
          Some(id)
        )?;
      } else if package.and_then(|value| value.staged_root.as_ref()).is_none() {
        return Err(format!("active selection {id}@{} is not installed", entry.version));
      }
      let manifest = if let Some(package) = package {
        package.release.manifest.clone()
      } else {
        read_manifest(&self.root, &version_root)?
      };
      manifests.insert(id.clone(), manifest);
    }
    validate_dependency_graph(final_map, &manifests)
  }

  fn new_staging_path(&self) -> Result<PathBuf, String> {
    reject_links_within(&self.root, &self.root)?;
    let staging_root = self.root.join(".staging");
    reject_links_within(&self.root, &staging_root)?;
    reject_symlink(&staging_root)?;
    fs::create_dir_all(&staging_root).map_err(|error| format!("create staging root: {error}"))?;
    for _ in 0..16 {
      let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
      let candidate = staging_root.join(format!("package-{}-{sequence}", process_nonce()));
      match fs::create_dir(&candidate) {
        Ok(()) => return Ok(candidate),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
        Err(error) => return Err(format!("create staging directory: {error}"))
      }
    }
    Err("could not allocate a unique staging directory".to_string())
  }

  fn reuse_existing(&self, release: &CatalogRelease, destination: &Path) -> Result<PreparedPackage, String> {
    reject_links_within(&self.root, destination)?;
    reject_symlink(destination)?;
    if !destination.is_dir() {
      return Err(format!(
        "installed version path is not a directory: {}",
        destination.display()
      ));
    }
    let manifest = read_manifest(&self.root, destination)?;
    manifest.validate_managed()?;
    if manifest != release.manifest {
      return Err(format!(
        "existing {} does not match catalog manifest",
        destination.display()
      ));
    }
    let receipt = read_receipt(&self.root, destination)?;
    validate_receipt(&receipt, release.id(), release.version())?;
    let expected_receipt = receipt_for(release, receipt.size);
    if receipt != expected_receipt {
      return Err(format!(
        "existing {} is not the exact immutable catalog artifact",
        destination.display()
      ));
    }
    ensure_binary(&self.root, destination, &manifest)?;
    Ok(PreparedPackage {
      release: release.clone(),
      staged_root: None
    })
  }

  fn write_active(&self, active: &ActiveMap) -> Result<(), String> {
    let encoded = serde_json::to_vec_pretty(active).map_err(|error| format!("encode active selection: {error}"))?;
    let mut created = None;
    let mut file = None;
    for attempt in 0..32 {
      let candidate = if attempt == 0 {
        #[cfg(test)]
        if let Some(name) = FORCED_TEMP_NAME.lock().unwrap().clone() {
          self.root.join(name)
        } else {
          self.root.join(format!(
            ".{ACTIVE_FILE}.andromeda-{}-{}.tmp",
            process_nonce(),
            TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed)
          ))
        }
        #[cfg(not(test))]
        self.root.join(format!(
          ".{ACTIVE_FILE}.andromeda-{}-{}.tmp",
          process_nonce(),
          TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ))
      } else {
        self.root.join(format!(
          ".{ACTIVE_FILE}.andromeda-{}-{}-{attempt}.tmp",
          process_nonce(),
          TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ))
      };
      match OpenOptions::new().write(true).create_new(true).open(&candidate) {
        Ok(value) => {
          created = Some(candidate);
          file = Some(value);
          break;
        }
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
        Err(error) => return Err(format!("create active temporary: {error}"))
      }
    }
    let temp = created.ok_or_else(|| "could not allocate a unique active temporary".to_string())?;
    let result = (|| {
      let mut file = file.expect("created active temporary has a file handle");
      file
        .write_all(&encoded)
        .map_err(|error| format!("write active temporary: {error}"))?;
      file
        .sync_all()
        .map_err(|error| format!("sync active temporary: {error}"))?;
      drop(file);
      replace_file(&temp, &self.root.join(ACTIVE_FILE))
    })();
    if result.is_err() {
      let _ = fs::remove_file(&temp);
    }
    result
  }
}

struct StoreLock {
  file: File
}

impl StoreLock {
  fn acquire(file: File) -> Result<Self, String> {
    lock_file(&file)?;
    Ok(Self { file })
  }
}

impl Drop for StoreLock {
  fn drop(&mut self) {
    #[cfg(unix)]
    unlock_file(&self.file);
    // Windows releases the LockFileEx range when the owning handle closes.
  }
}

#[cfg(unix)]
fn lock_file(file: &File) -> Result<(), String> {
  use std::os::fd::AsRawFd;
  unsafe extern "C" {
    fn flock(fd: i32, operation: i32) -> i32;
  }
  const LOCK_EX: i32 = 2;
  const LOCK_NB: i32 = 4;
  loop {
    let result = unsafe { flock(file.as_raw_fd(), LOCK_EX | LOCK_NB) };
    if result == 0 {
      return Ok(());
    }
    let error = std::io::Error::last_os_error();
    if error.kind() == std::io::ErrorKind::WouldBlock {
      std::thread::sleep(std::time::Duration::from_millis(10));
      continue;
    }
    return Err(format!("acquire package store lock: {error}"));
  }
}

#[cfg(unix)]
fn unlock_file(file: &File) {
  use std::os::fd::AsRawFd;
  unsafe extern "C" {
    fn flock(fd: i32, operation: i32) -> i32;
  }
  const LOCK_UN: i32 = 8;
  let _ = unsafe { flock(file.as_raw_fd(), LOCK_UN) };
}

#[cfg(windows)]
fn lock_file(file: &File) -> Result<(), String> {
  use std::os::windows::io::AsRawHandle;
  #[repr(C)]
  struct Overlapped {
    internal: usize,
    internal_high: usize,
    offset: u32,
    offset_high: u32,
    event: *mut std::ffi::c_void
  }
  #[link(name = "kernel32")]
  unsafe extern "system" {
    fn LockFileEx(
      handle: *mut std::ffi::c_void,
      flags: u32,
      reserved: u32,
      low: u32,
      high: u32,
      overlapped: *mut Overlapped
    ) -> i32;
  }
  const LOCKFILE_EXCLUSIVE_LOCK: u32 = 0x2;
  const LOCKFILE_FAIL_IMMEDIATELY: u32 = 0x1;
  loop {
    let mut overlapped = Overlapped {
      internal: 0,
      internal_high: 0,
      offset: 0,
      offset_high: 0,
      event: std::ptr::null_mut()
    };
    let ok = unsafe {
      LockFileEx(
        file.as_raw_handle() as *mut std::ffi::c_void,
        LOCKFILE_EXCLUSIVE_LOCK | LOCKFILE_FAIL_IMMEDIATELY,
        0,
        u32::MAX,
        u32::MAX,
        &mut overlapped
      )
    } != 0;
    if ok {
      return Ok(());
    }
    let error = std::io::Error::last_os_error();
    if error.raw_os_error() == Some(33) || error.kind() == std::io::ErrorKind::WouldBlock {
      std::thread::sleep(std::time::Duration::from_millis(10));
      continue;
    }
    return Err(format!("acquire package store lock: {error}"));
  }
}

fn validate_package_at(
  store_root: &Path,
  path: &Path,
  release: Option<&CatalogRelease>,
  entry: Option<&ActiveEntry>,
  expected_id: Option<&str>
) -> Result<(), String> {
  reject_links_within(store_root, path)?;
  reject_symlink(path)?;
  if !path.is_dir() {
    return Err(format!("installed package is not a directory: {}", path.display()));
  }
  let manifest = read_manifest(store_root, path)?;
  manifest.validate_managed()?;
  if let Some(expected_id) = expected_id {
    if manifest.id != expected_id {
      return Err(format!("installed {} has a mismatched selected ID", path.display()));
    }
  }
  let version = manifest.managed_version()?;
  if let Some(release) = release {
    if manifest != release.manifest {
      return Err(format!("installed {} does not match prepared manifest", path.display()));
    }
    if let Some(entry) = entry {
      if entry.version != *version || entry.repository_url != release.repository_url {
        return Err(format!("installed {} does not match final selection", path.display()));
      }
    }
  }
  if let Some(entry) = entry {
    if entry.version != *version {
      return Err(format!(
        "installed {} has a mismatched selected version",
        path.display()
      ));
    }
  }
  let receipt = read_receipt(store_root, path)?;
  validate_receipt(&receipt, &manifest.id, version)?;
  if let Some(entry) = entry {
    if receipt.repository_url != entry.repository_url {
      return Err(format!("installed {} has mismatched provenance", path.display()));
    }
  }
  if let Some(release) = release {
    let expected = receipt_for(release, receipt.size);
    if receipt != expected {
      return Err(format!("installed {} has mismatched artifact receipt", path.display()));
    }
  }
  ensure_binary(store_root, path, &manifest)
}

fn validate_dependency_graph(
  final_map: &ActiveMap,
  manifests: &BTreeMap<String, PluginManifest>
) -> Result<(), String> {
  for (id, manifest) in manifests {
    for (dependency, requirement) in &manifest.dependencies {
      let selected = final_map
        .entries()
        .get(dependency)
        .ok_or_else(|| format!("selected package {id} is missing dependency {dependency}"))?;
      if !requirement.matches(&selected.version) {
        return Err(format!(
          "selected dependency {dependency}@{} does not satisfy {id}'s {requirement}",
          selected.version
        ));
      }
    }
  }
  let mut states = BTreeMap::new();
  for id in manifests.keys() {
    visit_dependency(id, manifests, &mut states)?;
  }
  Ok(())
}

fn visit_dependency(
  id: &str,
  manifests: &BTreeMap<String, PluginManifest>,
  states: &mut BTreeMap<String, u8>
) -> Result<(), String> {
  match states.get(id).copied() {
    Some(1) => return Err(format!("selected package dependency cycle includes {id}")),
    Some(2) => return Ok(()),
    _ => {}
  }
  states.insert(id.to_string(), 1);
  let manifest = manifests
    .get(id)
    .ok_or_else(|| format!("missing selected package {id}"))?;
  for dependency in manifest.dependencies.keys() {
    visit_dependency(dependency, manifests, states)?;
  }
  states.insert(id.to_string(), 2);
  Ok(())
}

fn verify_hash(bytes: &[u8], expected: &str) -> Result<(), String> {
  let digest = Sha256::digest(bytes);
  let actual = digest.iter().map(|byte| format!("{byte:02x}")).collect::<String>();
  (actual == expected.to_ascii_lowercase())
    .then_some(())
    .ok_or_else(|| format!("SHA-256 mismatch: expected {expected}, got {actual}"))
}

fn read_manifest(store_root: &Path, root: &Path) -> Result<PluginManifest, String> {
  let path = root.join("plugin.json");
  reject_links_within(store_root, &path)?;
  reject_symlink(&path)?;
  let bytes = fs::read(&path).map_err(|error| format!("read {}: {error}", path.display()))?;
  serde_json::from_slice(&bytes).map_err(|error| format!("manifest JSON: {error}"))
}

fn read_receipt(store_root: &Path, root: &Path) -> Result<InstallReceipt, String> {
  let path = root.join(RECEIPT_FILE);
  reject_links_within(store_root, &path)?;
  reject_symlink(&path)?;
  let bytes = fs::read(&path).map_err(|error| format!("read {}: {error}", path.display()))?;
  serde_json::from_slice(&bytes).map_err(|error| format!("install receipt JSON: {error}"))
}

fn receipt_for(release: &CatalogRelease, size: u64) -> InstallReceipt {
  InstallReceipt {
    id: release.id().to_string(),
    version: release.version().clone(),
    sha256: release.sha256.to_ascii_lowercase(),
    size,
    download_url: release.download_url.clone(),
    repository_url: release.repository_url.clone()
  }
}

fn validate_receipt(receipt: &InstallReceipt, id: &str, version: &Version) -> Result<(), String> {
  validate_id(&receipt.id)?;
  if receipt.id != id || receipt.version != *version {
    return Err(format!("install receipt does not match {id}@{version}"));
  }
  if receipt.sha256.len() != 64 || !receipt.sha256.bytes().all(|byte| byte.is_ascii_hexdigit()) {
    return Err(format!("install receipt for {id}@{version} has an invalid SHA-256"));
  }
  if receipt.download_url.is_empty() || receipt.repository_url.is_empty() {
    return Err(format!("install receipt for {id}@{version} has empty provenance"));
  }
  Ok(())
}

fn write_receipt(root: &Path, receipt: &InstallReceipt) -> Result<(), String> {
  let path = root.join(RECEIPT_FILE);
  let bytes = serde_json::to_vec_pretty(receipt).map_err(|error| format!("encode install receipt: {error}"))?;
  let mut file = OpenOptions::new()
    .write(true)
    .create_new(true)
    .open(&path)
    .map_err(|error| format!("create install receipt: {error}"))?;
  file
    .write_all(&bytes)
    .map_err(|error| format!("write install receipt: {error}"))?;
  file
    .sync_all()
    .map_err(|error| format!("sync install receipt: {error}"))
}

fn ensure_binary(store_root: &Path, root: &Path, manifest: &PluginManifest) -> Result<(), String> {
  validate_local_path(&manifest.binary, "binary")?;
  let binary = root.join(&manifest.binary);
  reject_links_within(store_root, &binary)?;
  reject_symlink(&binary)?;
  binary
    .is_file()
    .then_some(())
    .ok_or_else(|| format!("binary is missing: {}", manifest.binary.display()))
}

fn reject_symlink(path: &Path) -> Result<(), String> {
  match fs::symlink_metadata(path) {
    Ok(metadata) if metadata.file_type().is_symlink() || is_reparse_point(path) => {
      Err(format!("symlink/reparse path is not allowed: {}", path.display()))
    }
    Ok(_) => Ok(()),
    Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
    Err(error) => Err(format!("inspect {}: {error}", path.display()))
  }
}

#[cfg(not(windows))]
fn is_reparse_point(_path: &Path) -> bool {
  false
}

#[cfg(windows)]
fn is_reparse_point(path: &Path) -> bool {
  use std::os::windows::ffi::OsStrExt;
  #[link(name = "kernel32")]
  unsafe extern "system" {
    fn GetFileAttributesW(path: *const u16) -> u32;
  }
  const INVALID_FILE_ATTRIBUTES: u32 = u32::MAX;
  const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
  let wide = path
    .as_os_str()
    .encode_wide()
    .chain(std::iter::once(0))
    .collect::<Vec<_>>();
  let attributes = unsafe { GetFileAttributesW(wide.as_ptr()) };
  attributes != INVALID_FILE_ATTRIBUTES && attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

fn path_exists(path: &Path) -> bool {
  fs::symlink_metadata(path).is_ok()
}

/// The host chooses the store location. Its ancestors may include OS-managed
/// profile links (e.g. Proton's users/steamuser -> host username). Enforce the
/// no-link boundary at the store itself and every package-controlled component,
/// without canonicalizing away links inside that boundary.
fn reject_links_within(root: &Path, path: &Path) -> Result<(), String> {
  let relative = path
    .strip_prefix(root)
    .map_err(|_| format!("path is outside package store: {}", path.display()))?;
  if relative
    .components()
    .any(|component| !matches!(component, std::path::Component::Normal(_)))
  {
    return Err(format!("invalid package store path: {}", path.display()));
  }
  reject_symlink(root)?;
  let mut current = root.to_path_buf();
  for component in relative.components() {
    current.push(component);
    reject_symlink(&current)?;
  }
  Ok(())
}

fn process_nonce() -> u128 {
  SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .map(|duration| duration.as_nanos())
    .unwrap_or(0)
}

#[cfg(windows)]
fn replace_file(temp: &Path, target: &Path) -> Result<(), String> {
  #[cfg(test)]
  if FORCE_REPLACE_TARGET.lock().unwrap().as_deref() == Some(target) {
    return Err("injected active replacement failure".to_string());
  }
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
    .ok_or_else(|| "MoveFileExW failed while replacing active.json".to_string())
}

#[cfg(not(windows))]
fn replace_file(temp: &Path, target: &Path) -> Result<(), String> {
  #[cfg(test)]
  if FORCE_REPLACE_TARGET.lock().unwrap().as_deref() == Some(target) {
    return Err("injected active replacement failure".to_string());
  }
  fs::rename(temp, target).map_err(|error| format!("replace active.json: {error}"))
}

fn archive_path(name: &str) -> Result<Vec<String>, String> {
  if name.is_empty() || name.contains('\0') || name.contains('\\') || name.starts_with('/') || name.contains(':') {
    return Err(format!("unsafe ZIP path {name:?}"));
  }
  let mut components = Vec::new();
  for component in name.split('/') {
    if component.is_empty() ||
      component == "." ||
      component == ".." ||
      (component.ends_with(' ') || component.ends_with('.')) ||
      is_reserved_windows_component(component)
    {
      return Err(format!("unsafe ZIP path {name:?}"));
    }
    components.push(component.to_string());
  }
  Ok(components)
}

fn is_zip_symlink<R: Read + ?Sized>(file: &zip::read::ZipFile<'_, R>) -> bool {
  file.unix_mode().is_some_and(|mode| mode & 0o170000 == 0o120000)
}

impl PackageStore {
  /// Extract an already downloaded archive.  This is public within the crate
  /// for deterministic tests and for callers that cache the download closure.
  pub(crate) fn prepare_bytes(&self, release: &CatalogRelease, bytes: &[u8]) -> Result<PreparedPackage, String> {
    release.manifest.validate_managed()?;
    if bytes.len() > MAX_ARCHIVE_BYTES {
      return Err(format!("ZIP input exceeds {MAX_ARCHIVE_BYTES} bytes"));
    }
    verify_hash(bytes, &release.sha256)?;
    let destination = self.root.join(&release.manifest.id).join(release.version().to_string());
    reject_links_within(&self.root, &destination)?;
    if path_exists(&destination) {
      return self.reuse_existing(release, &destination);
    }
    let staging = self.new_staging_path()?;
    let result = extract_archive(&self.root, &staging, release, bytes);
    if result.is_err() {
      let _ = fs::remove_dir_all(&staging);
    }
    result.map(|()| PreparedPackage {
      release: release.clone(),
      staged_root: Some(staging)
    })
  }
}

fn extract_archive(store_root: &Path, staging: &Path, release: &CatalogRelease, bytes: &[u8]) -> Result<(), String> {
  let mut archive = ZipArchive::new(Cursor::new(bytes)).map_err(|error| format!("open ZIP: {error}"))?;
  if archive.len() > MAX_ENTRIES {
    return Err(format!("ZIP contains more than {MAX_ENTRIES} entries"));
  }
  let mut names = BTreeSet::new();
  let mut compressed = 0u64;
  let mut expanded = 0u64;
  let mut has_manifest = false;
  let binary_name = release
    .manifest
    .binary
    .to_str()
    .ok_or_else(|| "binary path is not UTF-8".to_string())?
    .replace('\\', "/");
  let mut has_binary = false;
  for index in 0..archive.len() {
    let file = archive
      .by_index(index)
      .map_err(|error| format!("read ZIP entry: {error}"))?;
    let entry_name = file.name().map_err(|error| format!("read ZIP entry name: {error}"))?;
    let raw_name = entry_name.trim_end_matches('/');
    let components = archive_path(raw_name)?;
    let normalized = components.join("/");
    if normalized.eq_ignore_ascii_case(RECEIPT_FILE) {
      return Err("ZIP may not provide the host install receipt".to_string());
    }
    let folded = normalized.to_ascii_lowercase();
    if !names.insert(folded) {
      return Err(format!("ZIP contains case-insensitive duplicate {normalized}"));
    }
    compressed = compressed
      .checked_add(file.compressed_size())
      .ok_or_else(|| "ZIP compressed size overflow".to_string())?;
    expanded = expanded
      .checked_add(file.size())
      .ok_or_else(|| "ZIP expanded size overflow".to_string())?;
    if compressed > MAX_COMPRESSED_BYTES {
      return Err(format!("ZIP compressed content exceeds {MAX_COMPRESSED_BYTES} bytes"));
    }
    if expanded > MAX_EXPANDED_BYTES {
      return Err(format!("ZIP expanded content exceeds {MAX_EXPANDED_BYTES} bytes"));
    }
    if is_zip_symlink(&file) {
      return Err(format!("ZIP symlink entry {normalized} is not allowed"));
    }
    if normalized == "plugin.json" {
      has_manifest = true;
    }
    if normalized == binary_name {
      has_binary = true;
    }
    if file.is_dir() {
      continue;
    }
    let destination = components
      .iter()
      .fold(staging.to_path_buf(), |path, component| path.join(component));
    if let Some(parent) = destination.parent() {
      reject_links_within(store_root, parent)?;
      fs::create_dir_all(parent).map_err(|error| format!("create ZIP parent: {error}"))?;
    }
    let mut output = OpenOptions::new()
      .write(true)
      .create_new(true)
      .open(&destination)
      .map_err(|error| format!("create ZIP file {normalized}: {error}"))?;
    let declared_size = file.size();
    let mut limited = file.take(declared_size.saturating_add(1));
    let copied =
      std::io::copy(&mut limited, &mut output).map_err(|error| format!("extract ZIP file {normalized}: {error}"))?;
    if copied > declared_size {
      return Err(format!("ZIP entry {normalized} expands beyond its declared size"));
    }
    output
      .sync_all()
      .map_err(|error| format!("sync ZIP file {normalized}: {error}"))?;
  }
  if !has_manifest {
    return Err("ZIP must contain archive-root plugin.json".to_string());
  }
  if !has_binary {
    return Err(format!("ZIP is missing declared binary {binary_name}"));
  }
  let manifest = read_manifest(store_root, staging)?;
  manifest.validate_managed()?;
  if manifest != release.manifest {
    return Err("archive plugin.json does not exactly match catalog manifest".to_string());
  }
  write_receipt(staging, &receipt_for(release, bytes.len() as u64))?;
  ensure_binary(store_root, staging, &manifest)
}

#[cfg(test)]
mod tests {
  use std::{
    collections::BTreeMap,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH}
  };

  use semver::Version;
  use sha2::{Digest, Sha256};
  use zip::{write::SimpleFileOptions, ZipWriter};

  use super::*;

  fn release(version: &str) -> CatalogRelease {
    CatalogRelease {
      manifest: PluginManifest {
        id: "sample".to_string(),
        binary: PathBuf::from("plugin.dll"),
        abi_major: 1,
        hot_update: false,
        name: Some("Sample".to_string()),
        description: None,
        logo: None,
        required_interfaces: Vec::new(),
        games: None,
        fingerprint: None,
        version: Some(Version::parse(version).unwrap()),
        dependencies: BTreeMap::new()
      },
      download_url: "https://example.test/sample.zip".to_string(),
      sha256: String::new(),
      repository_url: "https://example.test".to_string()
    }
  }

  fn archive(manifest: &PluginManifest, binary: &[u8]) -> Vec<u8> {
    archive_with_binary(manifest, binary)
  }

  fn archive_with_binary(manifest: &PluginManifest, binary: &[u8]) -> Vec<u8> {
    let cursor = Cursor::new(Vec::new());
    let mut writer = ZipWriter::new(cursor);
    writer.start_file("plugin.json", SimpleFileOptions::default()).unwrap();
    writer.write_all(&serde_json::to_vec(manifest).unwrap()).unwrap();
    writer
      .start_file(manifest.binary.to_str().unwrap(), SimpleFileOptions::default())
      .unwrap();
    writer.write_all(binary).unwrap();
    writer.finish().unwrap().into_inner()
  }

  fn with_hash(mut release: CatalogRelease, archive: &[u8]) -> CatalogRelease {
    release.sha256 = Sha256::digest(archive)
      .iter()
      .map(|byte| format!("{byte:02x}"))
      .collect();
    release
  }

  fn release_for(id: &str, version: &str) -> CatalogRelease {
    let mut release = release(version);
    release.manifest.id = id.to_string();
    release
  }

  fn temporary_store() -> (PackageStore, PathBuf) {
    let path = std::env::temp_dir().join(format!(
      "andromeda-package-test-{}",
      SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
    ));
    fs::create_dir(&path).unwrap();
    (PackageStore::new(path.clone()), path)
  }

  #[test]
  fn archive_paths_reject_traversal_and_devices() {
    assert!(archive_path("../plugin.dll").is_err());
    assert!(archive_path("C:/plugin.dll").is_err());
    assert!(archive_path("CON/plugin.dll").is_err());
    assert!(archive_path("bin/plugin.dll").is_ok());
  }

  #[test]
  fn hash_and_manifest_mismatches_are_rejected() {
    let manifest = release("1.0.0").manifest;
    let bytes = archive(&manifest, b"dll");
    let store = PackageStore::new(std::env::temp_dir().join("andromeda-package-hash-test-does-not-need-to-exist"));
    let mut bad_hash = release("1.0.0");
    bad_hash.sha256 = "00".repeat(32);
    assert!(store.prepare_bytes(&bad_hash, &bytes).unwrap_err().contains("SHA-256"));
    let wrong_manifest = serde_json::to_vec(&release("2.0.0").manifest).unwrap();
    let mut wrong_archive = ZipWriter::new(Cursor::new(Vec::new()));
    wrong_archive
      .start_file("plugin.json", SimpleFileOptions::default())
      .unwrap();
    wrong_archive.write_all(&wrong_manifest).unwrap();
    wrong_archive
      .start_file("plugin.dll", SimpleFileOptions::default())
      .unwrap();
    wrong_archive.write_all(b"dll").unwrap();
    let wrong_archive = wrong_archive.finish().unwrap().into_inner();
    let wrong_release = with_hash(release("1.0.0"), &wrong_archive);
    assert!(store
      .prepare_bytes(&wrong_release, &wrong_archive)
      .unwrap_err()
      .contains("exactly match"));
  }

  #[test]
  fn side_by_side_versions_and_failed_download_preserve_selection() {
    let (store, path) = temporary_store();
    let first = release("1.0.0");
    let first_bytes = archive(&first.manifest, b"one");
    let first = with_hash(first, &first_bytes);
    let mut active = ActiveMap::default();
    active
      .insert(
        "sample".to_string(),
        ActiveEntry {
          version: Version::new(1, 0, 0),
          repository_url: first.repository_url.clone()
        }
      )
      .unwrap();
    store
      .publish(
        vec![store.prepare_bytes(&first, &first_bytes).unwrap()],
        &ActiveMap::default(),
        &active
      )
      .unwrap();
    let before = store.load_active().unwrap();

    let second = release("2.0.0");
    let second_bytes = archive(&second.manifest, b"two");
    let second = with_hash(second, &second_bytes);
    assert!(store.prepare_package(&second, |_| Err("offline".to_string())).is_err());
    assert_eq!(store.load_active().unwrap(), before);

    let prepared = store.prepare_bytes(&second, &second_bytes).unwrap();
    active
      .insert(
        "sample".to_string(),
        ActiveEntry {
          version: Version::new(2, 0, 0),
          repository_url: second.repository_url
        }
      )
      .unwrap();
    let expected = store.load_active().unwrap();
    store.publish(vec![prepared], &expected, &active).unwrap();
    assert!(path.join("sample/1.0.0/plugin.json").is_file());
    assert!(path.join("sample/2.0.0/plugin.json").is_file());
    assert_eq!(
      store.load_active().unwrap().entries()["sample"].version,
      Version::new(2, 0, 0)
    );
    let selected = store.discover_active_manifests().unwrap();
    assert_eq!(selected.len(), 1);
    assert_eq!(selected[0].manifest_path, path.join("sample/2.0.0/plugin.json"));
    assert_eq!(selected[0].repository_url, "https://example.test");
    assert_eq!(
      store.discover_active_manifest_paths().unwrap(),
      vec![path.join("sample/2.0.0/plugin.json")]
    );
    let reused = store
      .prepare_package(&first, |_| Err("inactive package should not download".to_string()))
      .unwrap();
    assert_eq!(reused.release().version(), &Version::new(1, 0, 0));
    let installed = store.read_installed_manifests().unwrap();
    assert_eq!(installed["sample@1.0.0"].receipt.sha256, first.sha256);
    assert_eq!(installed["sample@1.0.0"].receipt.repository_url, first.repository_url);
    let _ = fs::remove_dir_all(path);
  }

  #[test]
  fn publish_rejects_absent_provenance_dependency_and_cycle_selections() {
    let (store, path) = temporary_store();
    let first = release("1.0.0");
    let first_bytes = archive(&first.manifest, b"one");
    let first = with_hash(first, &first_bytes);
    let mut selected = ActiveMap::default();
    selected
      .insert(
        "sample".to_string(),
        ActiveEntry {
          version: Version::new(1, 0, 0),
          repository_url: first.repository_url.clone()
        }
      )
      .unwrap();
    assert!(store
      .publish(Vec::new(), &ActiveMap::default(), &selected)
      .unwrap_err()
      .contains("not installed"));

    let prepared = store.prepare_bytes(&first, &first_bytes).unwrap();
    let mut wrong_provenance = selected.clone();
    wrong_provenance.plugins.get_mut("sample").unwrap().repository_url = "https://other.test".to_string();
    assert!(store
      .publish(vec![prepared], &ActiveMap::default(), &wrong_provenance)
      .unwrap_err()
      .contains("does not match final"));

    let mut dependent = release("2.0.0");
    dependent
      .manifest
      .dependencies
      .insert("missing".to_string(), semver::VersionReq::STAR);
    let dependent_bytes = archive(&dependent.manifest, b"dep");
    let dependent = with_hash(dependent, &dependent_bytes);
    let dependent_prepared = store.prepare_bytes(&dependent, &dependent_bytes).unwrap();
    let mut dependent_map = ActiveMap::default();
    dependent_map
      .insert(
        "sample".to_string(),
        ActiveEntry {
          version: Version::new(2, 0, 0),
          repository_url: dependent.repository_url.clone()
        }
      )
      .unwrap();
    assert!(store
      .publish(vec![dependent_prepared], &ActiveMap::default(), &dependent_map)
      .unwrap_err()
      .contains("missing dependency"));

    let mut a = release_for("cycle-a", "1.0.0");
    a.manifest
      .dependencies
      .insert("cycle-b".to_string(), semver::VersionReq::STAR);
    let a_bytes = archive(&a.manifest, b"a");
    let a = with_hash(a, &a_bytes);
    let mut b = release_for("cycle-b", "1.0.0");
    b.manifest
      .dependencies
      .insert("cycle-a".to_string(), semver::VersionReq::STAR);
    let b_bytes = archive(&b.manifest, b"b");
    let b = with_hash(b, &b_bytes);
    let mut cycle_map = ActiveMap::default();
    cycle_map
      .insert(
        "cycle-a".to_string(),
        ActiveEntry {
          version: Version::new(1, 0, 0),
          repository_url: a.repository_url.clone()
        }
      )
      .unwrap();
    cycle_map
      .insert(
        "cycle-b".to_string(),
        ActiveEntry {
          version: Version::new(1, 0, 0),
          repository_url: b.repository_url.clone()
        }
      )
      .unwrap();
    let cycle_error = store
      .publish(
        vec![
          store.prepare_bytes(&a, &a_bytes).unwrap(),
          store.prepare_bytes(&b, &b_bytes).unwrap(),
        ],
        &ActiveMap::default(),
        &cycle_map
      )
      .unwrap_err();
    assert!(cycle_error.contains("cycle"));
    let _ = fs::remove_dir_all(path);
  }

  #[test]
  fn active_replacement_failure_preserves_old_map_and_collision_keeps_foreign_temp() {
    let (store, path) = temporary_store();
    let first = release("1.0.0");
    let first_bytes = archive(&first.manifest, b"one");
    let first = with_hash(first, &first_bytes);
    let mut first_map = ActiveMap::default();
    first_map
      .insert(
        "sample".to_string(),
        ActiveEntry {
          version: Version::new(1, 0, 0),
          repository_url: first.repository_url.clone()
        }
      )
      .unwrap();
    store
      .publish(
        vec![store.prepare_bytes(&first, &first_bytes).unwrap()],
        &ActiveMap::default(),
        &first_map
      )
      .unwrap();
    let old_bytes = fs::read(path.join(ACTIVE_FILE)).unwrap();

    let second = release("2.0.0");
    let second_bytes = archive(&second.manifest, b"two");
    let second = with_hash(second, &second_bytes);
    let mut second_map = first_map.clone();
    second_map.plugins.get_mut("sample").unwrap().version = Version::new(2, 0, 0);
    let second_prepared = store.prepare_bytes(&second, &second_bytes).unwrap();
    *FORCE_REPLACE_TARGET.lock().unwrap() = Some(path.join(ACTIVE_FILE));
    let failure = store
      .publish(vec![second_prepared], &first_map, &second_map)
      .unwrap_err();
    *FORCE_REPLACE_TARGET.lock().unwrap() = None;
    assert!(failure.contains("replacement"));
    assert_eq!(fs::read(path.join(ACTIVE_FILE)).unwrap(), old_bytes);

    let collision_name = ".active.json.collision.tmp";
    let collision = path.join(collision_name);
    fs::write(&collision, b"foreign temporary").unwrap();
    *FORCED_TEMP_NAME.lock().unwrap() = Some(collision_name.to_string());
    store.publish(Vec::new(), &first_map, &first_map).unwrap();
    *FORCED_TEMP_NAME.lock().unwrap() = None;
    assert_eq!(fs::read(collision).unwrap(), b"foreign temporary");
    let _ = fs::remove_dir_all(path);
  }

  #[test]
  fn raw_archive_length_is_bounded_before_hashing() {
    let (store, path) = temporary_store();
    let release = release("1.0.0");
    let too_large = vec![0u8; MAX_ARCHIVE_BYTES + 1];
    assert!(store.prepare_bytes(&release, &too_large).unwrap_err().contains("input"));
    let _ = fs::remove_dir_all(path);
  }

  #[cfg(unix)]
  #[test]
  fn existing_store_staging_and_binary_ancestors_are_rejected() {
    use std::os::unix::fs::symlink;

    let outside = std::env::temp_dir().join(format!("andromeda-store-outside-{}", process_nonce()));
    fs::create_dir_all(&outside).unwrap();
    let root_link = std::env::temp_dir().join(format!("andromeda-store-root-link-{}", process_nonce()));
    symlink(&outside, &root_link).unwrap();
    let release = release("1.0.0");
    let bytes = archive(&release.manifest, b"binary");
    let release = with_hash(release, &bytes);
    let root_error = PackageStore::new(&root_link)
      .prepare_bytes(&release, &bytes)
      .unwrap_err();
    assert!(
      root_error.contains("symlink/reparse path is not allowed"),
      "unexpected store ancestor error: {root_error}"
    );
    assert!(!outside.join(".staging").exists());
    let _ = fs::remove_file(&root_link);

    let (store, path) = temporary_store();
    let staging_target = outside.join("staging-target");
    fs::create_dir(&staging_target).unwrap();
    symlink(&staging_target, path.join(".staging")).unwrap();
    let staging_error = store.prepare_bytes(&release, &bytes).unwrap_err();
    assert!(
      staging_error.contains("symlink/reparse path is not allowed"),
      "unexpected staging ancestor error: {staging_error}"
    );
    assert!(fs::read_dir(&staging_target).unwrap().next().is_none());
    fs::remove_file(path.join(".staging")).unwrap();

    let mut binary_release = release_for("binary-link", "1.0.0");
    binary_release.manifest.binary = PathBuf::from("bin/plugin.dll");
    let binary_bytes = archive_with_binary(&binary_release.manifest, b"binary");
    let binary_release = with_hash(binary_release, &binary_bytes);
    let mut binary_map = ActiveMap::default();
    binary_map
      .insert(
        "binary-link".to_string(),
        ActiveEntry {
          version: Version::new(1, 0, 0),
          repository_url: binary_release.repository_url.clone()
        }
      )
      .unwrap();
    store
      .publish(
        vec![store.prepare_bytes(&binary_release, &binary_bytes).unwrap()],
        &ActiveMap::default(),
        &binary_map
      )
      .unwrap();
    let installed_bin = path.join("binary-link/1.0.0/bin/plugin.dll");
    let installed_dir = installed_bin.parent().unwrap().to_path_buf();
    fs::create_dir_all(&outside.join("binary-target")).unwrap();
    fs::write(outside.join("binary-target/plugin.dll"), b"external binary").unwrap();
    fs::remove_file(&installed_bin).unwrap();
    fs::remove_dir(&installed_dir).unwrap();
    symlink(outside.join("binary-target"), &installed_dir).unwrap();
    let binary_error = store.discover_active_manifests().unwrap_err();
    assert!(
      binary_error.contains("symlink/reparse path is not allowed"),
      "unexpected binary ancestor error: {binary_error}"
    );
    let _ = fs::remove_dir_all(path);
    let _ = fs::remove_dir_all(outside);
  }

  #[cfg(windows)]
  #[test]
  fn windows_reparse_store_and_staging_ancestors_are_rejected() {
    use std::os::windows::fs::symlink_dir;

    let outside = std::env::temp_dir().join(format!("andromeda-store-win-outside-{}", process_nonce()));
    fs::create_dir_all(&outside).unwrap();
    let root_link = std::env::temp_dir().join(format!("andromeda-store-win-root-{}", process_nonce()));
    symlink_dir(&outside, &root_link).unwrap_or_else(|error| {
      panic!(
        "unavailable evidence: cannot create Windows store ancestor reparse fixture {}: {error}",
        root_link.display()
      )
    });
    let release = release("1.0.0");
    let bytes = archive(&release.manifest, b"binary");
    let release = with_hash(release, &bytes);
    let root_error = PackageStore::new(&root_link)
      .prepare_bytes(&release, &bytes)
      .unwrap_err();
    assert!(
      root_error.contains("symlink/reparse path is not allowed"),
      "unexpected store ancestor error: {root_error}"
    );
    let _ = fs::remove_dir(&root_link);

    let (store, path) = temporary_store();
    let staging_target = outside.join("staging-target");
    fs::create_dir(&staging_target).unwrap();
    let staging_sentinel = staging_target.join("sentinel.txt");
    fs::write(&staging_sentinel, b"unchanged").unwrap();
    symlink_dir(&staging_target, path.join(".staging")).unwrap_or_else(|error| {
      panic!(
        "unavailable evidence: cannot create Windows staging reparse fixture {}: {error}",
        path.join(".staging").display()
      )
    });
    let staging_error = store.prepare_bytes(&release, &bytes).unwrap_err();
    assert!(
      staging_error.contains("symlink/reparse path is not allowed"),
      "unexpected staging ancestor error: {staging_error}"
    );
    assert_eq!(fs::read(&staging_sentinel).unwrap(), b"unchanged");
    let _ = fs::remove_dir(path.join(".staging"));

    let mut binary_release = release_for("windows-binary-link", "1.0.0");
    binary_release.manifest.binary = PathBuf::from("bin/plugin.dll");
    let binary_bytes = archive_with_binary(&binary_release.manifest, b"archive binary");
    let binary_release = with_hash(binary_release, &binary_bytes);
    let mut binary_map = ActiveMap::default();
    binary_map
      .insert(
        "windows-binary-link".to_string(),
        ActiveEntry {
          version: Version::new(1, 0, 0),
          repository_url: binary_release.repository_url.clone()
        }
      )
      .unwrap();
    store
      .publish(
        vec![store.prepare_bytes(&binary_release, &binary_bytes).unwrap()],
        &ActiveMap::default(),
        &binary_map
      )
      .unwrap();
    let external_binary_dir = outside.join("binary-target");
    fs::create_dir(&external_binary_dir).unwrap();
    fs::write(external_binary_dir.join("plugin.dll"), b"external binary").unwrap();
    let installed_bin = path.join("windows-binary-link/1.0.0/bin/plugin.dll");
    let installed_dir = installed_bin.parent().unwrap().to_path_buf();
    fs::remove_file(&installed_bin).unwrap();
    fs::remove_dir(&installed_dir).unwrap();
    symlink_dir(&external_binary_dir, &installed_dir).unwrap_or_else(|error| {
      panic!(
        "unavailable evidence: cannot create Windows binary ancestor reparse fixture {}: {error}",
        installed_dir.display()
      )
    });
    let binary_error = store.discover_active_manifests().unwrap_err();
    assert!(
      binary_error.contains("symlink/reparse path is not allowed"),
      "unexpected binary ancestor error: {binary_error}"
    );
    let _ = fs::remove_dir_all(path);
    let _ = fs::remove_dir_all(outside);
  }

  #[cfg(any(unix, windows))]
  #[test]
  fn profile_directory_link_allows_store_lifecycle_but_not_package_links() {
    #[cfg(unix)]
    use std::os::unix::fs::symlink as symlink_dir;
    #[cfg(windows)]
    use std::os::windows::fs::symlink_dir;

    let fixture = std::env::temp_dir().join(format!("andromeda-profile-link-{}", process_nonce()));
    let users = fixture.join("users");
    fs::create_dir_all(users.join("host-user")).unwrap();
    let profile = users.join("steamuser");
    symlink_dir("host-user", &profile).expect("relative profile-directory symlink");
    assert!(
      reject_symlink(&profile).is_err(),
      "fixture must expose a detectable link"
    );
    let suffix = Path::new("AppData/Roaming/Andromeda/plugins");
    let root = profile.join(suffix);
    let store = PackageStore::new(&root);
    assert_eq!(store.load_active().unwrap(), ActiveMap::default());
    assert!(store.discover_active_manifests().unwrap().is_empty());

    let mut release = release("1.0.0");
    release.manifest.binary = PathBuf::from("bin/plugin.dll");
    let bytes = archive(&release.manifest, b"fixture binary");
    let release = with_hash(release, &bytes);
    let selected = ActiveMap::new(BTreeMap::from([(
      release.id().to_string(),
      ActiveEntry {
        version: release.version().clone(),
        repository_url: release.repository_url.clone()
      }
    )]))
    .unwrap();
    store
      .publish(
        vec![store.prepare_bytes(&release, &bytes).unwrap()],
        &ActiveMap::default(),
        &selected
      )
      .unwrap();
    assert_eq!(store.load_active().unwrap(), selected);
    assert_eq!(store.read_installed_manifests().unwrap().len(), 1);
    assert_eq!(store.discover_active_manifests().unwrap().len(), 1);
    assert_eq!(
      fs::read(users.join("host-user").join(suffix).join("sample/1.0.0/bin/plugin.dll")).unwrap(),
      b"fixture binary"
    );
    let reused = store
      .prepare_package(&release, |_| panic!("immutable reuse must not download"))
      .unwrap();
    store.publish(vec![reused], &selected, &selected).unwrap();

    let outside = fixture.join("outside");
    fs::create_dir(&outside).unwrap();
    fs::write(outside.join("plugin.dll"), b"outside binary").unwrap();
    let bin = root.join("sample/1.0.0/bin");
    fs::remove_dir_all(&bin).unwrap();
    symlink_dir(&outside, &bin).unwrap();
    assert!(store
      .discover_active_manifests()
      .unwrap_err()
      .contains("symlink/reparse path is not allowed"));
    assert_eq!(fs::read(outside.join("plugin.dll")).unwrap(), b"outside binary");
    assert!(reject_links_within(&root, &root.join("../outside")).is_err());
    assert!(reject_links_within(&root, &outside).is_err());
    println!(
      "PROFILE_LINK_STORE_BODY_DONE relative_profile=accepted publish=ok discover=ok reuse=ok package_link=rejected"
    );
    #[cfg(windows)]
    {
      fs::remove_dir(&bin).unwrap();
      fs::remove_dir(&profile).unwrap();
    }
    #[cfg(unix)]
    {
      fs::remove_file(&bin).unwrap();
      fs::remove_file(&profile).unwrap();
    }
    fs::remove_dir_all(fixture).unwrap();
  }

  #[test]
  fn cross_process_stale_baseline_is_rejected() {
    let mode = std::env::var("ANDROMEDA_STORE_TEST_CHILD").ok();
    if let Some(mode) = mode {
      let root = PathBuf::from(std::env::var("ANDROMEDA_STORE_TEST_ROOT").unwrap());
      let status = PathBuf::from(std::env::var("ANDROMEDA_STORE_TEST_STATUS").unwrap());
      let id = if mode == "a" { "sample-a" } else { "sample-b" };
      let release = release_for(id, "1.0.0");
      let bytes = archive(&release.manifest, mode.as_bytes());
      let release = with_hash(release, &bytes);
      let store = PackageStore::new(root);
      let mut final_map = ActiveMap::default();
      final_map
        .insert(
          id.to_string(),
          ActiveEntry {
            version: Version::new(1, 0, 0),
            repository_url: release.repository_url.clone()
          }
        )
        .unwrap();
      let result = store.publish(
        vec![store.prepare_bytes(&release, &bytes).unwrap()],
        &ActiveMap::default(),
        &final_map
      );
      match (mode.as_str(), result) {
        ("a", Ok(())) => fs::write(status, "ok").unwrap(),
        ("a", Err(error)) => {
          fs::write(&status, format!("unexpected-error: {error}")).unwrap();
          panic!("child A publish unexpectedly failed: {error}");
        }
        ("b", Err(error)) if error == "active selection changed while the package transaction was prepared" => {
          fs::write(status, "expected-baseline-changed").unwrap();
        }
        ("b", Ok(())) => {
          fs::write(&status, "unexpected-success").unwrap();
          panic!("child B unexpectedly published a stale plan");
        }
        ("b", Err(error)) => {
          fs::write(&status, format!("unexpected-error: {error}")).unwrap();
          panic!("child B returned unexpected publish error: {error}");
        }
        (other, _) => panic!("unknown child mode: {other}")
      }
      return;
    }
    let root = std::env::temp_dir().join(format!("andromeda-cross-process-{}", process_nonce()));
    let status_a = root.join("a.status");
    let status_b = root.join("b.status");
    let marker = root.join("lock.marker");
    fs::create_dir_all(&root).unwrap();
    let executable = std::env::current_exe().unwrap();
    let test_name = "plugins::packages::store::tests::cross_process_stale_baseline_is_rejected";
    let mut first = std::process::Command::new(&executable)
      .args(["--exact", test_name, "--nocapture"])
      .env("ANDROMEDA_STORE_TEST_CHILD", "a")
      .env("ANDROMEDA_STORE_TEST_ROOT", &root)
      .env("ANDROMEDA_STORE_TEST_STATUS", &status_a)
      .env("ANDROMEDA_STORE_TEST_LOCK_MARKER", &marker)
      .env("ANDROMEDA_STORE_TEST_HOLD_LOCK_MS", "500")
      .spawn()
      .unwrap();
    for _ in 0..100 {
      if marker.is_file() {
        break;
      }
      std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(marker.is_file(), "first child did not acquire the store lock");
    let mut second = std::process::Command::new(&executable)
      .args(["--exact", test_name, "--nocapture"])
      .env("ANDROMEDA_STORE_TEST_CHILD", "b")
      .env("ANDROMEDA_STORE_TEST_ROOT", &root)
      .env("ANDROMEDA_STORE_TEST_STATUS", &status_b)
      .spawn()
      .unwrap();
    assert!(first.wait().unwrap().success());
    assert!(second.wait().unwrap().success());
    assert_eq!(fs::read_to_string(status_a).unwrap(), "ok");
    assert_eq!(fs::read_to_string(status_b).unwrap(), "expected-baseline-changed");
    assert!(store_active_has(&root, "sample-a"));
    assert!(!store_active_has(&root, "sample-b"));
    let _ = fs::remove_dir_all(root);
  }

  fn store_active_has(root: &Path, id: &str) -> bool {
    let map: ActiveMap = serde_json::from_slice(&fs::read(root.join(ACTIVE_FILE)).unwrap()).unwrap();
    map.entries().contains_key(id)
  }
}
