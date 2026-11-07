use crate::registry::{
  FFXIV_EXE, FfxivGamePaths, GamePathError, GameRegistry, MemoryReader, ObservedIdentity, derive_game_paths
};
use andromeda_abi::{AN_STATUS_FAULT, AnHeader, AnMemoryRegionV1, AnModuleV1, AnStatus};
use std::path::{Path, PathBuf};
use std::sync::Arc;

const AMD64_MACHINE: u32 = 0x8664;
const IMAGE_SIZE: usize = 0x4000;

struct ConstructorFixture {
  bytes: Arc<Vec<u8>>,
  path: Option<PathBuf>,
  panic_on_missing_path: bool
}

impl MemoryReader for ConstructorFixture {
  fn read_exact(&self, address: u64, output: &mut [u8]) -> Result<(), AnStatus> {
    let start = usize::try_from(address - 0x1000_000).map_err(|_| AN_STATUS_FAULT)?;
    let end = start.checked_add(output.len()).ok_or(AN_STATUS_FAULT)?;
    output.copy_from_slice(self.bytes.get(start..end).ok_or(AN_STATUS_FAULT)?);
    Ok(())
  }

  fn query(&self, _: u64) -> Result<AnMemoryRegionV1, AnStatus> {
    Ok(AnMemoryRegionV1 {
      header: AnHeader::default(),
      base: 0x1000_000 + 0x1000,
      size: 0x1000,
      state: 0x1000,
      protection: 0x20,
      kind: 0,
      reserved: 0
    })
  }

  fn scan_exact(&self, _: u64, _: u64, _: &[u8], _: &[u8], _: u32) -> Result<u64, AnStatus> {
    Err(AN_STATUS_FAULT)
  }

  fn retained_module_path(&self) -> Option<PathBuf> {
    match &self.path {
      Some(path) => Some(path.clone()),
      None if self.panic_on_missing_path => panic!("path derivation must be skipped"),
      None => None
    }
  }
}

fn constructor_module_with_digest(digest: [u8; 32]) -> AnModuleV1 {
  AnModuleV1 {
    header: AnHeader::default(),
    handle: 0x1000_000,
    generation: 1,
    base: 0x1000_000,
    size: IMAGE_SIZE as u64,
    timestamp: 0,
    machine: AMD64_MACHINE,
    sha256: digest
  }
}

fn constructor_pe() -> Arc<Vec<u8>> {
  let mut bytes = vec![0u8; IMAGE_SIZE];
  bytes[0..2].copy_from_slice(b"MZ");
  bytes[0x3c..0x40].copy_from_slice(&0x80i32.to_le_bytes());
  let pe = 0x80;
  bytes[pe..pe + 4].copy_from_slice(&0x0000_4550u32.to_le_bytes());
  bytes[pe + 4..pe + 6].copy_from_slice(&(AMD64_MACHINE as u16).to_le_bytes());
  bytes[pe + 6..pe + 8].copy_from_slice(&1u16.to_le_bytes());
  bytes[pe + 20..pe + 22].copy_from_slice(&0xf0u16.to_le_bytes());
  let optional = pe + 24;
  bytes[optional..optional + 2].copy_from_slice(&0x20bu16.to_le_bytes());
  bytes[optional + 56..optional + 60].copy_from_slice(&(IMAGE_SIZE as u32).to_le_bytes());
  let section = optional + 0xf0;
  bytes[section..section + 5].copy_from_slice(b".text");
  bytes[section + 8..section + 12].copy_from_slice(&0x1000u32.to_le_bytes());
  bytes[section + 12..section + 16].copy_from_slice(&0x1000u32.to_le_bytes());
  bytes[section + 36..section + 40].copy_from_slice(&0x6000_0020u32.to_le_bytes());
  Arc::new(bytes)
}

