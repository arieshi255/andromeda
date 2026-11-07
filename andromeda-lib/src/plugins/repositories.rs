//! Bounded repository metadata and install service.
//!
//! The public surface intentionally consists of clonable snapshots and small
//! commands.  All filesystem and network work runs on the single worker.

use std::{
  collections::{BTreeMap, BTreeSet},
  fs::{self, OpenOptions},
  io::{Read, Write},
  path::{Path, PathBuf},
  sync::atomic::{AtomicU64, Ordering},
  sync::{
    mpsc::{self, SyncSender},
    Arc, Mutex, OnceLock
  },
  time::Duration
};

use serde::{Deserialize, Serialize};
use url::Url;

use super::packages::{
  resolve, ActiveEntry, ActiveMap, CatalogRelease, PackageStore, RepositoryCatalog, ResolveRequest
};

const MAX_URL_LENGTH: usize = 2048;
const MAX_METADATA: usize = 4 * 1024 * 1024;
const MAX_ARCHIVE: usize = 64 * 1024 * 1024;
const MAX_REPOSITORIES: usize = 32;
const MAX_REDIRECTS: usize = 5;
const MAX_NAME: usize = 256;
const MAX_DESCRIPTION: usize = 16 * 1024;
const MAX_DEPENDENCIES: usize = 128;
const MAX_INTERFACES: usize = 64;
const SCHEMA_VERSION: u32 = 1;

static SERVICE: OnceLock<Arc<Service>> = OnceLock::new();
static TOKEN: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RepositorySnapshot {
  pub repositories: Vec<RepositoryStatus>,
  /// Shared immutable catalog storage keeps render-thread snapshot clones cheap.
  pub catalog: Arc<Vec<CatalogReleaseSnapshot>>,
  pub selections: Vec<SelectedVersion>,
  pub busy: bool,
  pub status: String,
  pub error: Option<String>,
  pub plan: Option<InstallPlanPreview>,
  pub restart_required: bool,
  pub generation: u64
}

#[derive(Clone, Debug, PartialEq)]
pub struct RepositoryStatus {
  pub url: String,
  pub state: String,
  pub release_count: usize,
  pub error: Option<String>,
  pub http_warning: bool
}

#[derive(Clone, Debug, PartialEq)]
pub struct CatalogReleaseSnapshot {
  pub id: String,
  pub version: String,
  pub name: Option<String>,
  pub description: Option<String>,
  pub game_support: String,
  pub repository_url: String,
  pub download_url: String,
  pub sha256: String,
  pub dependencies: BTreeMap<String, String>
}

#[derive(Clone, Debug, PartialEq)]
pub struct SelectedVersion {
  pub id: String,
  pub version: String,
  pub repository_url: String
}

#[derive(Clone, Debug, PartialEq)]
pub struct InstallPlanPreview {
  pub token: String,
  pub id: String,
  pub version: String,
  pub root: PlannedRelease,
  pub dependencies: Vec<PlannedRelease>,
  pub changed: Vec<PlannedRelease>,
  pub generation: u64
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlannedRelease {
  pub id: String,
  pub version: String,
  pub repository_url: String,
  pub from_version: Option<String>
}

#[derive(Clone, Debug)]
struct PendingPlan {
  token: String,
  resolution: super::packages::Resolution,
  expected: ActiveMap,
  generation: u64
}

#[derive(Debug)]
struct State {
  snapshot: RepositorySnapshot,
  catalogs: Vec<RepositoryCatalog>,
  pending: Option<PendingPlan>
}

struct Service {
  tx: SyncSender<Command>,
  state: Arc<Mutex<State>>
}

enum Command {
  Add(String),
  Remove(String),
  Sync,
  Review { url: String, id: String, version: String },
  Confirm { token: String },
  Cancel
}

#[derive(Debug, PartialEq, Eq)]
enum InstallOutcome {
  ActivationQueued,
  RestartRequired,
  StagingFailed(String),
  NoRuntimeChange
}

#[derive(Serialize, Deserialize)]
struct RepositoryFile {
  schema_version: u32,
  repositories: Vec<String>
}

/// Start the bounded repository worker for the supplied plugin store.
pub fn initialize(plugin_root: PathBuf) -> Result<(), String> {
  if plugin_root.parent().is_none() {
    return Err("plugin root must have a configuration-directory sibling".to_string());
  }
  let urls = load_urls(&repository_file(&plugin_root))?;
  if urls.len() > MAX_REPOSITORIES {
    return Err(format!("repository list exceeds {MAX_REPOSITORIES} entries"));
  }
  let state = Arc::new(Mutex::new(State {
    snapshot: RepositorySnapshot {
      repositories: urls.iter().map(|url| status_for(url, "pending", None, 0)).collect(),
      status: "starting".to_string(),
      busy: true,
      ..RepositorySnapshot::default()
    },
    catalogs: Vec::new(),
    pending: None
  }));
  let (tx, rx) = mpsc::sync_channel(32);
  let service = Arc::new(Service {
    tx,
    state: state.clone()
  });
  if SERVICE.set(service.clone()).is_err() {
    return Ok(());
  }
  std::thread::Builder::new()
    .name("andromeda-repositories".to_string())
    .spawn(move || {
      let mut worker = Worker { plugin_root, state };
      worker.run(rx);
    })
    .map_err(|error| format!("start repository worker: {error}"))?;
  // Startup metadata refresh is allowed; package archives are never fetched here.
  service
    .tx
    .try_send(Command::Sync)
    .map_err(|error| format!("queue startup sync: {error}"))
}

pub fn snapshot() -> RepositorySnapshot {
  SERVICE
    .get()
    .map(|service| service.state.lock().unwrap().snapshot.clone())
    .unwrap_or_default()
}

pub fn add(url: String) -> Result<(), String> {
  let url = validate_url(&url)?;
  enqueue(Command::Add(url), "repository add queued")
}

pub fn remove(url: String) -> Result<(), String> {
  let url = validate_url(&url)?;
  enqueue(Command::Remove(url), "repository removal queued")
}

pub fn sync() -> Result<(), String> {
  enqueue(Command::Sync, "repository sync queued")
}

pub fn review_install(repository_url: String, id: String, version: String) -> Result<(), String> {
  enqueue(
    Command::Review {
      url: validate_url(&repository_url)?,
      id,
      version
    },
    "install review queued"
  )
}

pub fn confirm_install(plan_token: String) -> Result<(), String> {
  enqueue(Command::Confirm { token: plan_token }, "install confirmation queued")
}

pub fn cancel_plan() -> Result<(), String> {
  enqueue(Command::Cancel, "install review cancellation queued")
}

fn service() -> Result<&'static Arc<Service>, String> {
  SERVICE
    .get()
    .ok_or_else(|| "repository service is not initialized".to_string())
}

