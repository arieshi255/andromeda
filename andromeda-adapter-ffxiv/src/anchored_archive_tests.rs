use super::anchored_archive::{AnchoredArchive, AnchoredArchiveError};
use super::archive_identity::{ArchiveHandle, ArchiveIdentity, ArchiveIdentityError};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

const ORIGINAL: &[u8] = b"gate2-anchored-original-object\n";
const REPLACEMENT: &[u8] = b"gate2-anchored-substituted-path\n";

struct FixtureDir(PathBuf);

impl FixtureDir {
  fn new() -> Self {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let path = std::env::temp_dir().join(format!("andromeda-anchored-archive-{}-{nonce}", std::process::id()));
    fs::create_dir(&path).expect("create anchored archive fixture directory");
    Self(path)
  }

  fn path(&self, name: &str) -> PathBuf {
    self.0.join(name)
  }
}

impl Drop for FixtureDir {
  fn drop(&mut self) {
    let _ = fs::remove_dir_all(&self.0);
  }
}

fn write(path: &Path, bytes: &[u8]) {
  if let Some(parent) = path.parent() {
    fs::create_dir_all(parent).expect("create anchored fixture parent");
  }
  fs::write(path, bytes).expect("write anchored fixture");
}

fn tree(fixture: &FixtureDir, name: &str, bytes: &[u8]) -> PathBuf {
  let root = fixture.path(name);
  write(&root.join("selected/payload.bin"), bytes);
  root
}

fn symlink_dir_or_skip(target: &Path, link: &Path) -> bool {
  match std::os::windows::fs::symlink_dir(target, link) {
    Ok(()) => true,
    Err(error) if error.raw_os_error() == Some(1314) => {
      eprintln!("SKIP: anchored symlink fixture requires the Windows symlink privilege (1314)");
      false
    }
    Err(error) => panic!("create anchored symlink fixture: {error}")
  }
}

#[test]
fn retained_root_reads_original_after_parent_path_swap() {
  let fixture = FixtureDir::new();
  let root_path = tree(&fixture, "root", ORIGINAL);
  let replacement_path = tree(&fixture, "replacement", REPLACEMENT);
  let old_path = fixture.path("old-root");
  let anchored = AnchoredArchive::open_root_for_fixture_swap(&root_path).expect("open retained fixture root");
  let original_identity = anchored.identity();

  fs::rename(&root_path, &old_path).expect("move original root path");
  fs::rename(&replacement_path, &root_path).expect("install replacement root path");
  let substituted = AnchoredArchive::open_root_for_fixture_swap(&root_path).expect("open substituted root");
  assert!(
    !original_identity
      .same_object(substituted.identity())
      .expect("known root identities")
  );

  let selected = anchored
    .open_directory("selected")
    .expect("open retained child directory");
  let leaf = selected.open_leaf("payload.bin").expect("open retained leaf");
  let original_leaf =
    ArchiveHandle::open(&old_path.join("selected/payload.bin")).expect("open original identity control");
  assert!(
    leaf
      .identity()
      .same_object(original_leaf.identity())
      .expect("known leaf identities")
  );
  assert_eq!(
    leaf
      .read_bounded_range(0, ORIGINAL.len(), ORIGINAL.len())
      .expect("read retained range"),
    ORIGINAL
  );
  assert!(matches!(
    leaf.read_bounded_range(0, ORIGINAL.len(), ORIGINAL.len() - 1),
    Err(ArchiveIdentityError::SizeLimit)
  ));

  // Deliberately bypassing RootDirectory follows the substituted path and is the
  // negative control; the anchored handle must not return these bytes.
  let bypass = ArchiveHandle::open(&root_path.join("selected/payload.bin")).expect("open bypass control");
  assert_eq!(bypass.read_bounded(1024).expect("read bypass control"), REPLACEMENT);
}

