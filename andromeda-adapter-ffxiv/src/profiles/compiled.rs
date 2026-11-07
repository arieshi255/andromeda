//! Identity of compiled native accessors, not a selected executable version.
use super::{CatalogDependency, ProfileArtifacts, ProfileProvenance};
use andromeda_ffxiv_api::native::bindings::PINNED_BINDING_PROFILE;

pub const SOURCE_COMMIT: &str = "cbc865fb8a24b434db4437daa565e024e4285f7b";
/// Source metadata label only. Executable versions belong to reviewed builds.
pub const SOURCE_VERSION: &str = "2026.10.16.0000.0000";
pub const IR_SCHEMA: u16 = 2;
pub const IR_SHA256: &str = "f155531ec31eed5df5244ed9f607c857405d688276241ef6d07b2c4d8cebaf1f";
pub const SOURCE_MANIFEST_SHA256: &str = "884405af626ccfe7f9749ed6dfdcfbb042ebef28024b86306729f4e61caa5581";
pub const GENERATED_SOURCE_SHA256: &str = "cb49665956596a3a706a10ac12fee7ccea5df63fbe1f883c19ecb43c33065296";
pub const PROFILE_MANIFEST_PATH: &str = "src/profiles/profile_manifest.json";
pub const CALLABLE_BINDING_COUNT: usize = 2_831;

pub const PROVENANCE: ProfileProvenance = ProfileProvenance {
  source_commit: SOURCE_COMMIT,
  source_version: SOURCE_VERSION,
  ir_schema: IR_SCHEMA,
  ir_sha256: IR_SHA256,
  source_manifest_sha256: SOURCE_MANIFEST_SHA256,
  generated_source_sha256: GENERATED_SOURCE_SHA256,
  profile_manifest_sha256: "2214d3296f0bc1aa9857c2b89e5d1d060e53d8a01e232575c2cda1d6a03106a6"
};
pub const CATALOG: CatalogDependency = CatalogDependency {
  path: PROFILE_MANIFEST_PATH,
  binding_count: CALLABLE_BINDING_COUNT,
  direct_count: 1_808,
  virtual_count: 906,
  static_count: 117,
  sha256: PROVENANCE.profile_manifest_sha256
};
pub static ARTIFACTS: ProfileArtifacts = ProfileArtifacts {
  native_family: super::COMPILED_NATIVE_FAMILY,
  binding_family: super::BindingFamilyId {
    manifest_sha256: CATALOG.sha256,
    profile_id: PINNED_BINDING_PROFILE.profile_id
  },
  provenance: PROVENANCE,
  catalog: CATALOG,
  bindings: &PINNED_BINDING_PROFILE,
  compiled_native_source_sha256: GENERATED_SOURCE_SHA256
};
