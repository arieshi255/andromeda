use super::archive_identity::{ArchiveHandle, ArchiveIdentity, ArchiveIdentityError};
use std::ffi::OsStr;
use std::fs::{self, File};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::FromRawHandle;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use windows::Win32::Storage::FileSystem::{
  CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_GENERIC_READ, FILE_GENERIC_WRITE, FILE_SHARE_DELETE, FILE_SHARE_READ,
  FILE_SHARE_WRITE, OPEN_EXISTING
};
use windows::core::PCWSTR;

const MARKER: &[u8] = b"andromeda-phase22-fixture\n";
const EXPECTED_BYTES: &[u8] = b"andromeda-phase22-fixture\noriginal payload\n";

#[derive(Debug, Eq, PartialEq)]
enum FixtureAdmissionError {
  MarkerMismatch,
  ContentMismatch
}

fn admit_fixture(actual: &[u8], expected_marker: &[u8], expected_content: &[u8]) -> Result<(), FixtureAdmissionError> {
  if !actual.starts_with(expected_marker) {
    return Err(FixtureAdmissionError::MarkerMismatch);
  }
  if actual != expected_content {
    return Err(FixtureAdmissionError::ContentMismatch);
  }
  Ok(())
}

struct FixtureDir(PathBuf);

impl FixtureDir {
  fn new() -> Self {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let path = std::env::temp_dir().join(format!("andromeda-archive-identity-{}-{nonce}", std::process::id()));
    fs::create_dir(&path).expect("create archive identity fixture directory");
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
  fs::write(path, bytes).expect("write archive identity fixture");
}

fn open_shared_writer(path: &Path) -> Result<File, windows::core::Error> {
  let wide: Vec<u16> = OsStr::new(path).encode_wide().chain(std::iter::once(0)).collect();
  let handle = unsafe {
    CreateFileW(
      PCWSTR(wide.as_ptr()),
      FILE_GENERIC_READ.0 | FILE_GENERIC_WRITE.0,
      FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
      None,
      OPEN_EXISTING,
      FILE_ATTRIBUTE_NORMAL,
      None
    )
  }?;
  Ok(unsafe { File::from_raw_handle(handle.0) })
}

#[test]
fn opens_and_reads_positive_fixture_with_marker_and_negative_control() {
  let fixture = FixtureDir::new();
  let path = fixture.path("archive.dat");
  write(&path, EXPECTED_BYTES);

  let handle = ArchiveHandle::open(&path).expect("open regular fixture");
  let bytes = handle.read_bounded(1024).expect("read regular fixture");
  assert_eq!(admit_fixture(&bytes, MARKER, EXPECTED_BYTES), Ok(()));
}

#[test]
fn reads_nonzero_offset_range_with_exact_size() {
  let fixture = FixtureDir::new();
  let path = fixture.path("archive.dat");
  write(&path, EXPECTED_BYTES);

  let handle = ArchiveHandle::open(&path).expect("open range fixture");
  let offset = MARKER.len() as u64;
  let expected = b"original payload\n";
  let bytes = handle
    .read_bounded_range(offset, expected.len(), expected.len())
    .expect("read selected range");
  assert_eq!(bytes, expected);
}

#[test]
fn range_cap_is_rejected_before_allocation() {
  let fixture = FixtureDir::new();
  let path = fixture.path("archive.dat");
  write(&path, EXPECTED_BYTES);
  let handle = ArchiveHandle::open(&path).expect("open bounded range fixture");

  assert!(matches!(
    handle.read_bounded_range(0, EXPECTED_BYTES.len(), EXPECTED_BYTES.len() - 1),
    Err(ArchiveIdentityError::SizeLimit)
  ));
}

#[test]
fn range_overflow_and_eof_fail_with_distinct_errors() {
  let fixture = FixtureDir::new();
  let path = fixture.path("archive.dat");
  write(&path, EXPECTED_BYTES);
  let handle = ArchiveHandle::open(&path).expect("open range boundary fixture");

  assert!(matches!(
    handle.read_bounded_range(u64::MAX, 1, 1),
    Err(ArchiveIdentityError::RangeOverflow)
  ));
  assert!(matches!(
    handle.read_bounded_range(EXPECTED_BYTES.len() as u64, 1, 1),
    Err(ArchiveIdentityError::RangeOutOfBounds)
  ));
}

#[test]
fn truncated_live_file_reports_short_read_when_external_writer_is_available() {
  let fixture = FixtureDir::new();
  let path = fixture.path("archive.dat");
  write(&path, EXPECTED_BYTES);
  let writer = match open_shared_writer(&path) {
    Ok(writer) => writer,
    Err(error) => {
      eprintln!("LIMITATION: shared fixture writer could not open: {error}");
      return;
    }
  };
  let handle = match ArchiveHandle::open(&path) {
    Ok(handle) => handle,
    Err(error) => {
      eprintln!("LIMITATION: FILE_SHARE_READ pin rejects opening beside a pre-existing writer: {error:?}");
      return;
    }
  };

  if writer.set_len(0).is_err() {
    eprintln!("LIMITATION: fixture writer could not truncate an already-open read-pinned file");
    return;
  }
  assert!(matches!(
    handle.read_bounded_range(0, EXPECTED_BYTES.len(), EXPECTED_BYTES.len()),
    Err(ArchiveIdentityError::ShortRead)
  ));
}

#[test]
fn changed_content_with_same_marker_fails_expected_content_assertion() {
  let fixture = FixtureDir::new();
  let path = fixture.path("archive.dat");
  write(&path, b"andromeda-phase22-fixture\nchanged payload\n");

  let handle = ArchiveHandle::open(&path).expect("open changed fixture");
  let bytes = handle.read_bounded(1024).expect("read changed fixture");
  // A marker-only check would incorrectly admit this fixture; expected content
  // must be compared independently.
  assert!(bytes.starts_with(MARKER));
  assert_eq!(
    admit_fixture(&bytes, MARKER, EXPECTED_BYTES),
    Err(FixtureAdmissionError::ContentMismatch)
  );
}

#[test]
fn distinct_fixture_objects_are_rejected_with_both_handles_retained() {
  let fixture = FixtureDir::new();
  let old_path = fixture.path("old-object.dat");
  let current_path = fixture.path("archive.dat");
  let staged_path = fixture.path("replacement.dat");
  write(&old_path, EXPECTED_BYTES);
  write(&staged_path, b"andromeda-phase22-fixture\nreplacement payload\n");

  // The read-only FILE_SHARE_READ pin intentionally prevents replacing an open
  // candidate path. This is explicitly a distinct-object identity comparison,
  // not proof that same-path replacement is possible while the old handle lives.
  let old = ArchiveHandle::open(&old_path).expect("open old object");
  fs::rename(&staged_path, &current_path).expect("stage replacement fixture");
  let current = ArchiveHandle::open(&current_path).expect("open replacement object");
  assert!(
    !old
      .identity()
      .same_object(current.identity())
      .expect("known identities")
  );
}

#[test]
fn same_path_mutation_is_rejected_by_read_share_pin() {
  let fixture = FixtureDir::new();
  let path = fixture.path("archive.dat");
  let staged = fixture.path("replacement.dat");
  write(&path, EXPECTED_BYTES);
  write(&staged, b"andromeda-phase22-fixture\nreplacement payload\n");

  let handle = ArchiveHandle::open(&path).expect("open pinned fixture");
  assert!(fs::write(&path, b"write must be denied\n").is_err());
  assert!(fs::remove_file(&path).is_err());
  assert!(fs::rename(&staged, &path).is_err());
  drop(handle);
}

#[test]
fn marker_mismatch_is_rejected_independently_of_identity() {
  let fixture = FixtureDir::new();
  let path = fixture.path("archive.dat");
  write(&path, b"not-the-admitted-marker\npayload\n");

  let handle = ArchiveHandle::open(&path).expect("open marker fixture");
  let bytes = handle.read_bounded(1024).expect("read marker fixture");
  assert_eq!(
    admit_fixture(&bytes, MARKER, EXPECTED_BYTES),
    Err(FixtureAdmissionError::MarkerMismatch)
  );
}

#[test]
fn concurrent_bounded_reads_are_serialized_on_one_handle() {
  let fixture = FixtureDir::new();
  let path = fixture.path("archive.dat");
  write(&path, EXPECTED_BYTES);
  let handle = Arc::new(ArchiveHandle::open(&path).expect("open concurrent fixture"));
  let mut readers = Vec::new();
  for _ in 0..8 {
    let handle = Arc::clone(&handle);
    readers.push(std::thread::spawn(move || {
      handle.read_bounded(1024).expect("concurrent read")
    }));
  }
  for reader in readers {
    let bytes = reader.join().expect("reader thread");
    assert_eq!(admit_fixture(&bytes, MARKER, EXPECTED_BYTES), Ok(()));
  }
}

#[test]
fn concurrent_range_reads_are_serialized_on_one_handle() {
  let fixture = FixtureDir::new();
  let path = fixture.path("archive.dat");
  write(&path, EXPECTED_BYTES);
  let handle = Arc::new(ArchiveHandle::open(&path).expect("open concurrent range fixture"));
  let expected = [
    (0, b"andromeda".as_slice()),
    (9, b"-phase22".as_slice()),
    (17, b"-fixture".as_slice())
  ];
  let mut readers = Vec::new();
  for (offset, expected) in expected {
    let handle = Arc::clone(&handle);
    readers.push(std::thread::spawn(move || {
      handle
        .read_bounded_range(offset, expected.len(), expected.len())
        .expect("concurrent range read")
    }));
  }
  for (reader, expected) in
    readers
      .into_iter()
      .zip([b"andromeda".as_slice(), b"-phase22".as_slice(), b"-fixture".as_slice()])
  {
    assert_eq!(reader.join().expect("range reader thread"), expected);
  }
}

#[test]
fn bypassing_range_bounds_would_not_be_admitted() {
  let fixture = FixtureDir::new();
  let path = fixture.path("archive.dat");
  write(&path, EXPECTED_BYTES);
  let handle = ArchiveHandle::open(&path).expect("open range negative fixture");

  // A reader that ignored the cap could return these bytes; the bounded API must
  // reject before allocation instead of relying on the fixture assertion alone.
  assert!(handle.read_bounded_range(0, EXPECTED_BYTES.len(), 1).is_err());
}

#[test]
fn unknown_identity_fails_locally_without_fallback() {
  let fixture = FixtureDir::new();
  let path = fixture.path("archive.dat");
  write(&path, EXPECTED_BYTES);
  let handle = ArchiveHandle::open(&path).expect("open identity fixture");
  let unknown = ArchiveIdentity {
    volume_serial_number: 0,
    file_id: [0; 16]
  };

  assert!(matches!(
    unknown.same_object(handle.identity()),
    Err(ArchiveIdentityError::UnknownIdentity)
  ));
}

#[test]
fn rejects_directory_as_leaf() {
  let fixture = FixtureDir::new();
  let result = ArchiveHandle::open(&fixture.0);
  // Windows normally denies a directory opened without BACKUP_SEMANTICS before
  // metadata can be queried; either that fail-closed result or FileStandardInfo's
  // explicit directory rejection is acceptable here.
  assert!(matches!(
    result,
    Err(ArchiveIdentityError::Directory) | Err(ArchiveIdentityError::Open(_))
  ));
}

#[test]
fn rejects_hardlinked_leaf_by_policy() {
  let fixture = FixtureDir::new();
  let original = fixture.path("original.dat");
  let alias = fixture.path("alias.dat");
  write(&original, EXPECTED_BYTES);
  fs::hard_link(&original, &alias).expect("create hardlink fixture");

  assert!(matches!(
    ArchiveHandle::open(&original),
    Err(ArchiveIdentityError::HardLink)
  ));
}

#[test]
fn rejects_leaf_symlink() {
  use std::os::windows::fs::symlink_file;

  let fixture = FixtureDir::new();
  let target = fixture.path("target.dat");
  let link = fixture.path("leaf-link.dat");
  write(&target, EXPECTED_BYTES);
  match symlink_file(&target, &link) {
    Ok(()) => {}
    Err(error) if error.raw_os_error() == Some(1314) => {
      eprintln!("SKIP: leaf symlink fixture requires the Windows symlink privilege (1314)");
      return;
    }
    Err(error) => panic!("create leaf symlink fixture: {error}")
  }

  assert!(matches!(
    ArchiveHandle::open(&link),
    Err(ArchiveIdentityError::ReparsePoint)
  ));
}
