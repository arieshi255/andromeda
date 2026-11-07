//! Synthetic promotion records. Never part of the production catalog.
use super::*;

pub(crate) fn catalog() -> &'static [BuildProfile] {
  static FIXTURES: LazyLock<&'static [BuildProfile]> = LazyLock::new(|| {
    let records = [record(1, "fixture-a", "data-a"), record(2, "fixture-b", "data-b")];
    Box::leak(Box::new(records))
  });
  *FIXTURES
}

fn record(index: u8, version: &'static str, marker: &'static str) -> BuildProfile {
  let hex: &'static str = Box::leak(format!("{index:02x}").repeat(32).into_boxed_str());
  let provenance = ProfileProvenance {
    source_commit: Box::leak(format!("{index:02x}").repeat(20).into_boxed_str()),
    source_version: version,
    ir_sha256: hex,
    source_manifest_sha256: hex,
    generated_source_sha256: hex,
    profile_manifest_sha256: hex,
    ..PROVENANCE
  };
  let catalog = CatalogDependency {
    path: if index == 1 { "fixtures/a.json" } else { "fixtures/b.json" },
    sha256: hex,
    ..CATALOG
  };
  let bindings = Box::leak(Box::new(BindingProfile::new(
    100 + u64::from(index),
    andromeda_ffxiv_api::native::bindings::PINNED_PROFILE_ENTRIES
  )));
  let generic = Box::leak(Box::new(GenericBuildProfile {
    fingerprint: ffxiv_identity([index; 32]),
    opaque_version: Some(version.into()),
    bindings
  }));
  let artifacts = Box::leak(Box::new(ProfileArtifacts {
    native_family: COMPILED_NATIVE_FAMILY,
    binding_family: BindingFamilyId {
      manifest_sha256: catalog.sha256,
      profile_id: bindings.profile_id
    },
    provenance,
    catalog,
    bindings,
    compiled_native_source_sha256: GENERATED_SOURCE_SHA256
  }));
  BuildProfile {
    implementation: NativeImplementation::Pinned,
    artifacts: Some(artifacts),
    generic: Some(generic),
    fingerprint: generic.fingerprint.clone(),
    provenance,
    catalog,
    projection_contracts: &[],
    execution_bindings: None,
    sheet_schema: Some(SheetSchemaCompatibility {
      marker_revision: marker,
      ..REVIEWED_SHEET_SCHEMA
    }),
    chat: None,
    selectable: true,
    test_only: false
  }
}

#[test]
fn independent_artifacts_require_coherent_records_and_compiled_projection_family() {
  let records = catalog();
  for record in records {
    assert!(record.validate().is_ok());
    assert!(!is_reviewed_production_profile(record));
  }
  assert_ne!(records[0].provenance, records[1].provenance);
  assert_ne!(records[0].catalog.path, records[1].catalog.path);
  let mut changed = records[0].clone();
  changed.provenance.source_commit = records[1].provenance.source_commit;
  assert_eq!(changed.validate(), Err(ProfileError::InvalidProvenance));
  changed = records[0].clone();
  changed.artifacts = records[1].artifacts;
  assert_eq!(changed.validate(), Err(ProfileError::InvalidProvenance));
  changed = records[0].clone();
  changed.artifacts = Some(Box::leak(Box::new(ProfileArtifacts {
    native_family: COMPILED_NATIVE_FAMILY,
    binding_family: BindingFamilyId {
      manifest_sha256: changed.catalog.sha256,
      profile_id: changed.generic.unwrap().bindings.profile_id
    },
    compiled_native_source_sha256: "unsupported-compiled-layout",
    provenance: changed.provenance,
    catalog: changed.catalog,
    bindings: changed.generic.unwrap().bindings
  })));
  assert_eq!(changed.validate(), Err(ProfileError::SchemaMismatch));
}

#[test]
fn reviewed_records_share_native_family_without_sharing_binding_or_sheet_revision() {
  let records = catalog();
  let a = records[0].artifacts.unwrap();
  let b = records[1].artifacts.unwrap();
  assert_eq!(a.native_family, b.native_family);
  assert_ne!(a.binding_family, b.binding_family);
  let a_sheet = records[0].sheet_schema.unwrap();
  let b_sheet = records[1].sheet_schema.unwrap();
  assert_eq!(a_sheet.family(), b_sheet.family());
  assert_ne!(a_sheet.marker_revision, b_sheet.marker_revision);
  let mut mismatched = records[0].clone();
  mismatched.artifacts = Some(Box::leak(Box::new(ProfileArtifacts {
    native_family: a.native_family,
    binding_family: b.binding_family,
    provenance: a.provenance,
    catalog: a.catalog,
    bindings: a.bindings,
    compiled_native_source_sha256: a.compiled_native_source_sha256
  })));
  assert_eq!(mismatched.validate(), Err(ProfileError::InvalidProvenance));
  println!("FAMILY_RECORDS_BODY_DONE native=shared binding=distinct sheet=shared revision=distinct mismatch=rejected");
}