fn constructor_profile() -> &'static crate::profiles::BuildProfile {
  let generic = Box::leak(Box::new(andromeda_native::GenericBuildProfile {
    fingerprint: crate::profiles::ffxiv_identity([7; 32]),
    opaque_version: Some(String::from("fixture")),
    bindings: &andromeda_ffxiv_api::native::bindings::PINNED_BINDING_PROFILE
  }));
  Box::leak(Box::new(crate::profiles::BuildProfile {
    implementation: crate::profiles::NativeImplementation::Pinned,
    generic: Some(generic),
    fingerprint: generic.fingerprint.clone(),
    provenance: crate::profiles::PROVENANCE,
    catalog: crate::profiles::CATALOG,
    projection_contracts: &[],
    artifacts: None,
    execution_bindings: None,
    sheet_schema: None,
    chat: None,
    selectable: true,
    test_only: true
  }))
}

fn constructor_identity(name: &str, digest: [u8; 32]) -> ObservedIdentity {
  ObservedIdentity {
    executable_name: name.to_owned(),
    version: String::from("fixture"),
    machine: AMD64_MACHINE,
    sha256: digest
  }
}

fn constructor_registry(path: Option<PathBuf>, identity: ObservedIdentity) -> Result<GameRegistry, AnStatus> {
  constructor_registry_with_module_digest_and_path_policy(path, identity, [7; 32], false)
}

fn constructor_registry_rejecting_path_request(
  path: Option<PathBuf>,
  identity: ObservedIdentity,
  module_digest: [u8; 32]
) -> Result<GameRegistry, AnStatus> {
  constructor_registry_with_module_digest_and_path_policy(path, identity, module_digest, true)
}

fn constructor_registry_with_module_digest_and_path_policy(
  path: Option<PathBuf>,
  identity: ObservedIdentity,
  module_digest: [u8; 32],
  panic_on_missing_path: bool
) -> Result<GameRegistry, AnStatus> {
  GameRegistry::from_reader_with_path_policy(
    identity,
    constructor_module_with_digest(module_digest),
    ConstructorFixture {
      bytes: constructor_pe(),
      path,
      panic_on_missing_path
    },
    Box::leak(Box::new([constructor_profile().clone()])).as_slice(),
    true
  )
}

fn fixture_executable() -> PathBuf {
  std::env::temp_dir()
    .join("andromeda-ffxiv-discovery-fixture")
    .join("game")
    .join(FFXIV_EXE)
}

#[test]
fn fixture_main_executable_selects_game_root_and_sibling_paths() {
  let executable = fixture_executable();
  let paths = derive_game_paths(&executable).expect("fixture main executable path");
  assert_eq!(
    paths,
    FfxivGamePaths {
      game_root: executable.parent().unwrap().to_owned(),
      sqpack: executable.parent().unwrap().join("sqpack"),
      version_file: executable.parent().unwrap().join("ffxivgame.ver")
    }
  );
  assert_eq!(paths.version_file.parent(), Some(paths.game_root.as_path()));
  assert_eq!(paths.sqpack.parent(), Some(paths.game_root.as_path()));
}

#[test]
fn selected_profile_constructor_retains_fixture_game_paths() {
  let executable = fixture_executable();
  let registry = constructor_registry(Some(executable.clone()), constructor_identity(FFXIV_EXE, [7; 32]))
    .expect("exact profile and fixture PE");
  let paths = registry.game_paths().expect("post-profile game paths");
  assert_eq!(paths.game_root, executable.parent().unwrap());
  assert_eq!(paths.sqpack, executable.parent().unwrap().join("sqpack"));
  assert_eq!(paths.version_file, executable.parent().unwrap().join("ffxivgame.ver"));
  assert_eq!(registry.selected_profile().unwrap().fingerprint.digest, [7; 32]);
}

