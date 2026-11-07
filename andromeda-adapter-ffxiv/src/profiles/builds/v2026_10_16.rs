//! Reviewed executable record. Additional reviewed versions get sibling records.
use crate::profiles::{self, BuildProfile, SheetSchemaCompatibility, compiled, sheets};
use andromeda_native::GenericBuildProfile;
use std::sync::LazyLock;

pub const VERSION: &str = "2026.10.16.0000.0000";
pub const IMAGE_SHA256: [u8; 32] = [
  0x46, 0xa5, 0x2a, 0xb1, 0xdb, 0xe8, 0x0b, 0x9a, 0x8d, 0x6c, 0x4d, 0x45, 0x31, 0xbf, 0x66, 0x69, 0x39, 0x04, 0x20,
  0x0c, 0x51, 0x35, 0xfa, 0xca, 0xcd, 0x05, 0x3e, 0xf2, 0x8a, 0x5d, 0xe1, 0x4a
];
pub const SHEET_COMPATIBILITY: SheetSchemaCompatibility = SheetSchemaCompatibility {
  schema_input_manifest_sha256: sheets::INPUT_MANIFEST_SHA256,
  marker_revision: "2026.10.16.0000.0000",
  api_major: sheets::API_MAJOR,
  api_minor: sheets::API_MINOR
};
static GENERIC: LazyLock<GenericBuildProfile> = LazyLock::new(|| GenericBuildProfile {
  fingerprint: profiles::ffxiv_identity(IMAGE_SHA256),
  opaque_version: Some(VERSION.into()),
  bindings: compiled::ARTIFACTS.bindings
});

pub(super) fn profile() -> BuildProfile {
  BuildProfile {
    implementation: profiles::NativeImplementation::Pinned,
    artifacts: Some(&compiled::ARTIFACTS),
    generic: Some(&GENERIC),
    fingerprint: profiles::ffxiv_identity(IMAGE_SHA256),
    provenance: compiled::ARTIFACTS.provenance,
    catalog: compiled::ARTIFACTS.catalog,
    projection_contracts: &[],
    execution_bindings: Some(crate::events::binding_profile()),
    sheet_schema: Some(SHEET_COMPATIBILITY),
    chat: Some(profiles::canonical_chat_projection()),
    selectable: true,
    test_only: false
  }
}
