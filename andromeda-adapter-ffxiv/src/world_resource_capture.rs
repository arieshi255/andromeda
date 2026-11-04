//! Fixture-only, same-handle capture of the selected World SqPack bytes.
//!
//! The root is opened once and `sqpack`, `ffxiv`, and both selected leaves are
//! opened relative to retained handles.  This module captures only the
//! approved index and three physical ranges; it does not locate an
//! installation, read a marker, decode a resource, or publish an admission.

use std::path::Path;

use andromeda_common::services::sha256_bounded_bytes;

use crate::anchored_archive::{AnchoredArchive, AnchoredArchiveError, AnchoredDirectory};
use crate::archive_identity::{ArchiveHandle, ArchiveIdentityError};
use crate::world_admission::{SELECTED_DATA_SIZE, SELECTED_INDEX, SELECTED_RANGES};
use crate::world_resource_preflight::{MAX_SELECTED_INDEX_BYTES, WorldResourcePreflightError};

const SQPACK_DIRECTORY: &str = "sqpack";
const FFXIV_DIRECTORY: &str = "ffxiv";
const INDEX_NAME: &str = "0a0000.win32.index";
const DATA_NAME: &str = "0a0000.win32.dat0";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CaptureRangeExpectation {
  pub(crate) offset: u64,
  pub(crate) size: usize,
  pub(crate) sha256: [u8; 32]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CaptureManifest {
  pub(crate) index_name: &'static str,
  pub(crate) data_name: &'static str,
  pub(crate) index_size: u64,
  pub(crate) index_sha256: [u8; 32],
  pub(crate) data_length: u64,
  pub(crate) ranges: [CaptureRangeExpectation; 3]
}

pub(crate) const SELECTED_CAPTURE_MANIFEST: CaptureManifest = CaptureManifest {
  index_name: INDEX_NAME,
  data_name: DATA_NAME,
  index_size: SELECTED_INDEX.size,
  index_sha256: SELECTED_INDEX.sha256,
  data_length: SELECTED_DATA_SIZE,
  ranges: [
    CaptureRangeExpectation {
      offset: SELECTED_RANGES[0].offset,
      size: SELECTED_RANGES[0].size as usize,
      sha256: SELECTED_RANGES[0].sha256
    },
    CaptureRangeExpectation {
      offset: SELECTED_RANGES[1].offset,
      size: SELECTED_RANGES[1].size as usize,
      sha256: SELECTED_RANGES[1].sha256
    },
    CaptureRangeExpectation {
      offset: SELECTED_RANGES[2].offset,
      size: SELECTED_RANGES[2].size as usize,
      sha256: SELECTED_RANGES[2].sha256
    }
  ]
};

#[derive(Debug)]
pub(crate) enum WorldResourceCaptureError {
  InvalidManifest,
  Anchor(AnchoredArchiveError),
  Identity(ArchiveIdentityError),
  Hash(std::io::Error),
  IndexSizeMismatch { expected: u64, observed: u64 },
  DataLengthMismatch { expected: u64, observed: u64 },
  IndexDigestMismatch,
  RangeDigestMismatch { number: usize },
  Preflight(WorldResourcePreflightError)
}

pub(crate) struct WorldResourceCapture {
  root: AnchoredArchive,
  sqpack: AnchoredDirectory,
  ffxiv: AnchoredDirectory,
  index: ArchiveHandle,
  data: ArchiveHandle,
  index_bytes: Box<[u8]>,
  range_bytes: [Box<[u8]>; 3],
  index_sha256: [u8; 32],
  range_sha256: [[u8; 32]; 3]
}

enum CaptureOpenMode {
  Strict,
  #[cfg(test)]
  WineFixture
}

impl WorldResourceCapture {
  pub(crate) fn index_bytes(&self) -> &[u8] {
    &self.index_bytes
  }

  pub(crate) fn range_bytes(&self, number: usize) -> Option<&[u8]> {
    self.range_bytes.get(number).map(Box::as_ref)
  }

  pub(crate) fn index_sha256(&self) -> [u8; 32] {
    self.index_sha256
  }

  pub(crate) fn range_sha256(&self, number: usize) -> Option<[u8; 32]> {
    self.range_sha256.get(number).copied()
  }

  pub(crate) fn data_length(&self) -> u64 {
    self.data.length()
  }

  pub(crate) fn index_identity(&self) -> crate::archive_identity::ArchiveIdentity {
    self.index.identity()
  }

  #[cfg(test)]
  pub(crate) fn root_identity(&self) -> crate::archive_identity::ArchiveIdentity {
    self.root.identity()
  }

  #[cfg(test)]
  pub(crate) fn data_identity(&self) -> crate::archive_identity::ArchiveIdentity {
    self.data.identity()
  }
}

/// Capture the reviewed selected files without invoking a parser or decoder.
pub(crate) fn capture_selected_world(root: &Path) -> Result<WorldResourceCapture, WorldResourceCaptureError> {
  capture_selected_world_impl(root, SELECTED_CAPTURE_MANIFEST, None, CaptureOpenMode::Strict)
}

/// Test/fixture seam for optional scalar preflight.  The callback is reached
/// only after every selected byte buffer has been hashed and matched.  It is
/// intentionally a generic callback rather than an ironworks entry point.
#[cfg(test)]
pub(crate) fn capture_selected_world_with_manifest(
  root: &Path,
  manifest: CaptureManifest,
  preflight: Option<&mut dyn for<'a> FnMut(&'a [u8], [&'a [u8]; 3]) -> Result<(), WorldResourcePreflightError>>
) -> Result<WorldResourceCapture, WorldResourceCaptureError> {
  capture_selected_world_impl(root, manifest, preflight, CaptureOpenMode::Strict)
}

/// Test-only route for the reviewed Wine fixture.  It keeps the production
/// metadata qualification and capture entry points strict while allowing the
/// observed zero volume serial with a nonzero file ID for this one test body.
#[cfg(test)]
pub(crate) fn capture_selected_world_for_wine_fixture(
  root: &Path
) -> Result<WorldResourceCapture, WorldResourceCaptureError> {
  capture_selected_world_impl(root, SELECTED_CAPTURE_MANIFEST, None, CaptureOpenMode::WineFixture)
}

fn capture_selected_world_impl(
  root: &Path,
  manifest: CaptureManifest,
  mut preflight: Option<&mut dyn for<'a> FnMut(&'a [u8], [&'a [u8]; 3]) -> Result<(), WorldResourcePreflightError>>,
  open_mode: CaptureOpenMode
) -> Result<WorldResourceCapture, WorldResourceCaptureError> {
  if manifest.index_name != INDEX_NAME ||
    manifest.data_name != DATA_NAME ||
    manifest.index_size != SELECTED_INDEX.size ||
    manifest.data_length != SELECTED_DATA_SIZE ||
    manifest
      .ranges
      .iter()
      .zip(SELECTED_RANGES)
      .any(|(actual, expected)| actual.offset != expected.offset || actual.size != expected.size as usize)
  {
    return Err(WorldResourceCaptureError::InvalidManifest);
  }

  let (root, sqpack, ffxiv, index, data) = match open_mode {
    CaptureOpenMode::Strict => {
      let root = AnchoredArchive::open_root(root).map_err(WorldResourceCaptureError::Anchor)?;
      let sqpack = root
        .open_directory(SQPACK_DIRECTORY)
        .map_err(WorldResourceCaptureError::Anchor)?;
      let ffxiv = sqpack
        .open_directory(FFXIV_DIRECTORY)
        .map_err(WorldResourceCaptureError::Anchor)?;
      let index = ffxiv.open_leaf(INDEX_NAME).map_err(WorldResourceCaptureError::Anchor)?;
      let data = ffxiv.open_leaf(DATA_NAME).map_err(WorldResourceCaptureError::Anchor)?;
      (root, sqpack, ffxiv, index, data)
    }
    #[cfg(test)]
    CaptureOpenMode::WineFixture => {
      let root = AnchoredArchive::open_root_for_wine_fixture(root).map_err(WorldResourceCaptureError::Anchor)?;
      let sqpack = root
        .open_directory_for_wine_fixture(SQPACK_DIRECTORY)
        .map_err(WorldResourceCaptureError::Anchor)?;
      let ffxiv = sqpack
        .open_directory_for_wine_fixture(FFXIV_DIRECTORY)
        .map_err(WorldResourceCaptureError::Anchor)?;
      let index = ffxiv
        .open_leaf_for_wine_fixture(INDEX_NAME)
        .map_err(WorldResourceCaptureError::Anchor)?;
      let data = ffxiv
        .open_leaf_for_wine_fixture(DATA_NAME)
        .map_err(WorldResourceCaptureError::Anchor)?;
      (root, sqpack, ffxiv, index, data)
    }
  };

  if index.length() != manifest.index_size {
    return Err(WorldResourceCaptureError::IndexSizeMismatch {
      expected: manifest.index_size,
      observed: index.length()
    });
  }
  if data.length() != manifest.data_length {
    return Err(WorldResourceCaptureError::DataLengthMismatch {
      expected: manifest.data_length,
      observed: data.length()
    });
  }

  let index_bytes = index
    .read_bounded(MAX_SELECTED_INDEX_BYTES)
    .map_err(WorldResourceCaptureError::Identity)?
    .into_boxed_slice();
  let index_sha256 = sha256_bounded_bytes(&index_bytes).map_err(WorldResourceCaptureError::Hash)?;
  if index_sha256 != manifest.index_sha256 {
    return Err(WorldResourceCaptureError::IndexDigestMismatch);
  }

  let mut ranges = Vec::with_capacity(3);
  let mut range_sha256 = [[0u8; 32]; 3];
  for (number, expected) in manifest.ranges.iter().enumerate() {
    let bytes = data
      .read_bounded_range(expected.offset, expected.size, expected.size)
      .map_err(WorldResourceCaptureError::Identity)?
      .into_boxed_slice();
    range_sha256[number] = sha256_bounded_bytes(&bytes).map_err(WorldResourceCaptureError::Hash)?;
    if range_sha256[number] != expected.sha256 {
      return Err(WorldResourceCaptureError::RangeDigestMismatch { number });
    }
    ranges.push(bytes);
  }
  let range_bytes: [Box<[u8]>; 3] = ranges
    .try_into()
    .map_err(|_| WorldResourceCaptureError::InvalidManifest)?;

  let capture = WorldResourceCapture {
    root,
    sqpack,
    ffxiv,
    index,
    data,
    index_bytes,
    range_bytes,
    index_sha256,
    range_sha256
  };
  if let Some(preflight) = preflight.as_mut() {
    let ranges = [
      capture.range_bytes[0].as_ref(),
      capture.range_bytes[1].as_ref(),
      capture.range_bytes[2].as_ref()
    ];
    (*preflight)(&capture.index_bytes, ranges).map_err(WorldResourceCaptureError::Preflight)?;
  }
  Ok(capture)
}