#[test]
fn mismatched_digest_and_basename_fail_before_fixture_path_derivation() {
  assert_eq!(
    constructor_registry_rejecting_path_request(None, constructor_identity(FFXIV_EXE, [8; 32]), [7; 32]).err(),
    Some(AN_STATUS_FAULT)
  );
  assert_eq!(
    constructor_registry_rejecting_path_request(None, constructor_identity("andromeda-runner.exe", [7; 32]), [7; 32])
      .err(),
    Some(andromeda_abi::AN_STATUS_NOT_READY)
  );
}

#[test]
fn unknown_digest_fails_before_fixture_path_derivation() {
  assert_eq!(
    constructor_registry_rejecting_path_request(None, constructor_identity(FFXIV_EXE, [8; 32]), [8; 32]).err(),
    Some(andromeda_abi::AN_STATUS_NOT_READY)
  );
}

#[test]
fn missing_or_ambiguous_fixture_path_does_not_veto_native_registry() {
  let missing = constructor_registry(None, constructor_identity(FFXIV_EXE, [7; 32]))
    .expect("missing data path must not veto native readiness");
  assert_eq!(missing.availability(), crate::registry::Availability::Ready);
  assert!(missing.game_paths().is_none());

  let path = PathBuf::from(r"C:\fixtures\other\..\game\ffxiv_dx11.exe");
  let ambiguous = constructor_registry(Some(path), constructor_identity(FFXIV_EXE, [7; 32]))
    .expect("ambiguous data path must not veto native readiness");
  assert_eq!(ambiguous.availability(), crate::registry::Availability::Ready);
  assert!(ambiguous.game_paths().is_none());

  let wrong_shape = PathBuf::from(r"C:\fixtures\not-game\ffxiv_dx11.exe");
  let wrong_shape = constructor_registry(Some(wrong_shape), constructor_identity(FFXIV_EXE, [7; 32]))
    .expect("wrong-shaped data path must not veto native readiness");
  assert_eq!(wrong_shape.availability(), crate::registry::Availability::Ready);
  assert!(wrong_shape.game_paths().is_none());
}

#[test]
fn runner_and_wrong_basename_never_become_game_paths() {
  let runner = Path::new(r"C:\fixtures\andromeda-runner.exe");
  let wrong_name = Path::new(r"C:\fixtures\game\ffxiv.exe");
  assert_eq!(derive_game_paths(runner), Err(GamePathError::WrongExecutable));
  assert_eq!(derive_game_paths(wrong_name), Err(GamePathError::WrongExecutable));
}

#[test]
fn relative_parent_and_dot_paths_are_ambiguous() {
  assert_eq!(
    derive_game_paths(Path::new(r"game\ffxiv_dx11.exe")),
    Err(GamePathError::NotAbsolute)
  );
  assert_eq!(
    derive_game_paths(Path::new(r"C:\fixtures\other\..\game\ffxiv_dx11.exe")),
    Err(GamePathError::Ambiguous)
  );
}

#[cfg(windows)]
#[test]
fn symlinked_game_path_is_rejected_without_opening_game_data() {
  use std::{fs, os::windows::fs::symlink_dir};

  let root = std::env::temp_dir().join(format!("andromeda-ffxiv-discovery-symlink-{}", std::process::id()));
  let real_game = root.join("real").join("game");
  let link_game = root.join("link").join("game");
  fs::create_dir_all(&real_game).expect("fixture directories");
  if symlink_dir(&real_game, &link_game).is_err() {
    let _ = fs::remove_dir_all(&root);
    return;
  }
  let executable = link_game.join(FFXIV_EXE);
  assert_eq!(derive_game_paths(&executable), Err(GamePathError::Symlinked));
  let registry = constructor_registry(Some(executable), constructor_identity(FFXIV_EXE, [7; 32]))
    .expect("symlinked data path must not veto native readiness");
  assert_eq!(registry.availability(), crate::registry::Availability::Ready);
  assert!(registry.game_paths().is_none());
  let _ = fs::remove_dir_all(root);
}
