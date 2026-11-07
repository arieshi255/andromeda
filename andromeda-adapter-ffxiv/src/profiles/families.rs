//! Reviewed compiled contracts, independent of executable versions and routes.
//!
//! These identities name complete artifacts. They do not authorize a build:
//! exact executable selection and per-operation native admission still apply.
use super::{BuildProfile, GENERATED_SOURCE_SHA256, IR_SHA256, ProfileError, select_profile, valid_hex};
use andromeda_native::{GenericBuildFingerprint, support::BindingProfile};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeApiFamilyId(pub &'static str);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeLayoutFamilyId(pub &'static str);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BindingFamilyId {
  pub manifest_sha256: &'static str,
  pub profile_id: u64
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SheetSchemaFamilyId(pub &'static str);

/// API and layout may evolve independently. Both must match the compiled
/// implementation before its generated wrappers or projections can be used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeFamily {
  pub api: NativeApiFamilyId,
  pub layout: NativeLayoutFamilyId
}

/// The complete existing family remains compiled under its original artifact
/// identities. A different family needs a separate implementation, not relabeling.
pub const COMPILED_NATIVE_FAMILY: NativeFamily = NativeFamily {
  api: NativeApiFamilyId(IR_SHA256),
  layout: NativeLayoutFamilyId(GENERATED_SOURCE_SHA256)
};

/// Exhaustive dispatch over complete compiled families. Unsupported identities
/// cannot acquire a variant; adding a family requires explicit consumer arms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeImplementation {
  Pinned,
  Recovered33 { lobby_vtable_rva: u32 }
}

impl NativeImplementation {
  pub fn family(self) -> NativeFamily {
    match self {
      Self::Pinned => COMPILED_NATIVE_FAMILY,
      Self::Recovered33 { .. } => super::recovered33::NATIVE_FAMILY
    }
  }

  pub fn validate(self) -> Result<(), ProfileError> {
    if matches!(self, Self::Recovered33 { lobby_vtable_rva: 0 }) {
      return Err(ProfileError::InvalidIdentity);
    }
    Ok(())
  }
}

/// One immutable selection after exact executable and version consistency
/// checks. Route tables remain borrowed from that executable's build record.
#[derive(Clone, Copy, Debug)]
pub struct SelectedFamilies<'a> {
  profile: &'a BuildProfile,
  native: NativeFamily,
  binding: BindingFamilyId,
  sheet: Option<SheetSchemaFamilyId>,
  routes: &'static BindingProfile,
  implementation: NativeImplementation
}

impl<'a> SelectedFamilies<'a> {
  pub fn profile(self) -> &'a BuildProfile {
    self.profile
  }
  pub fn native(self) -> NativeFamily {
    self.native
  }
  pub fn binding(self) -> BindingFamilyId {
    self.binding
  }
  pub fn sheet(self) -> Option<SheetSchemaFamilyId> {
    self.sheet
  }
  pub fn routes(self) -> &'static BindingProfile {
    self.routes
  }
  pub fn implementation(self) -> NativeImplementation {
    self.implementation
  }
}

pub fn select_families<'a>(
  catalog: &'a [BuildProfile],
  fingerprint: &GenericBuildFingerprint,
  observed_version: &str
) -> Result<SelectedFamilies<'a>, ProfileError> {
  let profile = select_profile(catalog, fingerprint)?;
  let generic = profile.generic.ok_or(ProfileError::MissingCanonicalBindings)?;
  if observed_version.is_empty() || generic.opaque_version.as_deref() != Some(observed_version) {
    return Err(ProfileError::UnknownBuild);
  }
  let native = profile
    .artifacts
    .map_or(COMPILED_NATIVE_FAMILY, |artifacts| artifacts.native_family);
  native.validate_compiled()?;
  Ok(SelectedFamilies {
    profile,
    native,
    binding: profile.artifacts.map_or(
      BindingFamilyId {
        manifest_sha256: profile.catalog.sha256,
        profile_id: generic.bindings.profile_id
      },
      |artifacts| artifacts.binding_family
    ),
    sheet: profile.sheet_schema.map(|sheet| sheet.family()),
    routes: profile.execution_bindings.unwrap_or(generic.bindings),
    implementation: profile.implementation
  })
}

