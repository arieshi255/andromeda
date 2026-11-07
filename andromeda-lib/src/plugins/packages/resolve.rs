use std::collections::{BTreeMap, BTreeSet};

use semver::{Version, VersionReq};

use super::{
  catalog::{exact_requirement, CatalogRelease, RepositoryCatalog},
  manifest::validate_id,
  store::{ActiveManifest, InstallReceipt}
};

const MAX_SEARCH_NODES: usize = 4096;

/// A selected-package snapshot comes from store discovery, not from the live
/// repository set.  Its receipt is the authority for an installed artifact.
pub(crate) struct ResolveRequest<'a> {
  pub(crate) requested: &'a CatalogRelease,
  pub(crate) repositories: &'a [RepositoryCatalog],
  pub(crate) selected: &'a [ActiveManifest]
}

#[derive(Clone, Debug)]
pub(crate) struct Resolution {
  pub(crate) releases: Vec<CatalogRelease>
}

#[derive(Clone)]
struct Constraint {
  requirement: VersionReq,
  source: String
}

#[derive(Clone, Default)]
struct State {
  assignments: BTreeMap<String, CatalogRelease>,
  constraints: BTreeMap<String, Vec<Constraint>>,
  source_pins: BTreeMap<String, String>,
  preferences: BTreeMap<String, CatalogRelease>,
  required_roots: BTreeSet<String>,
  requested: Option<CatalogRelease>
}

struct SearchContext {
  nodes: usize,
  diagnostics: BTreeSet<String>
}

enum SearchFailure {
  Global(String),
  Budget { limit: usize }
}

pub(crate) fn resolve(request: ResolveRequest<'_>) -> Result<Resolution, String> {
  request.requested.manifest.validate_managed()?;
  validate_requested_snapshot(request.requested, request.repositories)?;

  let mut state = State::default();
  let mut selected_by_id = BTreeMap::new();
  for selected in request.selected {
    let installed = selected_release(selected)?;
    if selected_by_id
      .insert(installed.id().to_string(), installed.clone())
      .is_some()
    {
      return Err(format!("selected snapshot repeats plugin {}", installed.id()));
    }
    state.required_roots.insert(installed.id().to_string());
    state
      .source_pins
      .insert(installed.id().to_string(), installed.repository_url.clone());
    state.preferences.insert(installed.id().to_string(), installed);
  }

  if let Some(installed) = selected_by_id.get(request.requested.id()) {
    if installed.repository_url != request.requested.repository_url {
      return Err(format!(
        "installing {} would switch its existing repository",
        request.requested.id()
      ));
    }
  }
  state.required_roots.insert(request.requested.id().to_string());
  state.source_pins.insert(
    request.requested.id().to_string(),
    request.requested.repository_url.clone()
  );
  state.requested = Some(request.requested.clone());

  let mut context = SearchContext {
    nodes: 0,
    diagnostics: BTreeSet::new()
  };
  let Some(state) = search(&state, request.repositories, &mut context).map_err(search_error)? else {
    let detail = if context.diagnostics.is_empty() {
      "no compatible dependency assignment".to_string()
    } else {
      context.diagnostics.into_iter().collect::<Vec<_>>().join("; ")
    };
    return Err(format!("no compatible dependency resolution: {detail}"));
  };
  let releases = topological_order(&state.assignments)?;
  Ok(Resolution { releases })
}

fn search_error(error: SearchFailure) -> String {
  match error {
    SearchFailure::Global(detail) => detail,
    SearchFailure::Budget { limit } => format!("dependency resolution search budget exhausted after {limit} states")
  }
}