fn enqueue(command: Command, status: &str) -> Result<(), String> {
  let service = service()?;
  {
    let mut state = service.state.lock().unwrap();
    if state.snapshot.busy {
      let error = format!("repository service is busy ({})", state.snapshot.status);
      state.snapshot.error = Some(error.clone());
      return Err(error);
    }
    state.snapshot.busy = true;
    state.snapshot.status = status.to_string();
    state.snapshot.error = None;
  }
  match service.tx.try_send(command) {
    Ok(()) => Ok(()),
    Err(error) => {
      let detail = match error {
        mpsc::TrySendError::Full(_) => "repository worker queue is full",
        mpsc::TrySendError::Disconnected(_) => "repository worker is unavailable"
      };
      let mut state = service.state.lock().unwrap();
      state.snapshot.busy = false;
      state.snapshot.status = "command rejected".to_string();
      state.snapshot.error = Some(detail.to_string());
      Err(detail.to_string())
    }
  }
}

struct Worker {
  plugin_root: PathBuf,
  state: Arc<Mutex<State>>
}

impl Worker {
  fn run(&mut self, rx: mpsc::Receiver<Command>) {
    while let Ok(command) = rx.recv() {
      match command {
        Command::Add(url) => self.add(url),
        Command::Remove(url) => self.remove(url),
        Command::Sync => self.sync(),
        Command::Review { url, id, version } => {
          self.review(url, id, version);
        }
        Command::Confirm { token } => self.confirm(token),
        Command::Cancel => self.cancel()
      }
    }
  }

  fn add(&mut self, url: String) {
    let result = (|| {
      let file = repository_file(&self.plugin_root);
      let mut urls = load_urls(&file)?;
      if urls.contains(&url) {
        return Err("repository URL is already configured".to_string());
      }
      if urls.len() >= MAX_REPOSITORIES {
        return Err(format!("repository list is limited to {MAX_REPOSITORIES}"));
      }
      urls.push(url);
      save_urls(&file, &urls)
    })();
    if let Err(error) = result {
      self.fail(error);
      return;
    }
    self.sync();
  }

  fn remove(&mut self, url: String) {
    let result = (|| {
      let file = repository_file(&self.plugin_root);
      let mut urls = load_urls(&file)?;
      urls.retain(|candidate| candidate != &url);
      save_urls(&file, &urls)
    })();
    if let Err(error) = result {
      self.fail(error);
      return;
    }
    let mut state = self.state.lock().unwrap();
    state.catalogs.retain(|catalog| catalog.repository_url != url);
    let mut catalog = (*state.snapshot.catalog).clone();
    catalog.retain(|release| release.repository_url != url);
    state.snapshot.catalog = Arc::new(catalog);
    state.snapshot.repositories.retain(|repository| repository.url != url);
    state.pending = None;
    state.snapshot.plan = None;
    state.snapshot.busy = false;
    state.snapshot.generation = state.snapshot.generation.saturating_add(1);
    state.snapshot.status = "repository removed".to_string();
    state.snapshot.error = None;
    drop(state);
    if let Err(error) = self.refresh_selections() {
      self.fail(error);
    }
  }

  fn sync(&mut self) {
    self.begin_sync();
    let file = repository_file(&self.plugin_root);
    let urls = match load_urls(&file) {
      Ok(urls) => urls,
      Err(error) => {
        self.fail(error);
        return;
      }
    };
    let mut catalogs = Vec::new();
    let mut statuses = Vec::new();
    for url in urls {
      match fetch_repository(&url) {
        Ok(catalog) => {
          let count = catalog.releases.len();
          statuses.push(status_for(&url, "ok", None, count));
          catalogs.push(catalog);
        }
        Err(error) => statuses.push(status_for(&url, "error", Some(error), 0))
      }
    }
    let mut state = self.state.lock().unwrap();
    state.catalogs = catalogs;
    state.snapshot.repositories = statuses;
    state.snapshot.catalog = Arc::new(
      state
        .catalogs
        .iter()
        .flat_map(|catalog| catalog.releases.iter().map(release_snapshot))
        .collect()
    );
    state.pending = None;
    state.snapshot.plan = None;
    state.snapshot.busy = false;
    state.snapshot.status = "synchronized".to_string();
    state.snapshot.error = None;
    drop(state);
    if let Err(error) = self.refresh_selections() {
      self.fail(error);
    }
  }

  fn review(&mut self, url: String, id: String, version: String) {
    let result = self.review_inner(url, id, version);
    let mut state = self.state.lock().unwrap();
    match result {
      Ok((pending, preview)) => {
        state.pending = Some(pending);
        state.snapshot.plan = Some(preview);
        state.snapshot.busy = false;
        state.snapshot.status = "install review ready".to_string();
        state.snapshot.error = None;
      }
      Err(error) => {
        state.pending = None;
        state.snapshot.plan = None;
        state.snapshot.busy = false;
        state.snapshot.status = "install review failed".to_string();
        state.snapshot.error = Some(error);
      }
    }
  }

  fn review_inner(
    &mut self,
    url: String,
    id: String,
    version: String
  ) -> Result<(PendingPlan, InstallPlanPreview), String> {
    let store = PackageStore::new(&self.plugin_root);
    let expected = store.load_active()?;
    let selected_before = store.discover_active_manifests()?;
    let (catalogs, generation) = {
      let state = self.state.lock().unwrap();
      (state.catalogs.clone(), state.snapshot.generation)
    };
    let requested = catalogs
      .iter()
      .find(|catalog| catalog.repository_url == url)
      .and_then(|catalog| {
        catalog
          .releases
          .iter()
          .find(|release| release.id() == id && release.version().to_string() == version)
      })
      .cloned()
      .ok_or_else(|| format!("catalog release {id}@{version} is unavailable from {url}"))?;
    let resolution = resolve(ResolveRequest {
      requested: &requested,
      repositories: &catalogs,
      selected: &selected_before
    })?;
    let after = store.load_active()?;
    let selected_after = store.discover_active_manifests()?;
    if expected != after || selected_tuple(&selected_before) != selected_tuple(&selected_after) {
      return Err("selected package state changed while preparing the review".to_string());
    }
    let token = format!("plan-{:016x}", TOKEN.fetch_add(1, Ordering::Relaxed));
    let preview = make_preview(&token, &requested, &resolution, &expected, generation);
    let changed_ids = resolution
      .releases
      .iter()
      .filter(|release| {
        expected
          .entries()
          .get(release.id())
          .is_none_or(|entry| entry.version != *release.version() || entry.repository_url != release.repository_url)
      })
      .map(|release| release.id().to_string())
      .collect::<BTreeSet<_>>();
    check_legacy_collisions(&self.plugin_root, &changed_ids)?;
    let state = self.state.lock().unwrap();
    if state.snapshot.generation != generation {
      return Err("repository catalog changed; review again".to_string());
    }
    Ok((
      PendingPlan {
        token,
        resolution,
        expected,
        generation
      },
      preview
    ))
  }

