//! Adapter-local admission for the optional installed-game sheet reader.
//!
//! This is deliberately not an interface publication.  Native profile
//! admission remains authoritative for hooks; failure here only leaves the
//! optional data-local route unavailable.  The marker is opened from the
//! selected executable's game-root handle, and that same retained root is
//! transferred to `OnDemandSheetReader` for SqPack descendants.

use std::{path::Path, str};

use crate::anchored_archive::{AnchoredArchive, AnchoredArchiveError};
use crate::native_runtime::FfxivNativeRuntime;
use crate::profiles::{FFXIV_ARCHITECTURE, REVIEWED_SHEET_SCHEMA};
use crate::registry::{FFXIV_EXE, GameRegistry};
use crate::sheet_reader::{
  EnumeratedPage, OnDemandSheetReader, RowRead, SheetPageMetadata, SheetReaderError, SheetReaderOpenError
};

#[cfg(test)]
mod recovered33_tests;

/// The frozen marker revision is a data revision, not an executable/profile
/// digest and not an API version.
pub(crate) const APPROVED_MARKER_REVISION: &str = REVIEWED_SHEET_SCHEMA.marker_revision;

/// Content-sensitive identity of the generated sheet bundle.  This is the
/// canonical input manifest recorded in `andromeda-ffxiv-sheets/PROVENANCE.md`.
pub(crate) const GENERATED_SCHEMA_INPUT_MANIFEST_SHA256: &str = crate::profiles::sheets::INPUT_MANIFEST_SHA256;

/// Reserved for the later copied-data surface; it is not published in B2.
pub(crate) const DATA_LOCAL_API_MAJOR: u16 = 1;
pub(crate) const DATA_LOCAL_API_MINOR: u16 = 0;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SheetDataIdentity {
  /// Exact reviewed native executable profile identity.
  pub(crate) marker_revision: String,
  /// Observed installed-data revision from the anchored marker.
  pub(crate) profile_digest: [u8; 32],
  pub(crate) runtime_generation: u64,
  /// Full generated-source input identity, independent of the data revision.
  pub(crate) schema_input_manifest: &'static str,
  /// Reserved B2 metadata; no API negotiation occurs here.
  pub(crate) api_major: u16,
  pub(crate) api_minor: u16
}

/// The optional, adapter-owned data-local reader.  It has no ABI or plugin
/// publication in this phase.
pub(crate) struct SheetDataLocal {
  identity: SheetDataIdentity,
  reader: OnDemandSheetReader
}

impl SheetDataLocal {
  pub(crate) fn identity(&self) -> &SheetDataIdentity {
    &self.identity
  }

  pub(crate) fn read_row(
    &self,
    sheet: &str,
    language: u8,
    row: u32,
    subrow: Option<u16>
  ) -> Result<RowRead, SheetReaderError> {
    self.reader.read_row(sheet, language, row, subrow)
  }

  pub(crate) fn sheet_names(&self) -> Result<Box<[String]>, SheetReaderError> {
    self.reader.sheet_names()
  }

  pub(crate) fn page_metadata(
    &self,
    sheet: &str,
    language: u8,
    page_start_id: u32
  ) -> Result<SheetPageMetadata, SheetReaderError> {
    self.reader.page_metadata(sheet, language, page_start_id)
  }

  pub(crate) fn read_header(&self, sheet: &str) -> Result<ironworks::file::exh::ExcelHeader, SheetReaderError> {
    self.reader.read_header(sheet)
  }

  pub(crate) fn enumerate_page(
    &self,
    sheet: &str,
    language: u8,
    page_start_id: u32
  ) -> Result<EnumeratedPage, SheetReaderError> {
    self.reader.enumerate_page(sheet, language, page_start_id)
  }

  pub(crate) fn reader(&self) -> &OnDemandSheetReader {
    &self.reader
  }

  #[cfg(any(test, feature = "host-test-seam"))]
  pub(crate) fn set_marker_observation_for_test(&self, revision: &str) {
    self.reader.set_marker_observation_for_test(revision);
  }
}

#[derive(Debug)]
pub(crate) enum SheetAdmissionError {
  MissingGamePaths,
  MissingProfile,
  MissingModule,
  GenerationMismatch,
  ProfileMismatch,
  NonProductionProfile,
  MarkerUnavailable,
  WrongMarker,
  Root(AnchoredArchiveError),
  Reader(SheetReaderOpenError)
}

/// Try the optional route without affecting the already verified native
/// adapter.  In particular, this performs no executable read or rehash.
pub(crate) fn admit(registry: &GameRegistry, runtime: &FfxivNativeRuntime<'static>) -> Option<SheetDataLocal> {
  admit_result(registry, runtime).ok()
}

