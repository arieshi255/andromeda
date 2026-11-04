use super::anchored_archive::AnchoredArchiveError;
use super::archive_identity::ArchiveIdentityError;
use super::world_admission::{SELECTED_INDEX, SELECTED_RANGES};
use super::world_resource_capture::{
  CaptureManifest, CaptureRangeExpectation, WorldResourceCaptureError, capture_selected_world,
  capture_selected_world_for_wine_fixture, capture_selected_world_with_manifest
};
use super::world_resource_preflight::{
  StandardPreflightLimits, WorldResourcePreflightError, preflight_selected_index, preflight_standard_entry,
  preflight_standard_ranges
};
use andromeda_common::services::sha256_bounded_bytes;
use std::fs::{self, File, OpenOptions};
use std::io::{Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{
  Arc,
  atomic::{AtomicUsize, Ordering}
};
use std::time::{SystemTime, UNIX_EPOCH};

const INDEX_SIZE: u64 = 647_152;
const DATA_SIZE: u64 = 338_435_200;
const RANGE_OFFSETS: [u64; 3] = [172_429_440, 16_811_776, 214_575_744];
const RANGE_SIZES: [usize; 3] = [49_932, 195, 11_172];
const SELECTED_HASHES: [u64; 3] = [0x1111, 0x2222, 0x3333];
const FIXTURE_MARKER: &str = "gate2-capture-fixture-v1";

struct Fixture(PathBuf);

impl Fixture {
  fn new() -> Self {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let root = std::env::temp_dir().join(format!("andromeda-world-capture-{}-{nonce}", std::process::id()));
    fs::create_dir_all(root.join("sqpack/ffxiv")).expect("create capture fixture");
    Self(root)
  }

  fn path(&self, name: &str) -> PathBuf {
    self.0.join(name)
  }
}

impl Drop for Fixture {
  fn drop(&mut self) {
    let _ = fs::remove_dir_all(&self.0);
  }
}

fn put_u32(bytes: &mut [u8], offset: usize, value: u32) {
  bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

fn selected_index(mutate: bool) -> Vec<u8> {
  let table_offset = 16 + 1024;
  let mut bytes = vec![0u8; INDEX_SIZE as usize];
  bytes[..8].copy_from_slice(b"SqPack\0\0");
  put_u32(&mut bytes, 8, 16);
  put_u32(&mut bytes, 16 + 8, table_offset as u32);
  put_u32(&mut bytes, 16 + 12, 3 * 16);
  for (number, hash) in SELECTED_HASHES.iter().enumerate() {
    let offset = table_offset + number * 16;
    bytes[offset..offset + 8].copy_from_slice(&hash.to_le_bytes());
    put_u32(&mut bytes, offset + 12, (RANGE_OFFSETS[number] / 8) as u32);
  }
  if mutate {
    bytes[table_offset + 2] ^= 1;
  }
  bytes
}

fn compressed_range(size: usize, payload: u8) -> Vec<u8> {
  let mut bytes = vec![0u8; size];
  // Independent compressed fixture layout: H=64, table [24, 32), offset8,
  // block header at72, and payload at88.  The table compressed-size field is
  // intentionally different because ironworks ignores it.
  put_u32(&mut bytes, 0, 64);
  put_u32(&mut bytes, 4, 2);
  put_u32(&mut bytes, 8, 1);
  put_u32(&mut bytes, 20, 1);
  put_u32(&mut bytes, 24, 8);
  bytes[28..30].copy_from_slice(&7u16.to_le_bytes());
  bytes[30..32].copy_from_slice(&1u16.to_le_bytes());
  put_u32(&mut bytes, 72 + 8, 1);
  put_u32(&mut bytes, 72 + 12, 1);
  bytes[88] = payload;
  bytes
}

fn write_fixture(fixture: &Fixture, mutate_index: bool, mutate_range: bool) -> (Vec<u8>, [Vec<u8>; 3]) {
  let index = selected_index(mutate_index);
  fs::write(fixture.path("sqpack/ffxiv/0a0000.win32.index"), &index).expect("write fixture index");
  let ranges = std::array::from_fn(|number| {
    let mut range = compressed_range(RANGE_SIZES[number], number as u8 + 1);
    if mutate_range && number == 1 {
      range[88] ^= 1;
    }
    range
  });
  let data_path = fixture.path("sqpack/ffxiv/0a0000.win32.dat0");
  let data = File::create(&data_path).expect("create sparse fixture data");
  data.set_len(DATA_SIZE).expect("set sparse fixture length");
  drop(data);
  let mut data = OpenOptions::new()
    .write(true)
    .open(data_path)
    .expect("open sparse fixture data");
  for (offset, range) in RANGE_OFFSETS.into_iter().zip(&ranges) {
    data.seek(SeekFrom::Start(offset)).expect("seek selected range");
    data.write_all(range).expect("write selected range");
  }
  (index, ranges)
}

fn fixture_manifest(index: &[u8], ranges: &[Vec<u8>; 3]) -> CaptureManifest {
  CaptureManifest {
    index_name: "0a0000.win32.index",
    data_name: "0a0000.win32.dat0",
    index_size: INDEX_SIZE,
    index_sha256: sha256_bounded_bytes(index).expect("fixture index hash"),
    data_length: DATA_SIZE,
    ranges: std::array::from_fn(|number| CaptureRangeExpectation {
      offset: RANGE_OFFSETS[number],
      size: RANGE_SIZES[number],
      sha256: sha256_bounded_bytes(&ranges[number]).expect("fixture range hash")
    })
  }
}

#[test]
fn same_handle_capture_keeps_selected_buffers_and_rejects_compressed_decode() {
  assert_eq!(
    sha256_bounded_bytes(b"abc").unwrap(),
    [
      0xba, 0x78, 0x16, 0xbf, 0x8f, 0x01, 0xcf, 0xea, 0x41, 0x41, 0x40, 0xde, 0x5d, 0xae, 0x22, 0x23, 0xb0, 0x03, 0x61,
      0xa3, 0x96, 0x17, 0x7a, 0x9c, 0xb4, 0x10, 0xff, 0x61, 0xf2, 0x00, 0x15, 0xad
    ]
  );
  let fixture = Fixture::new();
  let (index, ranges) = write_fixture(&fixture, false, false);
  let manifest = fixture_manifest(&index, &ranges);
  let calls = Arc::new(AtomicUsize::new(0));
  let observed_calls = Arc::clone(&calls);
  let mut preflight = move |index: &[u8], ranges: [&[u8]; 3]| {
    observed_calls.fetch_add(1, Ordering::SeqCst);
    let entries = preflight_selected_index(index, SELECTED_HASHES, index.len()).expect("fixture selected index");
    assert_eq!(entries[0].offset, RANGE_OFFSETS[0]);
    assert_eq!(
      preflight_standard_ranges(ranges, StandardPreflightLimits::FIXTURE),
      Err(WorldResourcePreflightError::CompressedOutputRejected)
    );
    Ok(())
  };
  let capture = capture_selected_world_with_manifest(&fixture.0, manifest, Some(&mut preflight))
    .expect("same-handle fixture capture");
  assert_eq!(calls.load(Ordering::SeqCst), 1);
  assert_eq!(capture.index_bytes().len(), INDEX_SIZE as usize);
  assert_eq!(capture.index_sha256(), manifest.index_sha256);
  assert_eq!(capture.data_length(), DATA_SIZE);
  for number in 0..3 {
    assert_eq!(capture.range_bytes(number).unwrap().len(), RANGE_SIZES[number]);
    assert_eq!(capture.range_sha256(number).unwrap(), manifest.ranges[number].sha256);
  }
}

#[test]
fn byte_mutation_with_unchanged_marker_rejects_before_preflight() {
  assert_eq!(FIXTURE_MARKER, "gate2-capture-fixture-v1");
  let fixture = Fixture::new();
  let (index, _) = write_fixture(&fixture, false, true);
  let expected_ranges = std::array::from_fn(|number| compressed_range(RANGE_SIZES[number], number as u8 + 1));
  let manifest = fixture_manifest(&index, &expected_ranges);
  let calls = Arc::new(AtomicUsize::new(0));
  let observed_calls = Arc::clone(&calls);
  let mut preflight = move |_: &[u8], _: [&[u8]; 3]| {
    observed_calls.fetch_add(1, Ordering::SeqCst);
    Ok(())
  };
  let result = capture_selected_world_with_manifest(&fixture.0, manifest, Some(&mut preflight));
  assert!(matches!(
    result,
    Err(WorldResourceCaptureError::RangeDigestMismatch { number: 1 })
  ));
  assert_eq!(calls.load(Ordering::SeqCst), 0);
}

#[test]
fn index_mutation_with_unchanged_marker_and_size_rejects_before_preflight() {
  assert_eq!(FIXTURE_MARKER, "gate2-capture-fixture-v1");
  let fixture = Fixture::new();
  let (mutated_index, ranges) = write_fixture(&fixture, true, false);
  let expected_index = selected_index(false);
  let manifest = fixture_manifest(&expected_index, &ranges);
  let calls = Arc::new(AtomicUsize::new(0));
  let observed_calls = Arc::clone(&calls);
  let mut preflight = move |_: &[u8], _: [&[u8]; 3]| {
    observed_calls.fetch_add(1, Ordering::SeqCst);
    Ok(())
  };
  assert_eq!(mutated_index.len(), INDEX_SIZE as usize);
  let result = capture_selected_world_with_manifest(&fixture.0, manifest, Some(&mut preflight));
  assert!(matches!(result, Err(WorldResourceCaptureError::IndexDigestMismatch)));
  assert_eq!(calls.load(Ordering::SeqCst), 0);
}

#[test]
fn name_and_size_manifest_mutations_reject_before_open_or_preflight() {
  let fixture = Fixture::new();
  let (index, ranges) = write_fixture(&fixture, false, false);
  let manifest = fixture_manifest(&index, &ranges);
  let calls = Arc::new(AtomicUsize::new(0));
  let observed_calls = Arc::clone(&calls);
  let mut wrong_name = manifest;
  wrong_name.index_name = "not-the-selected-index";
  assert!(matches!(
    capture_selected_world_with_manifest(
      &fixture.0,
      wrong_name,
      Some(&mut move |_: &[u8], _: [&[u8]; 3]| {
        observed_calls.fetch_add(1, Ordering::SeqCst);
        Ok(())
      })
    ),
    Err(WorldResourceCaptureError::InvalidManifest)
  ));
  assert_eq!(calls.load(Ordering::SeqCst), 0);

  let mut wrong_size = manifest;
  wrong_size.data_length -= 1;
  assert!(matches!(
    capture_selected_world_with_manifest(&fixture.0, wrong_size, None),
    Err(WorldResourceCaptureError::InvalidManifest)
  ));
}

#[test]
fn installed_selected_capture_is_opt_in_and_never_pretends_a_skip_is_positive() {
  let root = match std::env::var("ANDROMEDA_WORLD_CAPTURE_ROOT") {
    Ok(root) if !root.is_empty() => root,
    _ => {
      println!("WORLD_CAPTURE_INSTALLED_SKIPPED env=ANDROMEDA_WORLD_CAPTURE_ROOT");
      return;
    }
  };
  let root = Path::new(&root);
  assert!(matches!(
    capture_selected_world(root),
    Err(WorldResourceCaptureError::Anchor(AnchoredArchiveError::Metadata(
      ArchiveIdentityError::UnknownIdentity
    )))
  ));

  let capture = capture_selected_world_for_wine_fixture(root).unwrap_or_else(|error| {
    panic!("installed Wine fixture capture blocked error={error:?}");
  });
  for identity in [
    capture.root_identity(),
    capture.index_identity(),
    capture.data_identity()
  ] {
    assert_eq!(identity.volume_serial_number, 0);
    assert_ne!(identity.file_id, [0; 16]);
  }
  assert!(SELECTED_INDEX.size <= 1024 * 1024);
  assert_eq!(capture.index_bytes().len(), SELECTED_INDEX.size as usize);
  assert_eq!(
    sha256_bounded_bytes(capture.index_bytes()).unwrap(),
    SELECTED_INDEX.sha256
  );
  assert_eq!(capture.index_sha256(), SELECTED_INDEX.sha256);
  assert_eq!(capture.data_length(), DATA_SIZE);
  let limits = [
    StandardPreflightLimits::SELECTED_ROOT_EXL,
    StandardPreflightLimits::SELECTED_WORLD_EXH,
    StandardPreflightLimits::SELECTED_WORLD_EXD
  ];
  for number in 0..3 {
    let bytes = capture.range_bytes(number).expect("selected range buffer");
    assert_eq!(bytes.len(), SELECTED_RANGES[number].size as usize);
    assert_eq!(sha256_bounded_bytes(bytes).unwrap(), SELECTED_RANGES[number].sha256);
    assert_eq!(capture.range_sha256(number), Some(SELECTED_RANGES[number].sha256));
    assert_eq!(
      preflight_standard_entry(bytes, limits[number]),
      Err(WorldResourcePreflightError::CompressedOutputRejected)
    );
  }
  println!("WORLD_CAPTURE_INSTALLED_POSITIVE selected_index=true selected_ranges=3 compressed_rejected=true");
}