  fn confirm(&mut self, token: String) {
    let pending = {
      let mut state = self.state.lock().unwrap();
      let Some(pending) = state.pending.take() else {
        state.snapshot.busy = false;
        state.snapshot.status = "install failed".to_string();
        state.snapshot.error = Some("no install plan is pending".to_string());
        return;
      };
      if pending.token != token {
        state.pending = Some(pending);
        state.snapshot.busy = false;
        state.snapshot.status = "install failed".to_string();
        state.snapshot.error = Some("install plan token is invalid or stale".to_string());
        return;
      }
      if pending.generation != state.snapshot.generation {
        state.snapshot.busy = false;
        state.snapshot.plan = None;
        state.snapshot.status = "install failed".to_string();
        state.snapshot.error = Some("repository catalog changed; review again".to_string());
        return;
      }
      state.snapshot.status = "installing packages".to_string();
      state.snapshot.error = None;
      pending
    };
    let result = self.confirm_inner(&pending);
    let mut state = self.state.lock().unwrap();
    state.snapshot.busy = false;
    state.snapshot.plan = None;
    match &result {
      Ok(outcome) => apply_install_outcome(&mut state.snapshot, outcome),
      Err(error) => {
        state.snapshot.status = "install failed".to_string();
        state.snapshot.error = Some(error.clone());
      }
    }
    drop(state);
    if result.is_ok() {
      if let Err(error) = self.refresh_selections() {
        let mut state = self.state.lock().unwrap();
        state.snapshot.status = "installed; selection refresh failed".to_string();
        state.snapshot.error = Some(error);
      }
    }
  }

  fn confirm_inner(&self, pending: &PendingPlan) -> Result<InstallOutcome, String> {
    let store = PackageStore::new(&self.plugin_root);
    if store.load_active()? != pending.expected {
      return Err("active selection changed while the package transaction was prepared".to_string());
    }
    let _selected = store.discover_active_manifests()?;
    let mut final_entries = pending.expected.entries().clone();
    let mut prepared = Vec::new();
    let changed_ids = changed_release_ids(&pending.resolution.releases, &pending.expected);
    check_legacy_collisions(&self.plugin_root, &changed_ids)?;
    for release in &pending.resolution.releases {
      let same = final_entries
        .get(release.id())
        .is_some_and(|entry| entry.version == *release.version() && entry.repository_url == release.repository_url);
      final_entries.insert(
        release.id().to_string(),
        ActiveEntry {
          version: release.version().clone(),
          repository_url: release.repository_url.clone()
        }
      );
      if !same {
        let bytes = fetch_artifact(&release.download_url, &release.repository_url)?;
        prepared.push(store.prepare_bytes(release, &bytes)?);
      }
    }
    let final_map = ActiveMap::new(final_entries)?;
    store.publish(prepared, &pending.expected, &final_map)?;

    // Publishing active.json is the atomic package transaction boundary.  Only
    // after that succeeds do we hand the newly selected IDs to the loader for
    // runtime staging.  The loader must keep an already resident version
    // resident until its restart/activation boundary; this path reports a
    // queued activation, never a live activation, for a new package.
    if changed_ids.is_empty() {
      return Ok(InstallOutcome::NoRuntimeChange);
    }
    Ok(install_outcome(crate::plugins::loader::stage_installed_outcome(
      self.plugin_root.clone(),
      changed_ids.into_iter().collect()
    )))
  }

  fn cancel(&mut self) {
    let mut state = self.state.lock().unwrap();
    state.pending = None;
    state.snapshot.plan = None;
    state.snapshot.busy = false;
    state.snapshot.status = "install review canceled".to_string();
    state.snapshot.error = None;
  }

  fn refresh_selections(&self) -> Result<(), String> {
    let store = PackageStore::new(&self.plugin_root);
    let selections = store
      .discover_active_manifests()
      .map_err(|error| format!("refresh selected packages: {error}"))?
      .into_iter()
      .map(|item| SelectedVersion {
        id: item.id,
        version: item.version.to_string(),
        repository_url: item.repository_url
      })
      .collect();
    self.state.lock().unwrap().snapshot.selections = selections;
    Ok(())
  }

  fn begin_sync(&self) {
    let mut state = self.state.lock().unwrap();
    // A sync is a new authorization boundary.  Invalidate the old plan and
    // catalog before touching repositories.json so an early config failure
    // cannot leave stale rows installable.
    state.pending = None;
    state.catalogs.clear();
    state.snapshot.catalog = Arc::new(Vec::new());
    state.snapshot.plan = None;
    state.snapshot.generation = state.snapshot.generation.saturating_add(1);
    state.snapshot.busy = true;
    state.snapshot.status = "syncing repositories".to_string();
    state.snapshot.error = None;
  }

  fn fail(&self, error: String) {
    let mut state = self.state.lock().unwrap();
    state.snapshot.busy = false;
    state.snapshot.status = "error".to_string();
    state.snapshot.error = Some(error);
  }
}

fn make_preview(
  token: &str,
  requested: &CatalogRelease,
  resolution: &super::packages::Resolution,
  expected: &ActiveMap,
  generation: u64
) -> InstallPlanPreview {
  let releases = resolution
    .releases
    .iter()
    .map(|release| planned(release, expected.entries().get(release.id())))
    .collect::<Vec<_>>();
  let changed = releases
    .iter()
    .filter(|release| {
      expected.entries().get(&release.id).is_none_or(|entry| {
        entry.version.to_string() != release.version || entry.repository_url != release.repository_url
      })
    })
    .cloned()
    .collect::<Vec<_>>();
  let dependencies = changed
    .iter()
    .filter(|release| release.id != requested.id())
    .cloned()
    .collect();
  InstallPlanPreview {
    token: token.to_string(),
    id: requested.id().to_string(),
    version: requested.version().to_string(),
    root: planned(requested, expected.entries().get(requested.id())),
    dependencies,
    changed,
    generation
  }
}

fn planned(release: &CatalogRelease, previous: Option<&ActiveEntry>) -> PlannedRelease {
  PlannedRelease {
    id: release.id().to_string(),
    version: release.version().to_string(),
    repository_url: release.repository_url.clone(),
    from_version: previous.map(|entry| entry.version.to_string())
  }
}

fn changed_release_ids(releases: &[CatalogRelease], expected: &ActiveMap) -> BTreeSet<String> {
  releases
    .iter()
    .filter(|release| {
      expected
        .entries()
        .get(release.id())
        .is_none_or(|entry| entry.version != *release.version() || entry.repository_url != release.repository_url)
    })
    .map(|release| release.id().to_string())
    .collect()
}

fn install_outcome(outcome: crate::plugins::loader::StageInstalledOutcome) -> InstallOutcome {
  match outcome {
    crate::plugins::loader::StageInstalledOutcome::Queued => InstallOutcome::ActivationQueued,
    crate::plugins::loader::StageInstalledOutcome::RestartRequired => InstallOutcome::RestartRequired,
    crate::plugins::loader::StageInstalledOutcome::Failed => {
      InstallOutcome::StagingFailed("loader could not stage the selected package".to_string())
    }
  }
}