pub(crate) fn admit_result(
  registry: &GameRegistry,
  runtime: &FfxivNativeRuntime<'static>
) -> Result<SheetDataLocal, SheetAdmissionError> {
  let paths = registry.game_paths().ok_or(SheetAdmissionError::MissingGamePaths)?;
  let profile = registry.selected_profile().ok_or(SheetAdmissionError::MissingProfile)?;
  let module = registry.module().ok_or(SheetAdmissionError::MissingModule)?;
  let generation = runtime.module().generation();

  if generation == 0 || module.generation() != generation {
    return Err(SheetAdmissionError::GenerationMismatch);
  }
  let runtime_profile = runtime.selected_profile();
  let fingerprint = registry.fingerprint().ok_or(SheetAdmissionError::ProfileMismatch)?;
  if !profile_is_admitted(profile, runtime_profile, &fingerprint) {
    return Err(SheetAdmissionError::NonProductionProfile);
  }
  open_selected_root(&paths.game_root, generation, profile)
}

/// The installed-data half of admission, after native profile/generation checks.
/// Tests exercise this exact path without authorizing a fixture as a game module.
fn open_selected_root(
  game_root: &Path,
  generation: u64,
  profile: &crate::profiles::BuildProfile
) -> Result<SheetDataLocal, SheetAdmissionError> {
  let sheet_schema = profile.sheet_schema.ok_or(SheetAdmissionError::NonProductionProfile)?;
  // The root is opened exactly once from the selected main executable path.
  // Both this marker and the later SqPack handles are descendants of it.
  let root = AnchoredArchive::open_root(game_root).map_err(SheetAdmissionError::Root)?;
  let marker = root
    .open_file("ffxivgame.ver")
    .map_err(|_| SheetAdmissionError::MarkerUnavailable)?;
  let marker_revision = read_marker(&marker).ok_or(SheetAdmissionError::MarkerUnavailable)?;
  if !marker_is_admitted(profile, &marker_revision) {
    return Err(SheetAdmissionError::WrongMarker);
  }

  let schema = crate::sheet_families::SheetFamily::select(sheet_schema.schema_input_manifest_sha256)
    .ok_or(SheetAdmissionError::NonProductionProfile)?;
  let reader = OnDemandSheetReader::open_from_root(root, marker, generation, marker_revision.clone(), false, schema)
    .map_err(SheetAdmissionError::Reader)?;
  Ok(SheetDataLocal {
    identity: SheetDataIdentity {
      marker_revision,
      profile_digest: profile.fingerprint.digest,
      runtime_generation: generation,
      schema_input_manifest: sheet_schema.schema_input_manifest_sha256,
      api_major: sheet_schema.api_major,
      api_minor: sheet_schema.api_minor
    },
    reader
  })
}

/// Test-only installed-root route.  It deliberately uses the Wine metadata
/// exception and never participates in production admission.
#[cfg(any(test, feature = "host-test-seam"))]
pub(crate) fn admit_for_wine_fixture(game_root: &Path, generation: u64) -> Result<SheetDataLocal, SheetAdmissionError> {
  let root = AnchoredArchive::open_root_for_wine_fixture(game_root).map_err(SheetAdmissionError::Root)?;
  let marker = root
    .open_file_for_wine_fixture("ffxivgame.ver")
    .map_err(|_| SheetAdmissionError::MarkerUnavailable)?;
  let marker_revision = read_marker(&marker).ok_or(SheetAdmissionError::MarkerUnavailable)?;
  if marker_revision != APPROVED_MARKER_REVISION {
    return Err(SheetAdmissionError::WrongMarker);
  }
  let reader = OnDemandSheetReader::open_from_root_for_wine_fixture(root, marker, generation, marker_revision.clone())
    .map_err(SheetAdmissionError::Reader)?;
  Ok(SheetDataLocal {
    identity: SheetDataIdentity {
      marker_revision,
      profile_digest: [0; 32],
      runtime_generation: generation,
      schema_input_manifest: GENERATED_SCHEMA_INPUT_MANIFEST_SHA256,
      api_major: DATA_LOCAL_API_MAJOR,
      api_minor: DATA_LOCAL_API_MINOR
    },
    reader
  })
}

fn read_marker(marker: &crate::archive_identity::ArchiveHandle) -> Option<String> {
  let bytes = marker.read_bounded(4096).ok()?;
  let text = str::from_utf8(&bytes).ok()?.trim().to_owned();
  (!text.is_empty()).then_some(text)
}

fn marker_is_admitted(profile: &crate::profiles::BuildProfile, marker: &str) -> bool {
  profile
    .sheet_schema
    .is_some_and(|schema| schema.marker_revision == marker)
}

fn profile_is_admitted(
  profile: &crate::profiles::BuildProfile,
  runtime_profile: &crate::profiles::BuildProfile,
  fingerprint: &andromeda_native::GenericBuildFingerprint
) -> bool {
  profile_is_admitted_in_catalog(
    profile,
    runtime_profile,
    fingerprint,
    crate::profiles::reviewed_production_profiles()
  )
}