fn search(
  state: &State,
  repositories: &[RepositoryCatalog],
  context: &mut SearchContext
) -> Result<Option<State>, SearchFailure> {
  context.nodes += 1;
  if context.nodes > MAX_SEARCH_NODES {
    return Err(SearchFailure::Budget {
      limit: MAX_SEARCH_NODES
    });
  }
  let next = pending_ids(state)
    .into_iter()
    .find(|id| !state.assignments.contains_key(id));
  let Some(id) = next else {
    if has_cycle(&state.assignments) {
      context.diagnostics.insert("dependency cycle".to_string());
      return Ok(None);
    }
    return Ok(Some(state.clone()));
  };

  let candidates = candidates_for(&id, state, repositories)?;
  if candidates.is_empty() {
    context.diagnostics.insert(format!("missing candidate for {id}"));
    return Ok(None);
  }
  let mut branch_was_viable = false;
  for candidate in candidates {
    if !satisfies(&candidate, state.constraints.get(&id).map_or(&[], Vec::as_slice)) {
      continue;
    }
    branch_was_viable = true;
    let mut branch = state.clone();
    branch.assignments.insert(id.clone(), candidate.clone());
    let mut valid = true;
    for (dependency, requirement) in &candidate.manifest.dependencies {
      if add_constraint(&mut branch, dependency, requirement.clone(), &id).is_err() {
        valid = false;
        break;
      }
    }
    if !valid || has_cycle(&branch.assignments) {
      continue;
    }
    if let Some(result) = search(&branch, repositories, context)? {
      return Ok(Some(result));
    }
  }
  if !branch_was_viable {
    let requirements = state
      .constraints
      .get(&id)
      .map(|constraints| {
        constraints
          .iter()
          .map(|constraint| constraint.requirement.to_string())
          .collect::<Vec<_>>()
          .join(", ")
      })
      .unwrap_or_else(|| "none".to_string());
    context
      .diagnostics
      .insert(format!("no release for {id} satisfies [{requirements}]"));
  }
  Ok(None)
}

fn pending_ids(state: &State) -> BTreeSet<String> {
  state
    .required_roots
    .iter()
    .chain(state.constraints.keys())
    .cloned()
    .collect()
}

fn candidates_for(
  id: &str,
  state: &State,
  repositories: &[RepositoryCatalog]
) -> Result<Vec<CatalogRelease>, SearchFailure> {
  if let Some(requested) = &state.requested {
    if requested.id() == id {
      return Ok(vec![requested.clone()]);
    }
  }
  let pinned = state.source_pins.get(id);
  let mut sources = BTreeSet::new();
  let mut candidates = Vec::new();
  if let Some(preference) = state.preferences.get(id) {
    candidates.push(preference.clone());
  }
  for repository in repositories {
    for release in &repository.releases {
      if release.id() != id {
        continue;
      }
      sources.insert(release.repository_url.clone());
      if pinned.is_none_or(|source| source == &release.repository_url) {
        if let Some(preference) = state.preferences.get(id) {
          if same_version(release, preference) && !same_artifact(release, preference) {
            // A changed catalog row must not replace a pinned installed
            // artifact at the same full version.  The installed preference
            // remains usable independently of this repository row.
            continue;
          }
        }
        candidates.push(release.clone());
      }
    }
  }
  if pinned.is_none() && sources.len() > 1 {
    return Err(SearchFailure::Global(format!(
      "plugin ID {id} is supplied by multiple repositories"
    )));
  }
  deduplicate_artifacts(&mut candidates);
  let preference = state.preferences.get(id);
  candidates.sort_by(|left, right| {
    let left_current = preference.is_some_and(|current| same_artifact(left, current));
    let right_current = preference.is_some_and(|current| same_artifact(right, current));
    right_current
      .cmp(&left_current)
      .then_with(|| right.version().cmp(left.version()))
      .then_with(|| right.version().to_string().cmp(&left.version().to_string()))
      .then_with(|| left.repository_url.cmp(&right.repository_url))
      .then_with(|| left.sha256.cmp(&right.sha256))
  });
  Ok(candidates)
}

fn deduplicate_artifacts(candidates: &mut Vec<CatalogRelease>) {
  let mut seen = BTreeSet::new();
  candidates.retain(|candidate| seen.insert(artifact_key(candidate)));
}

fn add_constraint(state: &mut State, id: &str, requirement: VersionReq, source: &str) -> Result<(), String> {
  validate_id(id)?;
  state.constraints.entry(id.to_string()).or_default().push(Constraint {
    requirement,
    source: source.to_string()
  });
  if let Some(selected) = state.assignments.get(id) {
    if !satisfies(selected, state.constraints.get(id).expect("constraint was inserted")) {
      return Err(format!("{id} violates a dependency requirement introduced by {source}"));
    }
  }
  Ok(())
}

fn satisfies(release: &CatalogRelease, constraints: &[Constraint]) -> bool {
  constraints
    .iter()
    .all(|constraint| constraint.requirement.matches(release.version()))
}