fn apply_install_outcome(snapshot: &mut RepositorySnapshot, outcome: &InstallOutcome) {
  match outcome {
    InstallOutcome::ActivationQueued => {
      snapshot.status = "installed; activation queued".to_string();
      snapshot.error = None;
    }
    InstallOutcome::RestartRequired => {
      snapshot.restart_required = true;
      snapshot.status = "installed; restart required".to_string();
      snapshot.error = None;
    }
    InstallOutcome::NoRuntimeChange => {
      snapshot.status = "installed; no runtime changes".to_string();
      snapshot.error = None;
    }
    InstallOutcome::StagingFailed(error) => {
      snapshot.status = "installed; staging failed".to_string();
      snapshot.error = Some(error.clone());
    }
  }
}

fn selected_tuple(items: &[super::packages::ActiveManifest]) -> Vec<(String, String, String, String)> {
  items
    .iter()
    .map(|item| {
      (
        item.id.clone(),
        item.version.to_string(),
        item.repository_url.clone(),
        item.receipt.sha256.clone()
      )
    })
    .collect()
}

fn check_legacy_collisions(root: &Path, ids: &BTreeSet<String>) -> Result<(), String> {
  if ids.is_empty() {
    return Ok(());
  }
  let entries = match fs::read_dir(root) {
    Ok(entries) => entries,
    Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
    Err(error) => return Err(format!("read legacy plugin candidates: {error}"))
  };
  for entry in entries {
    let path = entry
      .map_err(|error| format!("read legacy plugin candidate: {error}"))?
      .path();
    if !path.is_file() ||
      path.file_name().is_some_and(|name| name == "active.json") ||
      !path
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("json"))
    {
      continue;
    }
    let bytes = fs::read(&path).map_err(|error| format!("read legacy plugin candidate {}: {error}", path.display()))?;
    let manifest: super::packages::PluginManifest = serde_json::from_slice(&bytes)
      .map_err(|error| format!("legacy plugin candidate {} is malformed: {error}", path.display()))?;
    if ids.contains(&manifest.id) {
      return Err(format!(
        "legacy flat install {} for {} blocks managed installation; it was not rewritten",
        path.display(),
        manifest.id
      ));
    }
  }
  Ok(())
}

fn release_snapshot(release: &CatalogRelease) -> CatalogReleaseSnapshot {
  CatalogReleaseSnapshot {
    id: release.id().to_string(),
    version: release.version().to_string(),
    name: release.manifest.name.clone(),
    description: release.manifest.description.clone(),
    game_support: game_support(&release.manifest),
    repository_url: release.repository_url.clone(),
    download_url: release.download_url.clone(),
    sha256: release.sha256.clone(),
    dependencies: release
      .manifest
      .dependencies
      .iter()
      .map(|(id, requirement)| (id.clone(), requirement.to_string()))
      .collect()
  }
}

fn game_support(manifest: &super::packages::PluginManifest) -> String {
  let Some(games) = manifest.games.as_ref().filter(|games| !games.is_empty()) else {
    return if manifest.fingerprint.is_some() {
      "Game-specific build".to_string()
    } else {
      "Game independent".to_string()
    };
  };
  let mut labels = Vec::new();
  for game in games {
    let name = game
      .name
      .as_deref()
      .filter(|name| !name.trim().is_empty())
      .or(game.id.as_deref())
      .unwrap_or("Any game adapter");
    let label = match game.version.as_deref() {
      Some(version) => format!("{name} ({version})"),
      None => name.to_string()
    };
    if !labels.contains(&label) {
      labels.push(label);
    }
  }
  labels.join(" · ")
}

fn status_for(url: &str, state: &str, error: Option<String>, release_count: usize) -> RepositoryStatus {
  RepositoryStatus {
    url: url.to_string(),
    state: state.to_string(),
    release_count,
    error,
    http_warning: Url::parse(url).ok().is_some_and(|parsed| parsed.scheme() == "http")
  }
}

fn validate_url(value: &str) -> Result<String, String> {
  if value.len() > MAX_URL_LENGTH || value.is_empty() {
    return Err(format!("repository URL must be 1..={MAX_URL_LENGTH} bytes"));
  }
  let parsed = Url::parse(value).map_err(|error| format!("invalid repository URL: {error}"))?;
  if !matches!(parsed.scheme(), "http" | "https") {
    return Err("repository URL must use HTTP or HTTPS".to_string());
  }
  if parsed.username() != "" || parsed.password().is_some() {
    return Err("repository URL may not contain credentials".to_string());
  }
  if parsed.fragment().is_some() {
    return Err("repository URL may not contain a fragment".to_string());
  }
  if parsed.host_str().is_none() {
    return Err("repository URL must include a host".to_string());
  }
  Ok(parsed.to_string())
}

fn validate_redirect(from: &Url, location: &str) -> Result<Url, String> {
  let target = from
    .join(location)
    .map_err(|error| format!("invalid redirect: {error}"))?;
  let target_text = validate_url(target.as_str())?;
  let target = Url::parse(&target_text).map_err(|error| error.to_string())?;
  if from.scheme() == "https" && target.scheme() != "https" {
    return Err("HTTPS to HTTP redirect is forbidden".to_string());
  }
  Ok(target)
}

fn fetch_repository(url: &str) -> Result<RepositoryCatalog, String> {
  let bytes = fetch_bytes(url, MAX_METADATA)?;
  let catalog = super::packages::parse_repository(url.to_string(), &bytes)?;
  for release in &catalog.releases {
    validate_artifact_url(&release.download_url, &catalog.repository_url)
      .map_err(|error| format!("{}@{} artifact URL: {error}", release.id(), release.version()))?;
    if release.manifest.name.as_ref().is_some_and(|name| name.len() > MAX_NAME) ||
      release
        .manifest
        .description
        .as_ref()
        .is_some_and(|description| description.len() > MAX_DESCRIPTION) ||
      release.manifest.dependencies.len() > MAX_DEPENDENCIES ||
      release.manifest.required_interfaces.len() > MAX_INTERFACES
    {
      return Err(format!(
        "release {}@{} exceeds metadata bounds",
        release.id(),
        release.version()
      ));
    }
  }
  Ok(catalog)
}

fn validate_artifact_url(artifact_url: &str, repository_url: &str) -> Result<(), String> {
  let artifact = validate_url(artifact_url)?;
  let repository = Url::parse(repository_url).map_err(|error| error.to_string())?;
  let artifact = Url::parse(&artifact).map_err(|error| error.to_string())?;
  if repository.scheme() == "https" && artifact.scheme() != "https" {
    return Err("HTTPS repository may not publish an HTTP artifact".to_string());
  }
  Ok(())
}

fn fetch_artifact(url: &str, repository_url: &str) -> Result<Vec<u8>, String> {
  validate_artifact_url(url, repository_url)?;
  fetch_bytes(url, MAX_ARCHIVE)
}