#[test]
fn anchored_leaf_range_reads_are_concurrent_and_same_handle_bounded() {
  let fixture = FixtureDir::new();
  let root_path = tree(&fixture, "root", ORIGINAL);
  let anchored = AnchoredArchive::open_root(&root_path).expect("open anchored root");
  let selected = anchored.open_directory("selected").expect("open selected directory");
  let leaf = Arc::new(selected.open_leaf("payload.bin").expect("open anchored leaf"));
  let mut readers = Vec::new();
  for (offset, length) in [(0u64, 5usize), (5, 7), (12, ORIGINAL.len() - 12)] {
    let leaf = Arc::clone(&leaf);
    readers.push(std::thread::spawn(move || {
      leaf.read_bounded_range(offset, length, length)
    }));
  }
  let expected = [&ORIGINAL[0..5], &ORIGINAL[5..12], &ORIGINAL[12..]];
  for (reader, expected) in readers.into_iter().zip(expected) {
    assert_eq!(
      reader.join().expect("anchored reader thread").expect("anchored range"),
      expected
    );
  }
}

#[test]
fn root_alias_is_followed_once_and_missing_alias_fails_closed() {
  let fixture = FixtureDir::new();
  let real = tree(&fixture, "real-root", ORIGINAL);
  let alias = fixture.path("root-alias");
  if !symlink_dir_or_skip(Path::new("real-root"), &alias) {
    return;
  }
  let aliased = AnchoredArchive::open_root(&alias).expect("follow root alias once");
  let direct = AnchoredArchive::open_root(&real).expect("open root target");
  assert!(
    aliased
      .identity()
      .same_object(direct.identity())
      .expect("known alias identities")
  );

  let missing_alias = fixture.path("missing-alias");
  if !symlink_dir_or_skip(Path::new("missing-root"), &missing_alias) {
    return;
  }
  assert!(matches!(
    AnchoredArchive::open_root(&missing_alias),
    Err(AnchoredArchiveError::RootOpen(_))
  ));
}

#[test]
fn child_reparse_is_rejected_without_path_fallback() {
  let fixture = FixtureDir::new();
  let root_path = tree(&fixture, "root", ORIGINAL);
  let target = root_path.join("selected");
  let link = root_path.join("linkdir");
  if !symlink_dir_or_skip(Path::new("selected"), &link) {
    return;
  }
  let anchored = AnchoredArchive::open_root(&root_path).expect("open child reparse root");
  assert!(matches!(
    anchored.open_directory("linkdir"),
    Err(AnchoredArchiveError::ReparsePoint) | Err(AnchoredArchiveError::NtOpen(_))
  ));
  let followed = ArchiveHandle::open(&link.join("payload.bin")).expect("path fallback control");
  assert_eq!(
    followed.read_bounded(1024).expect("read path fallback control"),
    ORIGINAL
  );
  assert!(target.exists());
}

#[test]
fn invalid_components_and_overlong_names_fail_before_nt_open() {
  let fixture = FixtureDir::new();
  let root_path = tree(&fixture, "root", ORIGINAL);
  let anchored = AnchoredArchive::open_root(&root_path).expect("open component fixture root");
  for component in ["", ".", "..", "a/b", "a\\b", "a\0b"] {
    assert!(matches!(
      anchored.open_directory(component),
      Err(AnchoredArchiveError::InvalidComponent)
    ));
  }
  let overlong = "x".repeat(256);
  assert!(matches!(
    anchored.open_directory(&overlong),
    Err(AnchoredArchiveError::ComponentTooLong)
  ));
}

#[test]
fn wrong_and_unknown_root_identity_fail_locally() {
  let fixture = FixtureDir::new();
  let first = tree(&fixture, "first", ORIGINAL);
  let second = tree(&fixture, "second", REPLACEMENT);
  let first_root = AnchoredArchive::open_root(&first).expect("open first identity root");
  let second_root = AnchoredArchive::open_root(&second).expect("open second identity root");
  assert!(
    !first_root
      .identity()
      .same_object(second_root.identity())
      .expect("known root identities")
  );
  let unknown = ArchiveIdentity {
    volume_serial_number: 0,
    file_id: [0; 16]
  };
  assert!(matches!(
    unknown.same_object(first_root.identity()),
    Err(ArchiveIdentityError::UnknownIdentity)
  ));
}
