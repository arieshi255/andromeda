//! Immutable reviewed registration and latest-first catalog construction.
//! No executable version or source version is selected by a shared constant.
use super::{BuildProfile, ProfileError};
use crate::registry::FfxivGameVersion;
use std::sync::LazyLock;

#[path = "builds/v2016_07_05.rs"]
pub(crate) mod v2016_07_05;
#[path = "builds/v2026_10_16.rs"]
mod v2026_10_16;

// Historical identity aliases for existing source/audit fixtures, not defaults.
pub use v2026_10_16::{IMAGE_SHA256 as REVIEWED_IMAGE_SHA256, SHEET_COMPATIBILITY as REVIEWED_SHEET_SCHEMA};

// Add reviewed build constructors here. Registration order is not precedence:
// the catalog sorts by numeric FFXIV executable version, newest first.
const REGISTERED_BUILDS: &[fn() -> BuildProfile] = &[v2026_10_16::profile, v2016_07_05::profile];

fn assemble_catalog(profiles: Vec<BuildProfile>) -> Result<Vec<BuildProfile>, ProfileError> {
  let mut keyed = Vec::with_capacity(profiles.len());
  for profile in profiles {
    profile.validate()?;
    if !profile.selectable || profile.test_only {
      return Err(ProfileError::InvalidIdentity);
    }
    if keyed
      .iter()
      .any(|(_, previous): &(FfxivGameVersion, BuildProfile)| previous.fingerprint == profile.fingerprint)
    {
      return Err(ProfileError::AmbiguousBuild);
    }
    let version = profile
      .generic
      .and_then(|generic| generic.opaque_version.as_deref())
      .filter(|version| !version.is_empty())
      .ok_or(ProfileError::InvalidIdentity)?;
    let version = version
      .parse::<FfxivGameVersion>()
      .map_err(|_| ProfileError::InvalidIdentity)?;
    keyed.push((version, profile));
  }
  keyed.sort_by(|(left, _), (right, _)| right.cmp(left));
  Ok(keyed.into_iter().map(|(_, profile)| profile).collect())
}

/// Newest reviewed version is considered first, but an exact identity miss
/// continues through all older records. Unknown builds never inherit it.
pub fn reviewed_production_profiles() -> &'static [BuildProfile] {
  static CATALOG: LazyLock<Vec<BuildProfile>> = LazyLock::new(|| {
    assemble_catalog(REGISTERED_BUILDS.iter().map(|build| build()).collect())
      .expect("invalid reviewed FFXIV build catalog")
  });
  CATALOG.as_slice()
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::profiles::{CALLABLE_BINDING_COUNT, ffxiv_identity, select_profile};
  use andromeda_native::GenericBuildProfile;

  fn parse_identity(hex: &str) -> [u8; 32] {
    assert_eq!(hex.len(), 64);
    let mut digest = [0; 32];
    for (index, pair) in hex.as_bytes().chunks_exact(2).enumerate() {
      digest[index] = u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap();
    }
    digest
  }

  #[test]
  fn reviewed_identity_literal_selects_complete_catalog() {
    let expected = parse_identity("46a52ab1dbe80b9a8d6c4d4531bf66693904200c5135facacd053ef28a5de14a");
    assert_eq!(REVIEWED_IMAGE_SHA256, expected);
    let selected = select_profile(reviewed_production_profiles(), &ffxiv_identity(expected)).unwrap();
    assert_eq!(
      selected.generic.unwrap().opaque_version.as_deref(),
      Some(v2026_10_16::VERSION)
    );
    assert_eq!(selected.generic.unwrap().bindings.entries.len(), CALLABLE_BINDING_COUNT);
    let mut mutated = expected;
    mutated[0] ^= 1;
    assert!(matches!(
      select_profile(reviewed_production_profiles(), &ffxiv_identity(mutated)),
      Err(ProfileError::UnknownBuild)
    ));
  }

  #[test]
  fn recovered_identity_literal_selects_its_own_compiled_families() {
    let expected = parse_identity("d818584c782bbe3cacbc2b306391e6f3246bc3065c517a3324784e49d572ba12");
    let selected = select_profile(reviewed_production_profiles(), &ffxiv_identity(expected)).unwrap();
    assert_eq!(
      selected.generic.unwrap().opaque_version.as_deref(),
      Some(v2016_07_05::VERSION)
    );
    assert_eq!(selected.generic.unwrap().bindings.entries.len(), 11);
    assert_eq!(
      selected.implementation.family(),
      crate::profiles::recovered33::NATIVE_FAMILY
    );
    assert_eq!(
      selected.sheet_schema.unwrap().schema_input_manifest_sha256,
      andromeda_ffxiv_api::data_abi::RECOVERED_33_SHEET_SCHEMA
    );
    assert!(selected.sheet_schema.unwrap().uses_compiled_reader());
    assert!(crate::profiles::is_reviewed_production_profile(selected));
  }

  #[test]
  fn previous_wrong_identity_transcription_is_rejected() {
    let previous = parse_identity("46a52ab1dbe80be98ad6c4531bf66693904200c5135facacd053ef28a5de140a");
    assert!(matches!(
      select_profile(reviewed_production_profiles(), &ffxiv_identity(previous)),
      Err(ProfileError::UnknownBuild)
    ));
  }

  fn fixture(version: &str, digest: u8) -> BuildProfile {
    let mut profile = crate::profiles::fixtures::catalog()[0].clone();
    let generic = Box::leak(Box::new(GenericBuildProfile {
      fingerprint: ffxiv_identity([digest; 32]),
      opaque_version: Some(version.into()),
      bindings: profile.generic.unwrap().bindings
    }));
    profile.generic = Some(generic);
    profile.fingerprint = generic.fingerprint.clone();
    profile
  }

  #[test]
  fn latest_is_first_and_exact_miss_falls_back_without_relabeling_source() {
    let profiles = assemble_catalog(vec![
      fixture("2026.9.30.0000.0000", 1),
      fixture("2026.11.1.0000.0000", 3),
      fixture("2026.10.16.0000.0000", 2),
    ])
    .unwrap();
    assert_eq!(
      profiles
        .iter()
        .map(|profile| profile.fingerprint.digest[0])
        .collect::<Vec<_>>(),
      [3, 2, 1]
    );
    // All three genuinely share one source artifact record. Only executable
    // versions differ; no fake source-version rewrite is necessary.
    for digest in [3, 2, 1] {
      let selected = select_profile(&profiles, &ffxiv_identity([digest; 32])).unwrap();
      assert_eq!(selected.fingerprint.digest, [digest; 32]);
      assert_eq!(selected.provenance, profiles[0].provenance);
      assert!(std::ptr::eq(
        selected.artifacts.unwrap(),
        profiles[0].artifacts.unwrap()
      ));
    }
    assert!(matches!(
      select_profile(&profiles, &ffxiv_identity([99; 32])),
      Err(ProfileError::UnknownBuild)
    ));
    let reordered = assemble_catalog(profiles.into_iter().rev().collect()).unwrap();
    assert_eq!(reordered[0].fingerprint.digest, [3; 32]);
  }

  #[test]
  fn ambiguous_or_invalid_registered_builds_fail_closed() {
    assert!(matches!(
      assemble_catalog(vec![fixture("2026.1.1", 1), fixture("2026.2.1", 1)]),
      Err(ProfileError::AmbiguousBuild)
    ));
    assert!(matches!(
      assemble_catalog(vec![fixture("not-a-game-version", 1)]),
      Err(ProfileError::InvalidIdentity)
    ));
    assert!(assemble_catalog(vec![]).unwrap().is_empty());
  }
}