fn fetch_bytes(start: &str, limit: usize) -> Result<Vec<u8>, String> {
  let agent = ureq::Agent::config_builder()
    .timeout_global(Some(Duration::from_secs(30)))
    .timeout_connect(Some(Duration::from_secs(10)))
    .timeout_per_read(Some(Duration::from_secs(10)))
    .max_redirects(0)
    .max_redirects_will_error(false)
    .http_status_as_error(false)
    .build()
    .new_agent();
  let mut current = Url::parse(&validate_url(start)?).map_err(|error| error.to_string())?;
  for hop in 0..=MAX_REDIRECTS {
    let response = agent
      .get(current.as_str())
      .call()
      .map_err(|error| format!("GET {current}: {error}"))?;
    let status = response.status().as_u16();
    if (300..400).contains(&status) {
      if hop == MAX_REDIRECTS {
        return Err("redirect limit exceeded".to_string());
      }
      let location = response
        .headers()
        .get("location")
        .and_then(|value| value.to_str().ok())
        .ok_or_else(|| format!("HTTP {status} redirect has no Location"))?;
      current = validate_redirect(&current, location)?;
      continue;
    }
    if !(200..300).contains(&status) {
      return Err(format!("HTTP {status} while fetching {current}"));
    }
    if response
      .headers()
      .get("content-length")
      .and_then(|value| value.to_str().ok())
      .and_then(|value| value.parse::<usize>().ok())
      .is_some_and(|length| length > limit)
    {
      return Err(format!("response exceeds {limit} bytes"));
    }
    let (_, body) = response.into_parts();
    let mut reader = body.into_reader().take((limit + 1) as u64);
    let mut bytes = Vec::new();
    reader
      .read_to_end(&mut bytes)
      .map_err(|error| format!("read {current}: {error}"))?;
    if bytes.len() > limit {
      return Err(format!("response exceeds {limit} bytes"));
    }
    return Ok(bytes);
  }
  Err("redirect limit exceeded".to_string())
}

fn repository_file(plugin_root: &Path) -> PathBuf {
  plugin_root.parent().unwrap_or(plugin_root).join("repositories.json")
}

fn load_urls(path: &Path) -> Result<Vec<String>, String> {
  let bytes = match fs::read(path) {
    Ok(bytes) => bytes,
    Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
    Err(error) => return Err(format!("read repositories.json: {error}"))
  };
  let file: RepositoryFile = serde_json::from_slice(&bytes).map_err(|error| format!("repositories.json: {error}"))?;
  if file.schema_version != SCHEMA_VERSION {
    return Err(format!("unsupported repositories.json schema {}", file.schema_version));
  }
  if file.repositories.len() > MAX_REPOSITORIES {
    return Err(format!("repository list exceeds {MAX_REPOSITORIES} entries"));
  }
  file.repositories.into_iter().map(|url| validate_url(&url)).collect()
}

fn save_urls(path: &Path, urls: &[String]) -> Result<(), String> {
  let parent = path
    .parent()
    .ok_or_else(|| "repositories.json has no parent".to_string())?;
  fs::create_dir_all(parent).map_err(|error| format!("create repository config directory: {error}"))?;
  let bytes = serde_json::to_vec_pretty(&RepositoryFile {
    schema_version: SCHEMA_VERSION,
    repositories: urls.to_vec()
  })
  .map_err(|error| error.to_string())?;
  static SEQUENCE: AtomicU64 = AtomicU64::new(1);
  let temp = parent.join(format!(
    ".repositories.json.{}.{}.tmp",
    std::process::id(),
    SEQUENCE.fetch_add(1, Ordering::Relaxed)
  ));
  let mut file = OpenOptions::new()
    .write(true)
    .create_new(true)
    .open(&temp)
    .map_err(|error| format!("create repositories temporary file: {error}"))?;
  file
    .write_all(&bytes)
    .map_err(|error| format!("write repositories temporary file: {error}"))?;
  file
    .sync_all()
    .map_err(|error| format!("sync repositories temporary file: {error}"))?;
  replace_file(&temp, path)?;
  Ok(())
}

#[cfg(windows)]
fn replace_file(temp: &Path, target: &Path) -> Result<(), String> {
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
  if unsafe { MoveFileExW(existing.as_ptr(), replacement.as_ptr(), 0x1 | 0x8) } == 0 {
    return Err(format!("MoveFileExW failed replacing {}", target.display()));
  }
  Ok(())
}

#[cfg(not(windows))]
fn replace_file(temp: &Path, target: &Path) -> Result<(), String> {
  fs::rename(temp, target).map_err(|error| format!("replace repositories.json: {error}"))
}