impl NativeFamily {
  pub fn validate_compiled(self) -> Result<(), ProfileError> {
    if !valid_hex(self.api.0, 64) ||
      !valid_hex(self.layout.0, 64) ||
      (self != COMPILED_NATIVE_FAMILY && self != super::recovered33::NATIVE_FAMILY)
    {
      return Err(ProfileError::SchemaMismatch);
    }
    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn recovered_and_pinned_families_select_distinct_consumers_without_cross_layout_fallback() {
    let recovered = super::super::reviewed_production_profiles()[1].clone();
    let modern = super::super::reviewed_production_profiles()[0].clone();
    let catalog = [modern, recovered];
    for profile in &catalog {
      let version = profile.generic.unwrap().opaque_version.as_deref().unwrap();
      let selected = select_families(&catalog, &profile.fingerprint, version).unwrap();
      assert_eq!(selected.implementation(), profile.implementation);
      assert_eq!(selected.native(), profile.implementation.family());
      assert!(std::ptr::eq(
        selected.routes(),
        profile.execution_bindings.unwrap_or(profile.generic.unwrap().bindings)
      ));
    }
    assert_ne!(catalog[0].implementation.family(), catalog[1].implementation.family());
    assert_eq!(catalog[1].catalog.binding_count, 11);
    let version = catalog[1].generic.unwrap().opaque_version.as_deref().unwrap();
    let mut wrong = catalog[1].clone();
    wrong.implementation = NativeImplementation::Pinned;
    assert_eq!(wrong.validate(), Err(ProfileError::SchemaMismatch));
    let mut digest = catalog[1].fingerprint.clone();
    digest.digest[0] ^= 1;
    assert!(matches!(
      select_families(&catalog, &digest, version),
      Err(ProfileError::UnknownBuild)
    ));
    assert!(matches!(
      select_families(&catalog, &catalog[1].fingerprint, "2026.10.16.0000.0000"),
      Err(ProfileError::UnknownBuild)
    ));
    for entry in catalog[1].generic.unwrap().bindings.entries {
      assert!(catalog[0].generic.unwrap().bindings.entry(entry.id).is_err());
    }
    println!("RECOVERED_33_FAMILY_BODY_DONE families=2 bindings=11 no_cross_family_fallback=true");
  }

  #[test]
  fn family_selection_requires_exact_digest_and_consistent_version() {
    let records = crate::profiles::fixtures::catalog();
    for record in records {
      let version = record.generic.unwrap().opaque_version.as_deref().unwrap();
      let selected = select_families(records, &record.fingerprint, version).unwrap();
      assert!(std::ptr::eq(selected.profile(), record));
      assert_eq!(selected.native(), COMPILED_NATIVE_FAMILY);
      assert_eq!(selected.binding(), record.artifacts.unwrap().binding_family);
      assert_eq!(selected.sheet(), record.sheet_schema.map(|sheet| sheet.family()));
      assert!(std::ptr::eq(selected.routes(), record.generic.unwrap().bindings));
      assert!(matches!(
        select_families(records, &record.fingerprint, "unknown"),
        Err(ProfileError::UnknownBuild)
      ));
      println!(
        "SELECTED_FAMILY_BODY_DONE digest={:02x?} native={:?} binding={:?} sheet={:?} route_profile={}",
        record.fingerprint.digest,
        selected.native(),
        selected.binding(),
        selected.sheet(),
        selected.routes().profile_id
      );
    }
    assert!(matches!(
      select_families(records, &crate::profiles::ffxiv_identity([99; 32]), "fixture-b"),
      Err(ProfileError::UnknownBuild)
    ));
  }

  #[test]
  fn api_and_layout_must_each_match_the_complete_compiled_family() {
    assert_eq!(COMPILED_NATIVE_FAMILY.validate_compiled(), Ok(()));
    let other = "1111111111111111111111111111111111111111111111111111111111111111";
    for family in [
      NativeFamily {
        api: NativeApiFamilyId(other),
        ..COMPILED_NATIVE_FAMILY
      },
      NativeFamily {
        layout: NativeLayoutFamilyId(other),
        ..COMPILED_NATIVE_FAMILY
      }
    ] {
      assert_eq!(family.validate_compiled(), Err(ProfileError::SchemaMismatch));
    }
  }

  #[test]
  fn unsupported_layout_record_cannot_select_the_pinned_implementation() {
    let mut profile = crate::profiles::fixtures::catalog()[0].clone();
    let artifacts = profile.artifacts.unwrap();
    profile.artifacts = Some(Box::leak(Box::new(super::super::ProfileArtifacts {
      native_family: NativeFamily {
        layout: NativeLayoutFamilyId("1111111111111111111111111111111111111111111111111111111111111111"),
        ..artifacts.native_family
      },
      binding_family: artifacts.binding_family,
      provenance: artifacts.provenance,
      catalog: artifacts.catalog,
      bindings: artifacts.bindings,
      compiled_native_source_sha256: artifacts.compiled_native_source_sha256
    })));
    assert!(matches!(
      select_families(std::slice::from_ref(&profile), &profile.fingerprint, "fixture-a"),
      Err(ProfileError::SchemaMismatch)
    ));
  }
}