fn profile_is_admitted_in_catalog(
  profile: &crate::profiles::BuildProfile,
  runtime_profile: &crate::profiles::BuildProfile,
  fingerprint: &andromeda_native::GenericBuildFingerprint,
  catalog: &[crate::profiles::BuildProfile]
) -> bool {
  !profile.test_only &&
    profile.selectable &&
    profile.validate().is_ok() &&
    catalog.iter().any(|candidate| std::ptr::eq(candidate, profile)) &&
    std::ptr::eq(runtime_profile, profile) &&
    profile.sheet_schema.is_some_and(|schema| schema.uses_compiled_reader()) &&
    profile.fingerprint == *fingerprint &&
    runtime_profile.fingerprint == profile.fingerprint &&
    profile.fingerprint.target.module.eq_ignore_ascii_case(FFXIV_EXE) &&
    profile.fingerprint.target.architecture == FFXIV_ARCHITECTURE
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn wrong_marker_is_not_admitted() {
    let profile = &crate::profiles::reviewed_production_profiles()[0];
    assert!(!marker_is_admitted(profile, "not-the-approved-revision"));
    assert!(!marker_is_admitted(profile, "2026.10.16.0000.0001"));
    assert!(marker_is_admitted(profile, APPROVED_MARKER_REVISION));
  }

  #[test]
  fn wrong_profile_is_not_admitted() {
    let profile = &crate::profiles::reviewed_production_profiles()[0];
    assert!(profile_is_admitted(profile, profile, &profile.fingerprint));
    let alternate_profile = profile.clone();
    assert!(!profile_is_admitted(
      &alternate_profile,
      profile,
      &alternate_profile.fingerprint
    ));

    let mut wrong_fingerprint = profile.fingerprint.clone();
    wrong_fingerprint.digest[0] ^= 1;
    assert!(!profile_is_admitted(profile, profile, &wrong_fingerprint));
  }

  #[test]
  fn schema_identity_is_independent_of_marker_revision() {
    assert_ne!(GENERATED_SCHEMA_INPUT_MANIFEST_SHA256, APPROVED_MARKER_REVISION);
    assert_eq!(DATA_LOCAL_API_MAJOR, 1);
  }

  #[test]
  fn reviewed_catalog_authority_shares_schema_but_never_crosses_build_markers() {
    let catalog = crate::profiles::fixtures::catalog();
    for profile in catalog {
      assert!(profile_is_admitted_in_catalog(
        profile,
        profile,
        &profile.fingerprint,
        catalog
      ));
      assert!(marker_is_admitted(
        profile,
        profile.sheet_schema.unwrap().marker_revision
      ));
      let other = &catalog[usize::from(profile.fingerprint.digest[0] == 1)];
      assert!(!marker_is_admitted(
        profile,
        other.sheet_schema.unwrap().marker_revision
      ));
      assert!(!profile_is_admitted_in_catalog(
        profile,
        other,
        &profile.fingerprint,
        catalog
      ));
      assert!(!profile_is_admitted(profile, profile, &profile.fingerprint));
      let copy = profile.clone();
      assert!(!profile_is_admitted_in_catalog(
        &copy,
        &copy,
        &copy.fingerprint,
        catalog
      ));
    }
    for unsupported in [
      None,
      Some(crate::profiles::SheetSchemaCompatibility {
        schema_input_manifest_sha256: "different-schema",
        ..REVIEWED_SHEET_SCHEMA
      })
    ] {
      let mut record = catalog[0].clone();
      record.sheet_schema = unsupported;
      let authority = [record];
      let record = &authority[0];
      assert!(!profile_is_admitted_in_catalog(
        record,
        record,
        &record.fingerprint,
        &authority
      ));
    }
  }

  #[test]
  #[ignore = "requires the approved installed Wine root"]
  fn installed_data_local_admission_reads_world_row() {
    let root = std::env::var_os("ANDROMEDA_FFXIV_SHEET_ROOT").expect("installed game root");
    let data = admit_for_wine_fixture(Path::new(&root), 1).expect("data-local admission");
    assert_eq!(data.identity().marker_revision, APPROVED_MARKER_REVISION);
    let row = data.read_row("World", 0, 21, None).expect("World row 21");
    assert!(!row.encoded.is_empty());
    assert_eq!(
      data
        .reader()
        .stock_string_field_for_test("World", 0, 21, 1)
        .expect("World.Name row 21"),
      "Ravana"
    );
    println!("B2A_DATA_LOCAL_WORLD_ROW_DONE accepted=true stock_name=Ravana");
  }

  #[test]
  #[ignore = "requires the approved installed Wine root"]
  fn installed_data_local_marker_change_retires_generation() {
    let root = std::env::var_os("ANDROMEDA_FFXIV_SHEET_ROOT").expect("installed game root");
    let data = admit_for_wine_fixture(Path::new(&root), 1).expect("data-local admission");
    data.set_marker_observation_for_test("deliberately-observed-marker-change");
    assert!(data.read_row("World", 0, 21, None).is_err());
    assert!(data.read_row("World", 0, 21, None).is_err());
    println!("B2A_DATA_LOCAL_MARKER_CHANGE_DONE retired=true");
  }
}