fn selected_release(selected: &ActiveManifest) -> Result<CatalogRelease, String> {
  selected.manifest.validate_managed()?;
  if selected.id != selected.manifest.id ||
    selected.version.to_string() != selected.manifest.managed_version()?.to_string()
  {
    return Err(format!(
      "selected manifest does not match {}@{}",
      selected.id, selected.version
    ));
  }
  validate_receipt(&selected.receipt, &selected.id, &selected.version)?;
  if selected.repository_url != selected.receipt.repository_url {
    return Err(format!(
      "selected provenance does not match {}@{}",
      selected.id, selected.version
    ));
  }
  Ok(CatalogRelease {
    manifest: selected.manifest.clone(),
    download_url: selected.receipt.download_url.clone(),
    sha256: selected.receipt.sha256.to_ascii_lowercase(),
    repository_url: selected.receipt.repository_url.clone()
  })
}

fn validate_receipt(receipt: &InstallReceipt, id: &str, version: &Version) -> Result<(), String> {
  if receipt.id != id || receipt.version.to_string() != version.to_string() {
    return Err(format!("selected receipt does not match {id}@{version}"));
  }
  if receipt.sha256.len() != 64 || !receipt.sha256.bytes().all(|byte| byte.is_ascii_hexdigit()) {
    return Err(format!("selected receipt for {id}@{version} has an invalid SHA-256"));
  }
  if receipt.download_url.is_empty() || receipt.repository_url.is_empty() {
    return Err(format!("selected receipt for {id}@{version} has empty provenance"));
  }
  Ok(())
}

fn validate_requested_snapshot(requested: &CatalogRelease, repositories: &[RepositoryCatalog]) -> Result<(), String> {
  let mut sources = BTreeSet::new();
  let mut exact = 0usize;
  let mut same_version_rows = 0usize;
  for repository in repositories {
    for release in &repository.releases {
      if release.id() != requested.id() {
        continue;
      }
      sources.insert(release.repository_url.clone());
      if same_version(release, requested) {
        same_version_rows += 1;
      }
      if same_artifact(release, requested) {
        exact += 1;
      }
    }
  }
  if sources.len() > 1 {
    return Err(format!(
      "plugin ID {} is supplied by multiple repositories",
      requested.id()
    ));
  }
  if same_version_rows != 1 || exact != 1 {
    return Err(format!(
      "requested {}@{} is stale or absent from the catalog snapshot",
      requested.id(),
      requested.version()
    ));
  }
  Ok(())
}

fn artifact_key(release: &CatalogRelease) -> String {
  format!(
    "{}\u{0}{}\u{0}{}\u{0}{}\u{0}{}",
    release.id(),
    release.version(),
    release.download_url,
    release.sha256.to_ascii_lowercase(),
    release.repository_url
  )
}

fn same_version(left: &CatalogRelease, right: &CatalogRelease) -> bool {
  left.version().to_string() == right.version().to_string()
}

fn same_artifact(left: &CatalogRelease, right: &CatalogRelease) -> bool {
  left.manifest == right.manifest &&
    left.version().to_string() == right.version().to_string() &&
    left.download_url == right.download_url &&
    left.sha256.eq_ignore_ascii_case(&right.sha256) &&
    left.repository_url == right.repository_url
}

fn has_cycle(assignments: &BTreeMap<String, CatalogRelease>) -> bool {
  fn visit(
    id: &str,
    assignments: &BTreeMap<String, CatalogRelease>,
    visiting: &mut BTreeSet<String>,
    done: &mut BTreeSet<String>
  ) -> bool {
    if done.contains(id) {
      return false;
    }
    if !visiting.insert(id.to_string()) {
      return true;
    }
    if let Some(release) = assignments.get(id) {
      for dependency in release.manifest.dependencies.keys() {
        if assignments.contains_key(dependency) && visit(dependency, assignments, visiting, done) {
          return true;
        }
      }
    }
    visiting.remove(id);
    done.insert(id.to_string());
    false
  }
  let mut visiting = BTreeSet::new();
  let mut done = BTreeSet::new();
  assignments
    .keys()
    .any(|id| visit(id, assignments, &mut visiting, &mut done))
}

