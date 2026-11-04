use super::profiles::reviewed_production_profiles;
use super::world_admission::*;
use crate::profiles::{BuildProfile, CATALOG, REVIEWED_IMAGE_SHA256, SOURCE_VERSION};
use std::sync::atomic::{AtomicUsize, Ordering};

fn parse_hex_digest(value: &str) -> [u8; 32] {
  assert_eq!(value.len(), 64, "expected a SHA-256 hex digest");
  let mut digest = [0; 32];
  for (index, pair) in value.as_bytes().chunks_exact(2).enumerate() {
    let high = match pair[0] {
      b'0'..=b'9' => pair[0] - b'0',
      b'a'..=b'f' => pair[0] - b'a' + 10,
      _ => panic!("invalid digest hex")
    };
    let low = match pair[1] {
      b'0'..=b'9' => pair[1] - b'0',
      b'a'..=b'f' => pair[1] - b'a' + 10,
      _ => panic!("invalid digest hex")
    };
    digest[index] = (high << 4) | low;
  }
  digest
}

fn positive_observation() -> WorldAdmissionObservation {
  WorldAdmissionObservation {
    marker_revision: APPROVED_MARKER_REVISION.to_owned(),
    schema_bundle_id: SELECTED_SCHEMA_BUNDLE_ID,
    selected_index: SELECTED_INDEX,
    logical_assets: SELECTED_LOGICAL_ASSETS,
    ranges: SELECTED_RANGES,
    exh: SELECTED_WORLD_EXH
  }
}

fn selected_profile() -> &'static BuildProfile {
  let profiles = reviewed_production_profiles();
  &profiles[0]
}

#[test]
fn matching_observed_tuple_produces_assertion_backed_record() {
  let archive_access_attempts = AtomicUsize::new(0);
  let record = admit_world_with_observation(selected_profile(), || {
    archive_access_attempts.fetch_add(1, Ordering::SeqCst);
    positive_observation()
  })
  .expect("selected World tuple");
  assert_eq!(archive_access_attempts.load(Ordering::SeqCst), 1);
  assert_eq!(record.marker_revision, APPROVED_MARKER_REVISION);
  assert_eq!(record.profile.binding_profile_id, 0x7f8e_1d42_2026_1016);
  assert_eq!(record.profile.executable_sha256, REVIEWED_IMAGE_SHA256);
  assert_eq!(record.schema_bundle_id, SELECTED_SCHEMA_BUNDLE_ID);
  assert_eq!(record.logical_assets[1].asset, WorldAsset::WorldExh);
  assert_eq!(record.ranges[2].asset, WorldAsset::World0Exd);
  assert_eq!(record.exh.columns[5].ordinal, 5);
  assert_eq!(record.exh.columns[8].column_type, ExhColumnType::PackedBool1);
}

#[test]
fn pinned_original_world_hash_is_a_separate_audited_input() {
  const VERIFIED_ORIGINAL_WORLD_SHA256: &str = "b75395a27180503d05f9bdf9c7e081bc397bdb132508facb9dd4f468a480954a";
  assert_eq!(
    parse_hex_digest(EMITTED_ORIGINAL_WORLD_SHA256),
    parse_hex_digest(VERIFIED_ORIGINAL_WORLD_SHA256)
  );
  assert_eq!(EMITTED_ORIGINAL_WORLD_SHA256, VERIFIED_ORIGINAL_WORLD_SHA256);
  // External audit evidence, not a test fixture read: sha256sum of the pinned
  // original World source returned the literal above. The original source is
  // intentionally absent from this checkout, so this test does not claim to
  // hash it.
}

#[test]
fn selected_object_declares_the_audited_catalog_manifest_hash() {
  let selected = selected_profile();
  let declared = selected.catalog.sha256;
  assert_eq!(declared, CATALOG.sha256);
  assert_eq!(parse_hex_digest(declared).len(), 32);
  assert_eq!(
    declared,
    "2214d3296f0bc1aa9857c2b89e5d1d060e53d8a01e232575c2cda1d6a03106a6"
  );
  let record = admit_world(selected, positive_observation()).expect("selected catalog");
  assert_eq!(record.profile.catalog_manifest_sha256, declared);
}

#[test]
fn inconsistent_profile_fingerprint_is_rejected_before_any_archive_access() {
  let mut wrong_profile = selected_profile().clone();
  wrong_profile.fingerprint.digest[0] ^= 1;
  let archive_access_attempts = AtomicUsize::new(0);
  let result = admit_world_with_observation(&wrong_profile, || {
    archive_access_attempts.fetch_add(1, Ordering::SeqCst);
    positive_observation()
  });
  assert_eq!(result, Err(WorldAdmissionError::UnknownProfile));
  assert_eq!(archive_access_attempts.load(Ordering::SeqCst), 0);
}

