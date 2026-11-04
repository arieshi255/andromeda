//! Pure, World.Name-only compatibility admission.
//!
//! This module validates observations supplied by a caller.  It does not open
//! an archive, read a marker, select a profile, or publish a snapshot.  The
//! returned record is only the copied evidence tuple for the later world
//! implementation to consume.

use crate::profiles::{
  BuildProfile, CATALOG, FFXIV_ARCHITECTURE, FFXIV_EXE, FFXIV_GAME_ID, REVIEWED_IMAGE_SHA256, SOURCE_VERSION
};

pub type Sha256 = [u8; 32];

pub const APPROVED_MARKER_REVISION: &str = "2026.10.16.0000.0000";
pub const SELECTED_INDEX_SIZE: u64 = 647_152;
pub const SELECTED_DATA_SIZE: u64 = 338_435_200;
pub const MAX_SELECTED_RANGE_END: u64 = SELECTED_DATA_SIZE;
pub const MAX_WORLD_PAGE_ROWS: u32 = 65_536;

pub const EMITTED_ORIGINAL_WORLD_SHA256: &str = "b75395a27180503d05f9bdf9c7e081bc397bdb132508facb9dd4f468a480954a";
pub const FORMATTED_WORLD_SOURCE_SHA256: &str = "6fb83d34a4e64bd7634e544413761d6680b941bd2a3f43c5e91d76db0a9940cc";

/// The ID is deliberately a pair of immutable source identities.  It is
/// derived from the emitted original World source and its formatted package
/// source, rather than from EXH shape or a marker alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SchemaBundleId {
  pub emitted_original_world_sha256: &'static str,
  pub formatted_world_source_sha256: &'static str
}

impl SchemaBundleId {
  pub const fn from_emitted_original_and_formatted_source(
    emitted_original_world_sha256: &'static str,
    formatted_world_source_sha256: &'static str
  ) -> Self {
    Self {
      emitted_original_world_sha256,
      formatted_world_source_sha256
    }
  }
}

