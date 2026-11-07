//! Controlled DLL route records; unreachable from production authorization.
use crate::profiles::{self, BuildProfile, NativeImplementation, ProfileArtifacts};
use andromeda_native::{GenericBuildFingerprint, GenericBuildProfile, support::BindingProfile};

pub(crate) fn profile(
  fingerprint: GenericBuildFingerprint,
  bindings: &'static BindingProfile,
  lobby_vtable_rva: u32
) -> BuildProfile {
  let artifacts = Box::leak(Box::new(ProfileArtifacts {
    bindings,
    binding_family: profiles::BindingFamilyId {
      profile_id: bindings.profile_id,
      ..profiles::recovered33::ARTIFACTS.binding_family
    },
    ..profiles::recovered33::ARTIFACTS
  }));
  let generic = Box::leak(Box::new(GenericBuildProfile {
    fingerprint: fingerprint.clone(),
    opaque_version: Some("2016.07.05.0000.0001".into()),
    bindings
  }));
  BuildProfile {
    implementation: NativeImplementation::Recovered33 { lobby_vtable_rva },
    artifacts: Some(artifacts),
    generic: Some(generic),
    fingerprint,
    provenance: artifacts.provenance,
    catalog: artifacts.catalog,
    projection_contracts: &[],
    execution_bindings: None,
    sheet_schema: None,
    chat: None,
    selectable: true,
    test_only: true
  }
}