#[test]
fn coherent_unknown_digest_is_rejected_before_deferred_observation() {
  let selected = selected_profile();
  let mut unknown_fingerprint = selected.fingerprint.clone();
  unknown_fingerprint.digest[0] ^= 1;
  let generic = selected.generic.expect("canonical generic profile");
  let unknown_generic = Box::leak(Box::new(andromeda_native::GenericBuildProfile {
    fingerprint: unknown_fingerprint.clone(),
    opaque_version: Some(SOURCE_VERSION.to_owned()),
    bindings: generic.bindings
  }));
  let mut unknown_profile = selected.clone();
  unknown_profile.fingerprint = unknown_fingerprint;
  unknown_profile.generic = Some(unknown_generic);

  let archive_access_attempts = AtomicUsize::new(0);
  let result = admit_world_with_observation(&unknown_profile, || {
    archive_access_attempts.fetch_add(1, Ordering::SeqCst);
    positive_observation()
  });
  assert_eq!(result, Err(WorldAdmissionError::UnknownProfile));
  assert_eq!(archive_access_attempts.load(Ordering::SeqCst), 0);
}

#[test]
fn wrong_selected_catalog_is_rejected_before_observation_checks() {
  let mut wrong_profile = selected_profile().clone();
  wrong_profile.catalog.sha256 = "wrong-catalog";
  let result = admit_world(&wrong_profile, positive_observation());
  assert_eq!(result, Err(WorldAdmissionError::WrongCatalog));
}

#[test]
fn same_marker_with_changed_index_or_logical_identity_is_rejected() {
  let mut changed_index = positive_observation();
  changed_index.selected_index.sha256[0] ^= 1;
  assert_eq!(
    admit_world(selected_profile(), changed_index),
    Err(WorldAdmissionError::WrongSelectedIndex)
  );

  let mut changed_range = positive_observation();
  changed_range.ranges[1].sha256[0] ^= 1;
  assert_eq!(
    admit_world(selected_profile(), changed_range),
    Err(WorldAdmissionError::WrongRange)
  );

  let mut changed_logical = positive_observation();
  changed_logical.logical_assets[2].sha256[0] ^= 1;
  assert_eq!(
    admit_world(selected_profile(), changed_logical),
    Err(WorldAdmissionError::WrongLogicalAsset)
  );
}

#[test]
fn schema_bundle_identity_must_match_both_source_inputs() {
  let mut changed_schema = positive_observation();
  changed_schema.schema_bundle_id =
    SchemaBundleId::from_emitted_original_and_formatted_source("wrong-original-world", FORMATTED_WORLD_SOURCE_SHA256);
  assert_eq!(
    admit_world(selected_profile(), changed_schema),
    Err(WorldAdmissionError::WrongSchemaBundle)
  );
}

#[test]
fn ordered_exh_swap_is_rejected_independently_of_asset_hashes() {
  let mut observation = positive_observation();
  observation.exh.columns.swap(5, 6);
  assert_eq!(observation.ranges, SELECTED_RANGES);
  assert_eq!(observation.logical_assets, SELECTED_LOGICAL_ASSETS);
  assert_eq!(
    admit_world(selected_profile(), observation),
    Err(WorldAdmissionError::ExhShapeMismatch)
  );
}

#[test]
fn unsupported_language_and_page_are_rejected() {
  let mut unsupported_language = positive_observation();
  unsupported_language.exh.languages = [1];
  assert_eq!(
    admit_world(selected_profile(), unsupported_language),
    Err(WorldAdmissionError::UnsupportedLanguage)
  );

  let mut wrong_page = positive_observation();
  wrong_page.exh.pages[0].row_count = MAX_WORLD_PAGE_ROWS + 1;
  assert_eq!(
    admit_world(selected_profile(), wrong_page),
    Err(WorldAdmissionError::WrongPage)
  );
}

#[test]
fn wrong_marker_and_unexpected_field_are_rejected() {
  let mut wrong_marker = positive_observation();
  wrong_marker.marker_revision.push_str("-changed");
  assert_eq!(
    admit_world(selected_profile(), wrong_marker),
    Err(WorldAdmissionError::WrongMarkerRevision)
  );

  let mut unexpected_asset = positive_observation();
  unexpected_asset.logical_assets[0].asset = WorldAsset::Unexpected(99);
  assert_eq!(
    admit_world(selected_profile(), unexpected_asset),
    Err(WorldAdmissionError::UnexpectedAsset)
  );
}

#[test]
fn range_bounds_are_explicit_and_checked_before_identity() {
  let mut out_of_bounds = positive_observation();
  out_of_bounds.ranges[0].offset = MAX_SELECTED_RANGE_END + 1;
  assert_eq!(
    admit_world(selected_profile(), out_of_bounds),
    Err(WorldAdmissionError::BoundsViolation)
  );

  let mut overflow = positive_observation();
  overflow.ranges[0].offset = u64::MAX;
  assert_eq!(
    admit_world(selected_profile(), overflow),
    Err(WorldAdmissionError::BoundsViolation)
  );

  let mut checked_add_overflow = positive_observation();
  checked_add_overflow.ranges[0].offset = MAX_SELECTED_RANGE_END;
  checked_add_overflow.ranges[0].size = u64::MAX;
  assert_eq!(
    admit_world(selected_profile(), checked_add_overflow),
    Err(WorldAdmissionError::BoundsViolation)
  );
}
