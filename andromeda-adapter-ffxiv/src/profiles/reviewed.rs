//! The reviewed executable identity for the pinned generated binding set.
//!
//! This module reuses the complete generated `PINNED_BINDING_PROFILE`. It has
//! no route filtering, ABI overrides, clock-only subset, or copied signatures.

use std::sync::LazyLock;

use andromeda_ffxiv_api::native::bindings::{FROZEN_BINDING_COUNT, PINNED_BINDING_PROFILE, PINNED_PROFILE_ID};
use andromeda_native::GenericBuildProfile;

use super::{BuildProfile, CATALOG, PROVENANCE, SOURCE_VERSION, canonical_chat_projection, ffxiv_identity};

pub const REVIEWED_IMAGE_SHA256: [u8; 32] = [
  0x46, 0xa5, 0x2a, 0xb1, 0xdb, 0xe8, 0x0b, 0xe9, 0x8a, 0xd6, 0xc4, 0x53, 0x1b, 0xf6, 0x66, 0x93, 0x90, 0x42, 0x00,
  0xc5, 0x13, 0x5f, 0xac, 0xac, 0xd0, 0x53, 0xef, 0x28, 0xa5, 0xde, 0x14, 0x0a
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