pub const SELECTED_SCHEMA_BUNDLE_ID: SchemaBundleId = SchemaBundleId::from_emitted_original_and_formatted_source(
  EMITTED_ORIGINAL_WORLD_SHA256,
  FORMATTED_WORLD_SOURCE_SHA256
);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldAsset {
  RootExl,
  WorldExh,
  World0Exd,
  Unexpected(u8)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LogicalAssetIdentity {
  pub asset: WorldAsset,
  pub size: u64,
  pub sha256: Sha256
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PhysicalRangeIdentity {
  pub asset: WorldAsset,
  pub offset: u64,
  pub size: u64,
  pub sha256: Sha256
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectedIndexIdentity {
  pub size: u64,
  pub sha256: Sha256
}

pub const SELECTED_INDEX_SHA256: Sha256 = [
  0xd0, 0x09, 0x96, 0xf5, 0x5c, 0xfb, 0x7c, 0xd7, 0x8a, 0x43, 0xe1, 0x66, 0xfd, 0x97, 0x3b, 0x5d, 0xe5, 0x50, 0x68,
  0x02, 0x25, 0x02, 0xd7, 0x6f, 0x91, 0xca, 0xad, 0x3e, 0x9b, 0x2b, 0xe8, 0xf4
];

pub const SELECTED_INDEX: SelectedIndexIdentity = SelectedIndexIdentity {
  size: SELECTED_INDEX_SIZE,
  sha256: SELECTED_INDEX_SHA256
};

pub const SELECTED_LOGICAL_ASSETS: [LogicalAssetIdentity; 3] = [
  LogicalAssetIdentity {
    asset: WorldAsset::RootExl,
    size: 238_923,
    sha256: [
      0x6e, 0x00, 0x53, 0xc2, 0xe1, 0x71, 0xfa, 0x93, 0x1a, 0x16, 0x73, 0x68, 0x63, 0x19, 0x90, 0xcb, 0x9b, 0x8f, 0x3f,
      0x96, 0x90, 0x49, 0xd5, 0x63, 0x7a, 0x49, 0x2d, 0x90, 0x1e, 0xe8, 0xae, 0x25
    ]
  },
  LogicalAssetIdentity {
    asset: WorldAsset::WorldExh,
    size: 78,
    sha256: [
      0x63, 0x3f, 0x03, 0xec, 0x4f, 0xc7, 0x13, 0xb5, 0xcf, 0xab, 0xc9, 0xae, 0x64, 0x8d, 0xce, 0xa3, 0xba, 0xa1, 0x80,
      0x3d, 0xe3, 0x1f, 0x9a, 0x57, 0x14, 0xa6, 0xbf, 0x07, 0x15, 0x2a, 0x00, 0x3b
    ]
  },
  LogicalAssetIdentity {
    asset: WorldAsset::World0Exd,
    size: 42_412,
    sha256: [
      0xfd, 0x86, 0x48, 0x84, 0xc5, 0x67, 0xe6, 0xe7, 0x1d, 0x3c, 0x89, 0x27, 0x02, 0x6c, 0xe6, 0x56, 0x8f, 0x1b, 0x3c,
      0x85, 0x97, 0x67, 0x47, 0x32, 0x0a, 0x8d, 0x8b, 0x70, 0x58, 0xe4, 0xda, 0x5e
    ]
  }
];

pub const SELECTED_RANGES: [PhysicalRangeIdentity; 3] = [
  PhysicalRangeIdentity {
    asset: WorldAsset::RootExl,
    offset: 172_429_440,
    size: 49_932,
    sha256: [
      0x70, 0x79, 0xe2, 0x9a, 0x44, 0xe2, 0xfe, 0xcd, 0xf1, 0x5b, 0xf5, 0x72, 0xb5, 0x36, 0x56, 0xc8, 0xd8, 0x4a, 0x1e,
      0x17, 0x15, 0x18, 0x24, 0x5e, 0xd7, 0xa6, 0x4e, 0xd1, 0xa7, 0x38, 0x6d, 0x28
    ]
  },
  PhysicalRangeIdentity {
    asset: WorldAsset::WorldExh,
    offset: 16_811_776,
    size: 195,
    sha256: [
      0x71, 0x98, 0x12, 0x70, 0x61, 0x02, 0xae, 0x3b, 0xb3, 0x1f, 0xce, 0x26, 0xc2, 0x86, 0xc5, 0x38, 0xa6, 0x0b, 0x65,
      0x47, 0xee, 0x99, 0xc1, 0xcc, 0x9c, 0x70, 0x60, 0xc2, 0xe8, 0xa1, 0x62, 0xbe
    ]
  },
  PhysicalRangeIdentity {
    asset: WorldAsset::World0Exd,
    offset: 214_575_744,
    size: 11_172,
    sha256: [
      0x5a, 0xb7, 0x1f, 0xe2, 0x2a, 0x9d, 0x95, 0xe0, 0xab, 0xb9, 0x71, 0x29, 0xfd, 0x50, 0x60, 0x78, 0x4b, 0x29, 0x75,
      0x38, 0xc7, 0xc7, 0x3c, 0x07, 0x3d, 0x91, 0x70, 0x2c, 0xcf, 0xee, 0x26, 0x2a
    ]
  }
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExhVariant {
  Default,
  Unexpected(u8)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExhColumnType {
  String,
  UInt8,
  PackedBool0,
  PackedBool1,
  Unexpected(u8)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExhColumn {
  pub ordinal: u8,
  pub column_type: ExhColumnType,
  pub kind_bits: u16,
  pub offset: u16,
  pub packed: bool
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExhPage {
  pub start_id: u32,
  pub row_count: u32
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorldExhShape {
  pub variant: ExhVariant,
  pub fixed_row_size: u16,
  pub columns: [ExhColumn; 9],
  pub languages: [u8; 1],
  pub pages: [ExhPage; 1]
}

pub const SELECTED_WORLD_EXH: WorldExhShape = WorldExhShape {
  variant: ExhVariant::Default,
  fixed_row_size: 16,
  columns: [
    ExhColumn {
      ordinal: 0,
      column_type: ExhColumnType::String,
      kind_bits: 0x0000,
      offset: 0,
      packed: false
    },
    ExhColumn {
      ordinal: 1,
      column_type: ExhColumnType::String,
      kind_bits: 0x0000,
      offset: 4,
      packed: false
    },
    ExhColumn {
      ordinal: 2,
      column_type: ExhColumnType::UInt8,
      kind_bits: 0x0003,
      offset: 8,
      packed: false
    },
    ExhColumn {
      ordinal: 3,
      column_type: ExhColumnType::UInt8,
      kind_bits: 0x0003,
      offset: 9,
      packed: false
    },
    ExhColumn {
      ordinal: 4,
      column_type: ExhColumnType::UInt8,
      kind_bits: 0x0003,
      offset: 10,
      packed: false
    },
    ExhColumn {
      ordinal: 5,
      column_type: ExhColumnType::PackedBool0,
      kind_bits: 0x0019,
      offset: 13,
      packed: true
    },
    ExhColumn {
      ordinal: 6,
      column_type: ExhColumnType::UInt8,
      kind_bits: 0x0003,
      offset: 11,
      packed: false
    },
    ExhColumn {
      ordinal: 7,
      column_type: ExhColumnType::UInt8,
      kind_bits: 0x0003,
      offset: 12,
      packed: false
    },
    ExhColumn {
      ordinal: 8,
      column_type: ExhColumnType::PackedBool1,
      kind_bits: 0x001a,
      offset: 13,
      packed: true
    }
  ],
  languages: [0],
  pages: [ExhPage {
    start_id: 0,
    row_count: 65_536
  }]
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorldAdmissionObservation {
  pub marker_revision: String,
  pub schema_bundle_id: SchemaBundleId,
  pub selected_index: SelectedIndexIdentity,
  pub logical_assets: [LogicalAssetIdentity; 3],
  pub ranges: [PhysicalRangeIdentity; 3],
  pub exh: WorldExhShape
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectedWorldProfileIdentity {
  pub executable_sha256: Sha256,
  pub catalog_manifest_sha256: &'static str,
  pub binding_profile_id: u64
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorldAdmissionRecord {
  pub profile: SelectedWorldProfileIdentity,
  pub marker_revision: String,
  pub schema_bundle_id: SchemaBundleId,
  pub selected_index: SelectedIndexIdentity,
  pub logical_assets: [LogicalAssetIdentity; 3],
  pub ranges: [PhysicalRangeIdentity; 3],
  pub exh: WorldExhShape
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldAdmissionError {
  UnknownProfile,
  WrongCatalog,
  WrongBindingProfile,
  WrongMarkerRevision,
  WrongSchemaBundle,
  WrongSelectedIndex,
  BoundsViolation,
  UnexpectedAsset,
  WrongLogicalAsset,
  WrongRange,
  UnsupportedLanguage,
  WrongPage,
  ExhShapeMismatch
}

fn selected_profile_identity(profile: &BuildProfile) -> Result<SelectedWorldProfileIdentity, WorldAdmissionError> {
  if !profile.selectable || profile.test_only {
    return Err(WorldAdmissionError::UnknownProfile);
  }
  if profile.fingerprint.game_id.as_str() != FFXIV_GAME_ID ||
    !profile.fingerprint.target.module.eq_ignore_ascii_case(FFXIV_EXE) ||
    profile.fingerprint.target.architecture != FFXIV_ARCHITECTURE
  {
    return Err(WorldAdmissionError::UnknownProfile);
  }
  let generic = profile.generic.ok_or(WorldAdmissionError::UnknownProfile)?;
  if generic.fingerprint != profile.fingerprint || generic.opaque_version.as_deref() != Some(SOURCE_VERSION) {
    return Err(WorldAdmissionError::UnknownProfile);
  }
  if profile.catalog != CATALOG {
    return Err(WorldAdmissionError::WrongCatalog);
  }
  let binding_profile_id = generic.bindings.profile_id;
  if binding_profile_id == 0 {
    return Err(WorldAdmissionError::WrongBindingProfile);
  }
  if profile.fingerprint.digest != REVIEWED_IMAGE_SHA256 {
    return Err(WorldAdmissionError::UnknownProfile);
  }
  if binding_profile_id != 0x7f8e_1d42_2026_1016 {
    return Err(WorldAdmissionError::WrongBindingProfile);
  }
  Ok(SelectedWorldProfileIdentity {
    executable_sha256: profile.fingerprint.digest,
    catalog_manifest_sha256: profile.catalog.sha256,
    binding_profile_id
  })
}

fn validate_range_bounds(ranges: &[PhysicalRangeIdentity; 3]) -> Result<(), WorldAdmissionError> {
  for range in ranges {
    if range.size == 0 ||
      range.offset > MAX_SELECTED_RANGE_END ||
      range
        .offset
        .checked_add(range.size)
        .is_none_or(|end| end > MAX_SELECTED_RANGE_END)
    {
      return Err(WorldAdmissionError::BoundsViolation);
    }
  }
  Ok(())
}

fn validate_exh_shape(shape: &WorldExhShape) -> Result<(), WorldAdmissionError> {
  if shape.languages != [0] {
    return Err(WorldAdmissionError::UnsupportedLanguage);
  }
  let page = shape.pages[0];
  if page.row_count == 0 || page.row_count > MAX_WORLD_PAGE_ROWS || page.start_id.checked_add(page.row_count).is_none()
  {
    return Err(WorldAdmissionError::WrongPage);
  }
  if shape.variant != ExhVariant::Default || shape.fixed_row_size != 16 {
    return Err(WorldAdmissionError::ExhShapeMismatch);
  }
  if shape != &SELECTED_WORLD_EXH {
    return Err(WorldAdmissionError::ExhShapeMismatch);
  }
  Ok(())
}

fn validate_observation(
  profile: SelectedWorldProfileIdentity,
  observation: WorldAdmissionObservation
) -> Result<WorldAdmissionRecord, WorldAdmissionError> {
  if observation.marker_revision != APPROVED_MARKER_REVISION {
    return Err(WorldAdmissionError::WrongMarkerRevision);
  }
  if observation.schema_bundle_id != SELECTED_SCHEMA_BUNDLE_ID {
    return Err(WorldAdmissionError::WrongSchemaBundle);
  }
  if observation.selected_index != SELECTED_INDEX {
    return Err(WorldAdmissionError::WrongSelectedIndex);
  }
  validate_range_bounds(&observation.ranges)?;
  if observation
    .logical_assets
    .iter()
    .any(|asset| matches!(asset.asset, WorldAsset::Unexpected(_))) ||
    observation
      .ranges
      .iter()
      .any(|range| matches!(range.asset, WorldAsset::Unexpected(_)))
  {
    return Err(WorldAdmissionError::UnexpectedAsset);
  }
  if observation.logical_assets != SELECTED_LOGICAL_ASSETS {
    return Err(WorldAdmissionError::WrongLogicalAsset);
  }
  if observation.ranges != SELECTED_RANGES {
    return Err(WorldAdmissionError::WrongRange);
  }
  validate_exh_shape(&observation.exh)?;
  Ok(WorldAdmissionRecord {
    profile,
    marker_revision: observation.marker_revision,
    schema_bundle_id: observation.schema_bundle_id,
    selected_index: observation.selected_index,
    logical_assets: observation.logical_assets,
    ranges: observation.ranges,
    exh: observation.exh
  })
}

/// Validate the complete selected World tuple without performing any I/O.
pub(crate) fn admit_world(
  selected_profile: &BuildProfile,
  observation: WorldAdmissionObservation
) -> Result<WorldAdmissionRecord, WorldAdmissionError> {
  let profile = selected_profile_identity(selected_profile)?;
  validate_observation(profile, observation)
}

/// Select the profile before evaluating deferred observations.  The closure is
/// the pure boundary's stand-in for a later archive observation and is invoked
/// exactly once only after the selected profile is accepted.
pub(crate) fn admit_world_with_observation<F>(
  selected_profile: &BuildProfile,
  observe: F
) -> Result<WorldAdmissionRecord, WorldAdmissionError>
where
  F: FnOnce() -> WorldAdmissionObservation
{
  let profile = selected_profile_identity(selected_profile)?;
  validate_observation(profile, observe())
}
