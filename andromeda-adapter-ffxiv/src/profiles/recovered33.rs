//! Compiled artifact identity for the thirteen-declaration recovered family.
use super::families::{NativeApiFamilyId, NativeLayoutFamilyId};
use super::{BindingFamilyId, CatalogDependency, NativeFamily, ProfileArtifacts, ProfileProvenance};

pub const IR_SHA256: &str = "0def465b6bfafe327cb81c767af439b1c87622db4a2edb4dd296f368c4231162";
pub const GENERATED_SOURCE_SHA256: &str = "c2c06fdebe7293bb0aec1f5e9e8af4262be9a61b42de60f2d89c7c086b6322b5";
pub const NATIVE_FAMILY: NativeFamily = NativeFamily {
  api: NativeApiFamilyId(IR_SHA256),
  layout: NativeLayoutFamilyId(GENERATED_SOURCE_SHA256)
};
pub const PROVENANCE: ProfileProvenance = ProfileProvenance {
  source_commit: super::compiled::SOURCE_COMMIT,
  source_version: "recovered-2016.07.05.0000.0001",
  ir_schema: 2,
  ir_sha256: IR_SHA256,
  source_manifest_sha256: "8e698406c16965b176ebb0aa75b9e311e88e515d1358079b2607356298f71515",
  generated_source_sha256: GENERATED_SOURCE_SHA256,
  profile_manifest_sha256: "636ac77af15759050b31c5a00741a94eed594f22ecfb8d53223c2ac71e396077"
};
pub const CATALOG: CatalogDependency = CatalogDependency {
  path: "../andromeda-ffxiv-api/src/native/recovered33/recovered-bindings.json",
  binding_count: 11,
  direct_count: 2,
  virtual_count: 1,
  static_count: 8,
  sha256: PROVENANCE.profile_manifest_sha256
};
pub static ARTIFACTS: ProfileArtifacts = ProfileArtifacts {
  native_family: NATIVE_FAMILY,
  binding_family: BindingFamilyId {
    manifest_sha256: CATALOG.sha256,
    profile_id: crate::recovered33::BINDINGS.profile_id
  },
  provenance: PROVENANCE,
  catalog: CATALOG,
  bindings: &crate::recovered33::BINDINGS,
  compiled_native_source_sha256: GENERATED_SOURCE_SHA256
};