#[cfg(test)]
mod tests {
  use std::{
    collections::BTreeMap,
    io::{Cursor, Read, Write},
    net::{TcpListener, TcpStream},
    sync::atomic::{AtomicUsize, Ordering},
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH}
  };

  use sha2::{Digest, Sha256};
  use zip::{write::SimpleFileOptions, ZipWriter};

  use super::*;
  use crate::plugins::packages::{manifest::PluginManifest, PackageStore};

  fn temporary_root() -> PathBuf {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    std::env::temp_dir().join(format!("andromeda-repository-service-{nonce}"))
  }

  fn archive(manifest: &PluginManifest) -> Vec<u8> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    writer.start_file("plugin.json", SimpleFileOptions::default()).unwrap();
    writer.write_all(&serde_json::to_vec(manifest).unwrap()).unwrap();
    writer
      .start_file(manifest.binary.to_str().unwrap(), SimpleFileOptions::default())
      .unwrap();
    writer.write_all(b"not executable; fixture only").unwrap();
    writer.finish().unwrap().into_inner()
  }

  fn serve(listener: TcpListener, metadata: Vec<u8>, artifact: Vec<u8>) -> thread::JoinHandle<()> {
    thread::spawn(move || {
      for _ in 0..2 {
        let (mut stream, _) = listener.accept().unwrap();
        let path = request_path(&mut stream);
        let body = if path == "/repo.json" { &metadata } else { &artifact };
        let response = format!(
          "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nContent-Type: application/octet-stream\r\nConnection: close\r\n\r\n",
          body.len()
        );
        stream.write_all(response.as_bytes()).unwrap();
        stream.write_all(body).unwrap();
      }
    })
  }

  fn serve_delayed(listener: TcpListener, metadata: Vec<u8>, delay: Duration) -> thread::JoinHandle<()> {
    thread::spawn(move || {
      let (mut stream, _) = listener.accept().unwrap();
      let _ = request_path(&mut stream);
      thread::sleep(delay);
      let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        metadata.len()
      );
      stream.write_all(response.as_bytes()).unwrap();
      stream.write_all(&metadata).unwrap();
    })
  }

  fn serve_metadata_then_failure(listener: TcpListener, metadata: Vec<u8>) -> thread::JoinHandle<()> {
    thread::spawn(move || {
      for index in 0..2 {
        let (mut stream, _) = listener.accept().unwrap();
        let _ = request_path(&mut stream);
        if index == 0 {
          let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            metadata.len()
          );
          stream.write_all(response.as_bytes()).unwrap();
          stream.write_all(&metadata).unwrap();
        } else {
          stream
            .write_all(b"HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
            .unwrap();
        }
      }
    })
  }

  fn count_requests(listener: TcpListener) -> (Arc<AtomicUsize>, thread::JoinHandle<()>) {
    listener.set_nonblocking(true).unwrap();
    let count = Arc::new(AtomicUsize::new(0));
    let shared = count.clone();
    let handle = thread::spawn(move || {
      for _ in 0..200 {
        match listener.accept() {
          Ok((mut stream, _)) => {
            shared.fetch_add(1, Ordering::Relaxed);
            let _ = request_path(&mut stream);
            break;
          }
          Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
            thread::sleep(Duration::from_millis(5));
          }
          Err(_) => break
        }
      }
    });
    (count, handle)
  }

  fn request_path(stream: &mut TcpStream) -> String {
    let mut bytes = Vec::new();
    let mut chunk = [0u8; 1024];
    loop {
      let read = stream.read(&mut chunk).unwrap();
      if read == 0 {
        break;
      }
      bytes.extend_from_slice(&chunk[..read]);
      if bytes.windows(4).any(|window| window == b"\r\n\r\n") {
        break;
      }
    }
    String::from_utf8_lossy(&bytes)
      .lines()
      .next()
      .and_then(|line| line.split_whitespace().nth(1))
      .unwrap_or("/")
      .to_string()
  }

  #[test]
  fn rejects_unsafe_repository_urls_and_marks_http_warning() {
    assert!(validate_url("file:///repo.json").is_err());
    assert!(validate_url("https://user:password@example.test/repo.json").is_err());
    assert!(validate_url("https://example.test/repo.json#fragment").is_err());
    assert!(status_for("http://example.test/repo.json", "ok", None, 1).http_warning);
    assert!(!status_for("https://example.test/repo.json", "ok", None, 1).http_warning);
  }

  #[test]
  fn rejects_https_downgrade_redirect_without_network() {
    let source = Url::parse("https://example.test/repo.json").unwrap();
    assert!(validate_redirect(&source, "http://example.test/plain.json").is_err());
    assert!(validate_redirect(&source, "/next.json").is_ok());
  }

  #[test]
  fn local_http_metadata_review_confirm_installs_nested_package() {
    let root = temporary_root().join("plugins");
    fs::create_dir_all(&root).unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let repository_url = format!("http://{address}/repo.json");
    let artifact_url = format!("http://{address}/plugin.zip");
    let manifest = PluginManifest {
      id: "fixture.plugin".to_string(),
      binary: PathBuf::from("bin/plugin.dll"),
      abi_major: 1,
      name: Some("Fixture plugin".to_string()),
      description: Some("repository worker fixture".to_string()),
      logo: None,
      required_interfaces: Vec::new(),
      games: None,
      fingerprint: None,
      hot_update: false,
      version: Some(semver::Version::new(1, 0, 0)),
      dependencies: BTreeMap::new()
    };
    let archive = archive(&manifest);
    let hash = Sha256::digest(&archive)
      .iter()
      .map(|byte| format!("{byte:02x}"))
      .collect::<String>();
    let mut release = serde_json::to_value(&manifest).unwrap();
    release["download_url"] = serde_json::Value::String(artifact_url);
    release["sha256"] = serde_json::Value::String(hash);
    let metadata = serde_json::json!({"schema_version": 1, "plugins": [release]});
    let server = serve(listener, serde_json::to_vec(&metadata).unwrap(), archive);
    save_urls(&repository_file(&root), std::slice::from_ref(&repository_url)).unwrap();
    let state = Arc::new(Mutex::new(State {
      snapshot: RepositorySnapshot::default(),
      catalogs: Vec::new(),
      pending: None
    }));
    let mut worker = Worker {
      plugin_root: root.clone(),
      state: state.clone()
    };
    worker.sync();
    assert_eq!(state.lock().unwrap().snapshot.catalog.len(), 1);
    worker.review(
      repository_url.clone(),
      "fixture.plugin".to_string(),
      "1.0.0".to_string()
    );
    let plan = state.lock().unwrap().snapshot.plan.clone().unwrap();
    assert_eq!(plan.root.repository_url, repository_url);
    worker.confirm(plan.token);
    server.join().unwrap();
    let selected = PackageStore::new(&root).discover_active_manifests().unwrap();
    assert_eq!(selected.len(), 1);
    assert_eq!(selected[0].manifest_path, root.join("fixture.plugin/1.0.0/plugin.json"));
    let installed = state.lock().unwrap().snapshot.clone();
    assert!(!installed.restart_required);
    assert_eq!(installed.status, "installed; staging failed");
    assert!(installed.error.is_some());
    assert!(!installed.status.contains("activated"));
    worker.remove(repository_url);
    assert!(load_urls(&repository_file(&root)).unwrap().is_empty());
    assert_eq!(PackageStore::new(&root).discover_active_manifests().unwrap().len(), 1);
    assert_eq!(state.lock().unwrap().snapshot.selections.len(), 1);
    let _ = fs::remove_dir_all(root.parent().unwrap());
  }

  #[test]
  fn changed_release_ids_include_new_and_replaced_selection_only() {
    let unchanged = PluginManifest {
      id: "unchanged.plugin".to_string(),
      binary: PathBuf::from("unchanged.dll"),
      abi_major: 1,
      name: None,
      description: None,
      logo: None,
      required_interfaces: Vec::new(),
      games: None,
      fingerprint: None,
      hot_update: false,
      version: Some(semver::Version::new(1, 0, 0)),
      dependencies: BTreeMap::new()
    };
    let replaced = PluginManifest {
      id: "replaced.plugin".to_string(),
      binary: PathBuf::from("replaced.dll"),
      abi_major: 1,
      name: None,
      description: None,
      logo: None,
      required_interfaces: Vec::new(),
      games: None,
      fingerprint: None,
      hot_update: false,
      version: Some(semver::Version::new(2, 0, 0)),
      dependencies: BTreeMap::new()
    };
    let new_plugin = PluginManifest {
      id: "new.plugin".to_string(),
      binary: PathBuf::from("new.dll"),
      abi_major: 1,
      name: None,
      description: None,
      logo: None,
      required_interfaces: Vec::new(),
      games: None,
      fingerprint: None,
      hot_update: false,
      version: Some(semver::Version::new(1, 0, 0)),
      dependencies: BTreeMap::new()
    };
    let release = |manifest: PluginManifest| CatalogRelease {
      manifest,
      download_url: "https://example.test/plugin.zip".to_string(),
      sha256: "a".repeat(64),
      repository_url: "https://example.test/repository.json".to_string()
    };
    let releases = vec![release(unchanged), release(replaced), release(new_plugin)];
    let mut entries = BTreeMap::new();
    entries.insert(
      "unchanged.plugin".to_string(),
      ActiveEntry {
        version: semver::Version::new(1, 0, 0),
        repository_url: "https://example.test/repository.json".to_string()
      }
    );
    entries.insert(
      "replaced.plugin".to_string(),
      ActiveEntry {
        version: semver::Version::new(1, 0, 0),
        repository_url: "https://example.test/repository.json".to_string()
      }
    );
    let changed = changed_release_ids(&releases, &ActiveMap::new(entries).unwrap());
    assert_eq!(
      changed.into_iter().collect::<Vec<_>>(),
      vec!["new.plugin".to_string(), "replaced.plugin".to_string()]
    );
  }

  #[test]
  fn stage_outcomes_have_truthful_statuses() {
    let cases = [
      (
        crate::plugins::loader::StageInstalledOutcome::Queued,
        "installed; activation queued",
        false
      ),
      (
        crate::plugins::loader::StageInstalledOutcome::RestartRequired,
        "installed; restart required",
        true
      ),
      (
        crate::plugins::loader::StageInstalledOutcome::Failed,
        "installed; staging failed",
        false
      )
    ];
    for (loader_outcome, status, restart_required) in cases {
      let mut snapshot = RepositorySnapshot::default();
      let outcome = install_outcome(loader_outcome);
      apply_install_outcome(&mut snapshot, &outcome);
      assert_eq!(snapshot.status, status);
      assert_eq!(snapshot.restart_required, restart_required);
      assert!(!snapshot.status.contains("active"));
    }
  }

  #[test]
  fn public_add_returns_before_delayed_worker_sync_finishes() {
    let root = temporary_root().join("plugins");
    fs::create_dir_all(&root).unwrap();
    initialize(root.clone()).unwrap();
    for _ in 0..100 {
      if !snapshot().busy {
        break;
      }
      thread::sleep(Duration::from_millis(5));
    }
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/repo.json", listener.local_addr().unwrap());
    let persisted_url = url.clone();
    let metadata = serde_json::to_vec(&serde_json::json!({"schema_version": 1, "plugins": []})).unwrap();
    let server = serve_delayed(listener, metadata, Duration::from_millis(300));
    let started = Instant::now();
    add(url).unwrap();
    assert!(started.elapsed() < Duration::from_millis(200));
    assert!(snapshot().busy);
    server.join().unwrap();
    for _ in 0..200 {
      if !snapshot().busy {
        break;
      }
      thread::sleep(Duration::from_millis(5));
    }
    assert!(!snapshot().busy);
    assert_eq!(load_urls(&repository_file(&root)).unwrap(), vec![persisted_url.clone()]);
    let started = Instant::now();
    review_install(persisted_url.clone(), "missing.plugin".to_string(), "1.0.0".to_string()).unwrap();
    assert!(started.elapsed() < Duration::from_millis(200));
    for _ in 0..100 {
      if !snapshot().busy {
        break;
      }
      thread::sleep(Duration::from_millis(5));
    }
    let started = Instant::now();
    confirm_install("no-plan".to_string()).unwrap();
    assert!(started.elapsed() < Duration::from_millis(200));
    for _ in 0..100 {
      if !snapshot().busy {
        break;
      }
      thread::sleep(Duration::from_millis(5));
    }
    let started = Instant::now();
    cancel_plan().unwrap();
    assert!(started.elapsed() < Duration::from_millis(200));
    let _ = fs::remove_dir_all(root.parent().unwrap());
  }

  #[test]
  fn failed_source_clears_previous_catalog_rows_and_preserves_error() {
    let root = temporary_root().join("plugins");
    fs::create_dir_all(&root).unwrap();
    let url = "http://127.0.0.1:9/repo.json".to_string();
    save_urls(&repository_file(&root), std::slice::from_ref(&url)).unwrap();
    let stale = CatalogReleaseSnapshot {
      id: "stale.plugin".to_string(),
      version: "1.0.0".to_string(),
      name: None,
      description: None,
      game_support: "Game independent".to_string(),
      repository_url: url.clone(),
      download_url: "http://127.0.0.1:9/stale.zip".to_string(),
      sha256: "a".repeat(64),
      dependencies: BTreeMap::new()
    };
    let state = Arc::new(Mutex::new(State {
      snapshot: RepositorySnapshot {
        repositories: vec![status_for(&url, "ok", None, 1)],
        catalog: Arc::new(vec![stale]),
        ..RepositorySnapshot::default()
      },
      catalogs: Vec::new(),
      pending: None
    }));
    let mut worker = Worker {
      plugin_root: root.clone(),
      state: state.clone()
    };
    worker.sync();
    let snapshot = state.lock().unwrap().snapshot.clone();
    assert!(snapshot.catalog.is_empty());
    assert_eq!(snapshot.repositories[0].state, "error");
    assert!(snapshot.repositories[0].error.is_some());
    let _ = fs::remove_dir_all(root.parent().unwrap());
  }

  #[test]
  fn sync_config_failure_invalidates_review_before_any_artifact_request() {
    let root = temporary_root().join("plugins");
    fs::create_dir_all(&root).unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let artifact_url = format!("http://{}/artifact.zip", listener.local_addr().unwrap());
    let (requests, server) = count_requests(listener);
    let repository_url = "http://example.test/repository.json".to_string();

    let old_manifest = PluginManifest {
      id: "existing.plugin".to_string(),
      binary: PathBuf::from("existing.dll"),
      abi_major: 1,
      name: None,
      description: None,
      logo: None,
      required_interfaces: Vec::new(),
      games: None,
      fingerprint: None,
      hot_update: false,
      version: Some(semver::Version::new(1, 0, 0)),
      dependencies: BTreeMap::new()
    };
    let old_archive = archive(&old_manifest);
    let old_release = CatalogRelease {
      manifest: old_manifest,
      download_url: "http://old.example/existing.zip".to_string(),
      sha256: Sha256::digest(&old_archive)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect(),
      repository_url: "http://old.example/repository.json".to_string()
    };
    let store = PackageStore::new(&root);
    let prepared = store.prepare_bytes(&old_release, &old_archive).unwrap();
    let mut old_entries = BTreeMap::new();
    old_entries.insert(
      old_release.id().to_string(),
      ActiveEntry {
        version: old_release.version().clone(),
        repository_url: old_release.repository_url.clone()
      }
    );
    let old_map = ActiveMap::new(old_entries).unwrap();
    store.publish(vec![prepared], &ActiveMap::default(), &old_map).unwrap();
    let active_before = fs::read(root.join("active.json")).unwrap();

    let requested_manifest = PluginManifest {
      id: "new.plugin".to_string(),
      binary: PathBuf::from("new.dll"),
      abi_major: 1,
      name: None,
      description: None,
      logo: None,
      required_interfaces: Vec::new(),
      games: None,
      fingerprint: None,
      hot_update: false,
      version: Some(semver::Version::new(1, 0, 0)),
      dependencies: BTreeMap::new()
    };
    let requested = CatalogRelease {
      manifest: requested_manifest,
      download_url: artifact_url,
      sha256: "c".repeat(64),
      repository_url: repository_url.clone()
    };
    save_urls(&repository_file(&root), std::slice::from_ref(&repository_url)).unwrap();
    let state = Arc::new(Mutex::new(State {
      snapshot: RepositorySnapshot {
        repositories: vec![status_for(&repository_url, "ok", None, 1)],
        catalog: Arc::new(vec![release_snapshot(&requested)]),
        generation: 12,
        ..RepositorySnapshot::default()
      },
      catalogs: vec![RepositoryCatalog {
        repository_url: repository_url.clone(),
        releases: vec![requested]
      }],
      pending: None
    }));
    let mut worker = Worker {
      plugin_root: root.clone(),
      state: state.clone()
    };
    worker.review(repository_url, "new.plugin".to_string(), "1.0.0".to_string());
    let token = state.lock().unwrap().snapshot.plan.as_ref().unwrap().token.clone();
    fs::write(repository_file(&root), b"{ malformed configuration").unwrap();
    worker.sync();
    let failed_sync = state.lock().unwrap().snapshot.clone();
    assert!(failed_sync.plan.is_none());
    assert!(failed_sync.catalog.is_empty());
    assert!(failed_sync.error.is_some());
    worker.confirm(token);
    server.join().unwrap();
    assert_eq!(requests.load(Ordering::Relaxed), 0);
    assert_eq!(fs::read(root.join("active.json")).unwrap(), active_before);
    assert_eq!(store.load_active().unwrap(), old_map);
    let _ = fs::remove_dir_all(root.parent().unwrap());
  }

  #[test]
  fn legacy_flat_dependency_collision_is_detected_without_rewriting() {
    let root = temporary_root().join("plugins");
    fs::create_dir_all(&root).unwrap();
    let legacy = PluginManifest {
      id: "transitive.dependency".to_string(),
      binary: PathBuf::from("dependency.dll"),
      abi_major: 1,
      name: None,
      description: None,
      logo: None,
      required_interfaces: Vec::new(),
      games: None,
      fingerprint: None,
      hot_update: false,
      version: None,
      dependencies: BTreeMap::new()
    };
    let legacy_path = root.join("legacy.json");
    fs::write(&legacy_path, serde_json::to_vec(&legacy).unwrap()).unwrap();
    let ids = ["root.plugin".to_string(), "transitive.dependency".to_string()]
      .into_iter()
      .collect::<BTreeSet<_>>();
    let error = check_legacy_collisions(&root, &ids).unwrap_err();
    assert!(error.contains("transitive.dependency"));
    assert!(legacy_path.is_file());
    fs::remove_file(&legacy_path).unwrap();
    fs::write(root.join("malformed.json"), b"not json").unwrap();
    assert!(check_legacy_collisions(&root, &ids).unwrap_err().contains("malformed"));
    let _ = fs::remove_dir_all(root.parent().unwrap());
  }

  #[test]
  fn stale_review_token_is_invalidated_before_install() {
    let root = temporary_root().join("plugins");
    fs::create_dir_all(&root).unwrap();
    let url = "http://example.test/repo.json".to_string();
    let manifest = PluginManifest {
      id: "stale.plugin".to_string(),
      binary: PathBuf::from("plugin.dll"),
      abi_major: 1,
      name: None,
      description: None,
      logo: None,
      required_interfaces: Vec::new(),
      games: None,
      fingerprint: None,
      hot_update: false,
      version: Some(semver::Version::new(1, 0, 0)),
      dependencies: BTreeMap::new()
    };
    let release = CatalogRelease {
      manifest,
      download_url: "http://example.test/stale.zip".to_string(),
      sha256: "a".repeat(64),
      repository_url: url.clone()
    };
    let state = Arc::new(Mutex::new(State {
      snapshot: RepositorySnapshot {
        generation: 7,
        catalog: Arc::new(vec![release_snapshot(&release)]),
        ..RepositorySnapshot::default()
      },
      catalogs: vec![RepositoryCatalog {
        repository_url: url.clone(),
        releases: vec![release]
      }],
      pending: None
    }));
    let mut worker = Worker {
      plugin_root: root.clone(),
      state: state.clone()
    };
    worker.review(url, "stale.plugin".to_string(), "1.0.0".to_string());
    let token = state.lock().unwrap().snapshot.plan.as_ref().unwrap().token.clone();
    state.lock().unwrap().snapshot.generation += 1;
    worker.confirm(token);
    let snapshot = state.lock().unwrap().snapshot.clone();
    assert!(!snapshot.busy);
    assert!(snapshot.plan.is_none());
    assert!(snapshot.error.unwrap().contains("changed"));
    assert!(PackageStore::new(&root).load_active().unwrap().entries().is_empty());
    let _ = fs::remove_dir_all(root.parent().unwrap());
  }

  #[test]
  fn failed_dependency_download_preserves_old_active_map() {
    let root = temporary_root().join("plugins");
    fs::create_dir_all(&root).unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let repository_url = format!("http://{address}/repo.json");
    let artifact_url = format!("http://{address}/package.zip");
    let dependency = PluginManifest {
      id: "transitive.dependency".to_string(),
      binary: PathBuf::from("dependency.dll"),
      abi_major: 1,
      name: None,
      description: None,
      logo: None,
      required_interfaces: Vec::new(),
      games: None,
      fingerprint: None,
      hot_update: false,
      version: Some(semver::Version::new(1, 0, 0)),
      dependencies: BTreeMap::new()
    };
    let mut requirements = BTreeMap::new();
    requirements.insert(
      "transitive.dependency".to_string(),
      semver::VersionReq::parse("^1.0.0").unwrap()
    );
    let root_manifest = PluginManifest {
      id: "root.plugin".to_string(),
      binary: PathBuf::from("root.dll"),
      abi_major: 1,
      name: None,
      description: None,
      logo: None,
      required_interfaces: Vec::new(),
      games: None,
      fingerprint: None,
      hot_update: false,
      version: Some(semver::Version::new(1, 0, 0)),
      dependencies: requirements
    };
    let dependency_release = serde_json::to_value(&dependency).unwrap();
    let mut root_release = serde_json::to_value(&root_manifest).unwrap();
    let mut dependency_release = dependency_release;
    dependency_release["download_url"] = serde_json::Value::String(artifact_url.clone());
    dependency_release["sha256"] = serde_json::Value::String("a".repeat(64));
    root_release["download_url"] = serde_json::Value::String(artifact_url);
    root_release["sha256"] = serde_json::Value::String("b".repeat(64));
    let metadata = serde_json::to_vec(&serde_json::json!({
      "schema_version": 1,
      "plugins": [dependency_release, root_release]
    }))
    .unwrap();
    let server = serve_metadata_then_failure(listener, metadata);
    save_urls(&repository_file(&root), std::slice::from_ref(&repository_url)).unwrap();
    let state = Arc::new(Mutex::new(State {
      snapshot: RepositorySnapshot::default(),
      catalogs: Vec::new(),
      pending: None
    }));
    let mut worker = Worker {
      plugin_root: root.clone(),
      state: state.clone()
    };
    worker.sync();
    worker.review(repository_url, "root.plugin".to_string(), "1.0.0".to_string());
    let token = state.lock().unwrap().snapshot.plan.as_ref().unwrap().token.clone();
    worker.confirm(token);
    server.join().unwrap();
    assert!(PackageStore::new(&root).load_active().unwrap().entries().is_empty());
    assert!(state.lock().unwrap().snapshot.error.is_some());
    let _ = fs::remove_dir_all(root.parent().unwrap());
  }
}