fn topological_order(assignments: &BTreeMap<String, CatalogRelease>) -> Result<Vec<CatalogRelease>, String> {
  fn visit(
    id: &str,
    assignments: &BTreeMap<String, CatalogRelease>,
    seen: &mut BTreeSet<String>,
    output: &mut Vec<CatalogRelease>
  ) {
    if !seen.insert(id.to_string()) {
      return;
    }
    if let Some(release) = assignments.get(id) {
      for dependency in release.manifest.dependencies.keys() {
        if assignments.contains_key(dependency) {
          visit(dependency, assignments, seen, output);
        }
      }
      output.push(release.clone());
    }
  }
  let mut seen = BTreeSet::new();
  let mut output = Vec::new();
  for id in assignments.keys() {
    visit(id, assignments, &mut seen, &mut output);
  }
  if output.len() != assignments.len() {
    return Err("resolution contains an unselected dependency".to_string());
  }
  Ok(output)
}

#[cfg(test)]
mod tests {
  use std::{collections::BTreeMap, path::PathBuf};

  use semver::{Version, VersionReq};

  use super::*;
  use crate::plugins::packages::manifest::PluginManifest;
  use crate::plugins::packages::{ActiveManifest, InstallReceipt};

  fn release(repository: &str, id: &str, version: &str, dependencies: &[(&str, &str)]) -> CatalogRelease {
    CatalogRelease {
      manifest: PluginManifest {
        id: id.to_string(),
        binary: PathBuf::from("plugin.dll"),
        abi_major: 1,
        hot_update: false,
        name: None,
        description: None,
        logo: None,
        required_interfaces: Vec::new(),
        games: None,
        fingerprint: None,
        version: Some(Version::parse(version).unwrap()),
        dependencies: dependencies
          .iter()
          .map(|(dependency, requirement)| ((*dependency).to_string(), VersionReq::parse(requirement).unwrap()))
          .collect()
      },
      download_url: format!("{repository}/{id}-{version}.zip"),
      sha256: "aa".repeat(32),
      repository_url: repository.to_string()
    }
  }

  fn repository(url: &str, releases: Vec<CatalogRelease>) -> RepositoryCatalog {
    RepositoryCatalog {
      repository_url: url.to_string(),
      releases
    }
  }

  fn selected(release: &CatalogRelease) -> ActiveManifest {
    ActiveManifest {
      id: release.id().to_string(),
      version: release.version().clone(),
      manifest_path: PathBuf::from(format!("{}/plugin.json", release.id())),
      manifest: release.manifest.clone(),
      repository_url: release.repository_url.clone(),
      receipt: InstallReceipt {
        id: release.id().to_string(),
        version: release.version().clone(),
        sha256: release.sha256.clone(),
        size: 10,
        download_url: release.download_url.clone(),
        repository_url: release.repository_url.clone()
      }
    }
  }

  fn resolve_one(
    requested: &CatalogRelease,
    repositories: &[RepositoryCatalog],
    selected: &[ActiveManifest]
  ) -> Result<Resolution, String> {
    resolve(ResolveRequest {
      requested,
      repositories,
      selected
    })
  }

  fn versions(resolution: &Resolution) -> BTreeMap<String, String> {
    resolution
      .releases
      .iter()
      .map(|release| (release.id().to_string(), release.version().to_string()))
      .collect()
  }

  #[test]
  fn active_dependency_is_a_preference_and_can_upgrade() {
    let old_app = release("https://one", "app", "1.0.0", &[("dep", ">=1")]);
    let new_app = release("https://one", "app", "2.0.0", &[("dep", ">=2")]);
    let dep_one = release("https://one", "dep", "1.0.0", &[]);
    let dep_two = release("https://one", "dep", "2.0.0", &[]);
    let repositories = vec![repository(
      "https://one",
      vec![old_app.clone(), new_app.clone(), dep_one.clone(), dep_two.clone()]
    )];
    let result = resolve_one(&new_app, &repositories, &[selected(&old_app), selected(&dep_one)]).unwrap();
    assert_eq!(versions(&result)["app"], "2.0.0");
    assert_eq!(versions(&result)["dep"], "2.0.0");
  }

  #[test]
  fn superseded_root_edges_do_not_leak_constraints() {
    let old_app = release("https://one", "app", "1.0.0", &[("dep", "=1.0.0")]);
    let new_app = release("https://one", "app", "2.0.0", &[("dep", "=2.0.0")]);
    let dep_one = release("https://one", "dep", "1.0.0", &[]);
    let dep_two = release("https://one", "dep", "2.0.0", &[]);
    let repositories = vec![repository(
      "https://one",
      vec![old_app.clone(), new_app.clone(), dep_one.clone(), dep_two.clone()]
    )];
    let result = resolve_one(&new_app, &repositories, &[selected(&old_app), selected(&dep_one)]).unwrap();
    assert_eq!(versions(&result)["dep"], "2.0.0");
  }

