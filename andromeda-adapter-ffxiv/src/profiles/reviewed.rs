//! The reviewed executable identity for the pinned generated binding set.
//!
//! This module reuses the complete generated `PINNED_BINDING_PROFILE`. It has
//! no route filtering, ABI overrides, clock-only subset, or copied signatures.

use std::sync::LazyLock;

use andromeda_ffxiv_api::native::bindings::{FROZEN_BINDING_COUNT, PINNED_BINDING_PROFILE, PINNED_PROFILE_ID};
use andromeda_native::GenericBuildProfile;

use super::{canonical_chat_projection, ffxiv_identity, BuildProfile, CATALOG, PROVENANCE, SOURCE_VERSION};

pub const REVIEWED_IMAGE_SHA256: [u8; 32] = [
  0x46, 0xa5, 0x2a, 0xb1, 0xdb, 0xe8, 0x0b, 0x9a, 0x8d, 0x6c, 0x4d, 0x45, 0x31, 0xbf, 0x66, 0x69, 0x39, 0x04, 0x20,
  0x0c, 0x51, 0x35, 0xfa, 0xca, 0xcd, 0x05, 0x3e, 0xf2, 0x8a, 0x5d, 0xe1, 0x4a
];

static REVIEWED_GENERIC_PROFILE: LazyLock<GenericBuildProfile> = LazyLock::new(|| GenericBuildProfile {
  fingerprint: ffxiv_identity(REVIEWED_IMAGE_SHA256),
  opaque_version: Some(SOURCE_VERSION.to_owned()),
  bindings: &PINNED_BINDING_PROFILE
});

static REVIEWED_BUILD_PROFILE: LazyLock<BuildProfile> = LazyLock::new(|| BuildProfile {
  generic: Some(&REVIEWED_GENERIC_PROFILE),
  fingerprint: ffxiv_identity(REVIEWED_IMAGE_SHA256),
  provenance: PROVENANCE,
  catalog: CATALOG,
  projection_contracts: &[],
  chat: Some(canonical_chat_projection()),
  selectable: true,
  test_only: false
});

/// Return the stable immutable production catalog.
pub fn reviewed_production_profiles() -> &'static [BuildProfile] {
  static CATALOG: LazyLock<&'static [BuildProfile]> = LazyLock::new(|| {
    assert_eq!(PINNED_PROFILE_ID, PINNED_BINDING_PROFILE.profile_id);
    assert_eq!(FROZEN_BINDING_COUNT, super::CALLABLE_BINDING_COUNT);
    Box::leak(Box::new([REVIEWED_BUILD_PROFILE.clone()]))
  });
  *CATALOG
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::profiles::{select_profile, ProfileError, CALLABLE_BINDING_COUNT};

  const REVIEWED_IDENTITY_HEX: &str = "46a52ab1dbe80b9a8d6c4d4531bf66693904200c5135facacd053ef28a5de14a";
  const PREVIOUS_WRONG_IDENTITY_HEX: &str = "46a52ab1dbe80be98ad6c4531bf66693904200c5135facacd053ef28a5de140a";

  fn hex_nibble(value: u8) -> u8 {
    match value {
      b'0'..=b'9' => value - b'0',
      b'a'..=b'f' => value - b'a' + 10,
      b'A'..=b'F' => value - b'A' + 10,
      _ => panic!("invalid hexadecimal identity")
    }
  }

  fn parse_identity(hex: &str) -> [u8; 32] {
    assert_eq!(hex.len(), 64);
    let mut digest = [0; 32];
    for (index, pair) in hex.as_bytes().chunks_exact(2).enumerate() {
      digest[index] = (hex_nibble(pair[0]) << 4) | hex_nibble(pair[1]);
    }
    digest
  }

  #[test]
  fn reviewed_identity_literal_selects_complete_catalog() {
    let expected = parse_identity(REVIEWED_IDENTITY_HEX);
    assert_eq!(REVIEWED_IMAGE_SHA256, expected);

    let catalog = reviewed_production_profiles();
    let selected = select_profile(catalog, &ffxiv_identity(expected)).expect("reviewed identity");
    assert!(std::ptr::eq(selected, &catalog[0]));
    assert_eq!(
      selected.generic.expect("canonical profile").bindings.entries.len(),
      CALLABLE_BINDING_COUNT
    );
    assert_eq!(CALLABLE_BINDING_COUNT, 2_831);

    let mut mutated = expected;
    mutated[0] ^= 1;
    assert!(matches!(
      select_profile(catalog, &ffxiv_identity(mutated)),
      Err(ProfileError::UnknownBuild)
    ));
  }

  #[test]
  fn previous_wrong_identity_transcription_is_rejected() {
    let expected = parse_identity(REVIEWED_IDENTITY_HEX);
    let previous_wrong = parse_identity(PREVIOUS_WRONG_IDENTITY_HEX);
    assert_ne!(previous_wrong, expected);

    let catalog = reviewed_production_profiles();
    assert!(matches!(
      select_profile(catalog, &ffxiv_identity(previous_wrong)),
      Err(ProfileError::UnknownBuild)
    ));
    assert!(select_profile(catalog, &ffxiv_identity(expected)).is_ok());
  }
}