  #[test]
  fn retained_reverse_dependency_rejects_incompatible_requested_upgrade() {
    let app = release("https://one", "app", "1.0.0", &[("dep", "=1.0.0")]);
    let dep_one = release("https://one", "dep", "1.0.0", &[]);
    let dep_two = release("https://one", "dep", "2.0.0", &[]);
    let repositories = vec![repository(
      "https://one",
      vec![app.clone(), dep_one.clone(), dep_two.clone()]
    )];
    let error = resolve_one(&dep_two, &repositories, &[selected(&app), selected(&dep_one)]).unwrap_err();
    assert!(error.contains("no compatible") || error.contains("violates"));
  }

  #[test]
  fn selected_snapshot_survives_unavailable_repository_without_source_takeover() {
    let keep = release("https://old", "keep", "1.0.0", &[]);
    let takeover = release("https://new", "keep", "2.0.0", &[]);
    let requested = release("https://new", "new", "1.0.0", &[]);
    let repositories = vec![repository("https://new", vec![requested.clone(), takeover])];
    let result = resolve_one(&requested, &repositories, &[selected(&keep)]).unwrap();
    assert_eq!(versions(&result)["keep"], "1.0.0");
    assert_eq!(versions(&result)["new"], "1.0.0");
  }

  #[test]
  fn missing_candidate_backtracks_to_lower_release() {
    let app = release("https://one", "app", "1.0.0", &[("dep", ">=1")]);
    let bad = release("https://one", "dep", "2.0.0", &[("absent", ">=1")]);
    let good = release("https://one", "dep", "1.0.0", &[]);
    let repositories = vec![repository("https://one", vec![app.clone(), bad, good])];
    let result = resolve_one(&app, &repositories, &[]).unwrap();
    assert_eq!(versions(&result)["dep"], "1.0.0");
  }

  #[test]
  fn cyclic_candidate_backtracks_to_acyclic_release() {
    let app = release("https://one", "app", "1.0.0", &[("dep", ">=1")]);
    let cyclic = release("https://one", "dep", "2.0.0", &[("dep", ">=2")]);
    let acyclic = release("https://one", "dep", "1.0.0", &[]);
    let repositories = vec![repository("https://one", vec![app.clone(), cyclic, acyclic])];
    let result = resolve_one(&app, &repositories, &[]).unwrap();
    assert_eq!(versions(&result)["dep"], "1.0.0");
  }

  #[test]
  fn exact_requested_artifact_rejects_build_hash_manifest_and_source_drift() {
    let requested = release("https://one", "app", "1.0.0+build-a", &[]);
    let build_drift = release("https://one", "app", "1.0.0+build-b", &[]);
    let repository_drift = release("https://two", "app", "1.0.0+build-a", &[]);
    assert!(
      resolve_one(&requested, &[repository("https://one", vec![build_drift])], &[])
        .unwrap_err()
        .contains("stale")
    );
    assert!(resolve_one(
      &requested,
      &[repository("https://one", vec![requested.clone(), repository_drift])],
      &[]
    )
    .unwrap_err()
    .contains("multiple repositories"));

    let mut changed = requested.clone();
    changed.sha256 = "bb".repeat(32);
    assert!(
      resolve_one(&requested, &[repository("https://one", vec![changed])], &[])
        .unwrap_err()
        .contains("stale")
    );

    let mut changed_manifest = requested.clone();
    changed_manifest.manifest.name = Some("changed".to_string());
    assert!(
      resolve_one(&requested, &[repository("https://one", vec![changed_manifest])], &[])
        .unwrap_err()
        .contains("stale")
    );
  }

  #[test]
  fn catalog_preserves_build_versions_as_distinct_releases() {
    let json = r#"{"schema_version":1,"plugins":[{"id":"sample","binary":"plugin.dll","abi_major":1,"version":"1.0.0+a","download_url":"https://one/a.zip","sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"},{"id":"sample","binary":"plugin.dll","abi_major":1,"version":"1.0.0+b","download_url":"https://one/b.zip","sha256":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"}]}"#;
    assert_eq!(
      super::super::catalog::parse_repository("https://one", json.as_bytes())
        .unwrap()
        .releases
        .len(),
      2
    );
  }
}
