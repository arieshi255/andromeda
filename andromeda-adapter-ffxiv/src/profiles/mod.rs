//! FFXIV-owned provenance and profile metadata over the generic native contract.
//!
//! Binding IDs, ABI carriers, routes, layout contracts, and exact identity
//! selection are the canonical `andromeda-native` types.  This module owns only
//! FFXIV profile contracts and immutable reviewed build catalog. Executable
//! versions live in build records; compiled source/schema identities are separate.

use andromeda_ffxiv_api::native::binding_metadata::PINNED_MODULE_ID;
use andromeda_ffxiv_api::native::bindings::{
  SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_ENTRY, SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_SOURCE_MEMBER
};
use andromeda_native::support::{BindingEntry, BindingError, BindingProfile, BindingSpec, LayoutContract, Signature};
use andromeda_native::{GameId, GenericBuildFingerprint, GenericBuildProfile, TargetIdentity};
use std::sync::LazyLock;

pub(crate) mod compiled;
mod families;
pub(crate) mod recovered33;
pub use families::{
  BindingFamilyId, COMPILED_NATIVE_FAMILY, NativeFamily, NativeImplementation, SelectedFamilies, SheetSchemaFamilyId,
  select_families
};
mod reviewed;
pub(crate) mod sheets;

#[cfg(test)]
pub(crate) mod fixtures;

pub use reviewed::{REVIEWED_IMAGE_SHA256, reviewed_production_profiles};
// Compatibility names describe the original compiled source, never the active
// executable. Runtime selection uses each reviewed build's opaque version.
pub use compiled::{
  CALLABLE_BINDING_COUNT, CATALOG, GENERATED_SOURCE_SHA256, IR_SCHEMA, IR_SHA256, PROFILE_MANIFEST_PATH, PROVENANCE,
  SOURCE_COMMIT, SOURCE_MANIFEST_SHA256, SOURCE_VERSION
};
pub use reviewed::REVIEWED_SHEET_SCHEMA;

pub use andromeda_native::support::{BindingId, BindingKind, BindingRoute, CallingConvention, HiddenReturn};

pub const FFXIV_GAME_ID: &str = "game.ffxiv";
pub const FFXIV_EXE: &str = "ffxiv_dx11.exe";
pub const FFXIV_ARCHITECTURE: &str = "x86_64-windows";
/// Stable logical module identity used by every generated FFXIV route.
///
/// This is deliberately not an OS loader handle.  Handles are process-local
/// leases and can change between loads; route identity is a reviewed catalog
/// value and must remain stable across those loads.
pub const REVIEWED_LOGICAL_MODULE_ID: u64 = PINNED_MODULE_ID;

#[derive(Clone, Copy, Debug)]
pub struct ChatProjection {
  pub signature: Signature<'static>,
  pub source_member: &'static str
}

/// Provenance is adapter metadata, not a second identity or ABI model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProfileProvenance {
  pub source_commit: &'static str,
  pub source_version: &'static str,
  pub ir_schema: u16,
  pub ir_sha256: &'static str,
  pub source_manifest_sha256: &'static str,
  pub generated_source_sha256: &'static str,
  pub profile_manifest_sha256: &'static str
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CatalogDependency {
  pub path: &'static str,
  pub binding_count: usize,
  pub direct_count: usize,
  pub virtual_count: usize,
  pub static_count: usize,
  pub sha256: &'static str
}

/// The generated sheet reader is a separately reviewed compatibility surface.
///
/// This identity is intentionally not derived from the executable version or
/// native binding profile.  Several executable profiles may opt into this
/// exact compiled reader, while a profile with a different schema must leave
/// the sheet surface unavailable until a matching reader is compiled and
/// reviewed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SheetSchemaCompatibility {
  pub schema_input_manifest_sha256: &'static str,
  pub marker_revision: &'static str,
  pub api_major: u16,
  pub api_minor: u16
}

impl SheetSchemaCompatibility {
  pub fn family(self) -> SheetSchemaFamilyId {
    SheetSchemaFamilyId(self.schema_input_manifest_sha256)
  }

  /// Compiled reader identity excludes the installation's per-build marker.
  pub fn uses_compiled_reader(self) -> bool {
    sheets::SheetImplementation::select(self.schema_input_manifest_sha256).is_some() &&
      self.api_major == sheets::API_MAJOR &&
      self.api_minor == sheets::API_MINOR
  }
}

/// Immutable promotion evidence paired with one actual canonical route table.
/// These facts are reviewed against source/artifact hashes before catalog entry;
/// structural validation alone never grants production authorization.
#[derive(Debug)]
pub struct ProfileArtifacts {
  pub native_family: NativeFamily,
  pub binding_family: BindingFamilyId,
  pub provenance: ProfileProvenance,
  pub catalog: CatalogDependency,
  pub bindings: &'static BindingProfile,
  /// Explicit compatibility with compiled field projections, independent of the
  /// candidate's source commit/IR. A different compiled family is unsupported.
  pub compiled_native_source_sha256: &'static str
}

/// One immutable adapter profile.  The canonical generic profile is optional
/// only for the pinned metadata record: it is not selectable and has no route
/// or executable-session entry.  An accepted production profile must carry a
/// validated canonical `BindingProfile`.
#[derive(Clone, Debug)]
pub struct BuildProfile {
  /// Compiled consumer plus executable-owned projection parameters.
  pub implementation: NativeImplementation,
  pub artifacts: Option<&'static ProfileArtifacts>,
  pub generic: Option<&'static GenericBuildProfile>,
  pub fingerprint: GenericBuildFingerprint,
  pub provenance: ProfileProvenance,
  pub catalog: CatalogDependency,
  pub projection_contracts: &'static [LayoutContract],
  /// Complete callable table for this profile, including adapter-owned
  /// supplements.  `None` means the canonical generated table is sufficient.
  pub execution_bindings: Option<&'static BindingProfile>,
  pub sheet_schema: Option<SheetSchemaCompatibility>,
  pub chat: Option<ChatProjection>,
  pub selectable: bool,
  pub test_only: bool
}

pub fn ffxiv_identity(digest: [u8; 32]) -> GenericBuildFingerprint {
  GenericBuildFingerprint {
    game_id: GameId::new(FFXIV_GAME_ID).expect("static FFXIV game ID"),
    target: TargetIdentity::new(FFXIV_EXE, FFXIV_ARCHITECTURE),
    digest
  }
}

pub static PINNED_METADATA_PROFILE: LazyLock<BuildProfile> = LazyLock::new(|| BuildProfile {
  implementation: NativeImplementation::Pinned,
  artifacts: None,
  generic: None,
  fingerprint: ffxiv_identity([0; 32]),
  provenance: PROVENANCE,
  catalog: CATALOG,
  projection_contracts: &[],
  execution_bindings: None,
  sheet_schema: None,
  chat: Some(canonical_chat_projection()),
  selectable: false,
  test_only: false
});

/// The reviewed production catalog is initialized once because the generic
/// profile owns a version `String`. It remains immutable after initialization.
pub static REVIEWED_PRODUCTION_PROFILES: LazyLock<&'static [BuildProfile]> =
  LazyLock::new(|| reviewed_production_profiles());

/// Test membership by identity, not by a mutable collection of flags.  The
/// caller may use this only for data-surface authorization; native selection
/// remains exact fingerprint selection followed by runtime identity checks.
pub fn is_reviewed_production_profile(profile: &BuildProfile) -> bool {
  REVIEWED_PRODUCTION_PROFILES
    .iter()
    .any(|candidate| std::ptr::eq(candidate, profile))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProfileError {
  InvalidProvenance,
  InvalidIdentity,
  MissingCanonicalBindings,
  CanonicalBinding(BindingError),
  MixedModuleRoutes,
  ContractMismatch,
  SchemaMismatch,
  DigestRequired,
  UnknownBuild,
  AmbiguousBuild
}

impl BuildProfile {
  /// Return the one logical module selected by this profile.  A profile with
  /// routes from multiple logical modules is never executable: the context
  /// cannot safely make a mixed-module admission decision.
  pub fn module_id(&self) -> Result<u64, ProfileError> {
    let generic = self.generic.ok_or(ProfileError::MissingCanonicalBindings)?;
    let mut module_id = None;
    for entry in generic.bindings.entries {
      let route_module = entry.route.module_id();
      if route_module == 0 {
        return Err(ProfileError::InvalidIdentity);
      }
      if let Some(expected) = module_id {
        if expected != route_module {
          return Err(ProfileError::MixedModuleRoutes);
        }
      } else {
        module_id = Some(route_module);
      }
    }
    module_id.ok_or(ProfileError::MissingCanonicalBindings)
  }

  pub fn validate(&self) -> Result<(), ProfileError> {
    self.implementation.validate()?;
    // Provenance is validated per record.  Only the generator/source contract
    // is shared; source_version and manifest identity belong to this profile.
    // Do not compare the whole record with the original singleton constants.
    if !valid_hex(self.provenance.source_commit, 40) ||
      self.provenance.ir_schema != IR_SCHEMA ||
      !valid_hex(self.provenance.ir_sha256, 64) ||
      !valid_hex(self.provenance.source_manifest_sha256, 64) ||
      !valid_hex(self.provenance.generated_source_sha256, 64) ||
      self.provenance.source_version.is_empty() ||
      !valid_hex(self.provenance.profile_manifest_sha256, 64) ||
      self.catalog.path.is_empty() ||
      self.catalog.sha256 != self.provenance.profile_manifest_sha256 ||
      self.catalog.binding_count == 0 ||
      self
        .catalog
        .direct_count
        .checked_add(self.catalog.virtual_count)
        .and_then(|count| count.checked_add(self.catalog.static_count)) !=
        Some(self.catalog.binding_count)
    {
      return Err(ProfileError::InvalidProvenance);
    }
    if let Some(artifacts) = self.artifacts {
      artifacts.native_family.validate_compiled()?;
      if self.implementation.family() != artifacts.native_family {
        return Err(ProfileError::SchemaMismatch);
      }
      if artifacts.binding_family.manifest_sha256 != self.catalog.sha256 ||
        artifacts.binding_family.profile_id != artifacts.bindings.profile_id
      {
        return Err(ProfileError::InvalidProvenance);
      }
      if artifacts.provenance != self.provenance || artifacts.catalog != self.catalog {
        return Err(ProfileError::InvalidProvenance);
      }
      if artifacts.compiled_native_source_sha256 != artifacts.native_family.layout.0 {
        return Err(ProfileError::SchemaMismatch);
      }
      if self
        .generic
        .is_none_or(|generic| !std::ptr::eq(artifacts.bindings, generic.bindings))
      {
        return Err(ProfileError::InvalidProvenance);
      }
    } else if self.implementation != NativeImplementation::Pinned || (self.selectable && !self.test_only) {
      return Err(ProfileError::InvalidProvenance);
    }
    if self.fingerprint.game_id.as_str() != FFXIV_GAME_ID ||
      (!self.test_only && !self.fingerprint.target.module.eq_ignore_ascii_case(FFXIV_EXE)) ||
      (!self.test_only && self.fingerprint.target.architecture != FFXIV_ARCHITECTURE) ||
      self.fingerprint.target.module.is_empty() ||
      self.fingerprint.target.architecture.is_empty()
    {
      return Err(ProfileError::InvalidIdentity);
    }
    if self.selectable && self.fingerprint.digest == [0; 32] {
      return Err(ProfileError::DigestRequired);
    }
    match self.generic {
      Some(profile) => {
        if profile.fingerprint != self.fingerprint {
          return Err(ProfileError::InvalidIdentity);
        }
        if !self.test_only && profile.opaque_version.as_deref().is_none_or(str::is_empty) {
          return Err(ProfileError::InvalidIdentity);
        }
        profile.bindings.validate().map_err(ProfileError::CanonicalBinding)?;
        let module_id = self.module_id()?;
        if !self.test_only && module_id != REVIEWED_LOGICAL_MODULE_ID {
          return Err(ProfileError::InvalidIdentity);
        }
        if !self.test_only && self.catalog.binding_count != profile.bindings.entries.len() {
          return Err(ProfileError::InvalidProvenance);
        }
        if let Some(execution) = self.execution_bindings {
          execution.validate().map_err(ProfileError::CanonicalBinding)?;
          if execution.profile_id != profile.bindings.profile_id {
            return Err(ProfileError::InvalidIdentity);
          }
          // A supplement may add entries, never replace/omit the canonical
          // manifest's route, ABI or layout under the same binding identity.
          for canonical in profile.bindings.entries {
            if execution.entry(canonical.id).ok() != Some(canonical) {
              return Err(ProfileError::ContractMismatch);
            }
          }
          if execution
            .entries
            .iter()
            .any(|entry| entry.route.module_id() != module_id)
          {
            return Err(ProfileError::MixedModuleRoutes);
          }
        }
      }
      None if self.selectable => return Err(ProfileError::MissingCanonicalBindings),
      None => {}
    }
    if let Some(sheet) = self.sheet_schema {
      if sheet.schema_input_manifest_sha256.is_empty() || sheet.marker_revision.is_empty() || sheet.api_major == 0 {
        return Err(ProfileError::SchemaMismatch);
      }
    }
    for layout in self.projection_contracts {
      if layout.schema_id == 0 || layout.pointee_size == 0 || layout.pointee_align == 0 || layout.stride == 0 {
        return Err(ProfileError::SchemaMismatch);
      }
      if layout.fields.iter().any(|field| {
        field.width == 0 ||
          field.alignment == 0 ||
          field.stride == 0 ||
          field
            .offset
            .checked_add(field.width)
            .is_none_or(|end| end > layout.pointee_size)
      }) {
        return Err(ProfileError::ContractMismatch);
      }
    }
    if let Some(chat) = self.chat {
      if chat.signature.bytes().is_empty() ||
        chat.signature.bytes().len() != chat.signature.mask().len() ||
        chat.source_member.is_empty()
      {
        return Err(ProfileError::ContractMismatch);
      }
    }
    Ok(())
  }
}

fn valid_hex(value: &str, len: usize) -> bool {
  value.len() == len && value.bytes().all(|byte| byte.is_ascii_hexdigit()) && value.bytes().any(|byte| byte != b'0')
}

/// Exact selection delegates identity shape to the generic canonical types and
/// validates canonical binding entries before a profile can be returned.
pub fn select_profile<'a>(
  profiles: &'a [BuildProfile],
  fingerprint: &GenericBuildFingerprint
) -> Result<&'a BuildProfile, ProfileError> {
  let mut selected = None;
  for profile in profiles {
    profile.validate()?;
    if !profile.selectable || profile.fingerprint != *fingerprint {
      continue;
    }
    if selected.is_some() {
      return Err(ProfileError::AmbiguousBuild);
    }
    selected = Some(profile);
  }
  selected.ok_or(ProfileError::UnknownBuild)
}

pub fn validate_entry_against_spec(entry: &BindingEntry, spec: &BindingSpec) -> Result<(), ProfileError> {
  if entry.compatible_with(spec) {
    Ok(())
  } else {
    Err(ProfileError::ContractMismatch)
  }
}

pub fn canonical_chat_projection() -> ChatProjection {
  let signature = match SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_ENTRY.route {
    BindingRoute::Direct(route) => route.signature,
    BindingRoute::Static(route) => route.signature,
    BindingRoute::Virtual(_) => panic!("canonical chat binding has no signature route")
  };
  ChatProjection {
    signature,
    source_member: SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_SOURCE_MEMBER
  }
}
#[cfg(test)]
mod tests {
  use super::*;
  use andromeda_native::support::{
    AbiContract, DirectRoute, ReceiverPlacement, Signature, StaticIndirection, StaticRoute, TargetDomain, ValueCarrier,
    VirtualRoute
  };

  const TEST_ABI: AbiContract = AbiContract::new(
    CallingConvention::Win64,
    ReceiverPlacement::FirstArgument,
    HiddenReturn::None,
    &[ValueCarrier::Integer(32)],
    ValueCarrier::Integer(32)
  );
  const TEST_LAYOUT: LayoutContract = LayoutContract::new(1, 32, 8, 32);
  const DIRECT_ID: BindingId = BindingId::new("fixture", "Player", "direct", "(u32) -> u32");
  const VIRTUAL_ID: BindingId = BindingId::new("fixture", "Player", "virtual", "() -> u32");
  const STATIC_ID: BindingId = BindingId::new("fixture", "Player", "static", "() -> u32");

  const fn direct_entry(signature: &'static [u8]) -> BindingEntry {
    BindingEntry::new(
      DIRECT_ID,
      TEST_ABI,
      TEST_LAYOUT,
      BindingRoute::Direct(DirectRoute {
        module_id: 1,
        signature: Signature::new(signature, &[0xff, 0xff, 0xff]),
        domain: TargetDomain::MainExecutable
      })
    )
  }

  const fn virtual_entry(slot: u32) -> BindingEntry {
    BindingEntry::new(
      VIRTUAL_ID,
      AbiContract::new(
        CallingConvention::Win64,
        ReceiverPlacement::FirstArgument,
        HiddenReturn::None,
        &[],
        ValueCarrier::Integer(32)
      ),
      TEST_LAYOUT,
      BindingRoute::Virtual(VirtualRoute {
        module_id: 1,
        slot,
        receiver_adjustment: 0,
        domain: TargetDomain::MainExecutable
      })
    )
  }

  const fn static_entry(indirection: StaticIndirection) -> BindingEntry {
    BindingEntry::new(
      STATIC_ID,
      AbiContract::new(
        CallingConvention::Win64,
        ReceiverPlacement::None,
        HiddenReturn::None,
        &[],
        ValueCarrier::Pointer
      ),
      TEST_LAYOUT,
      BindingRoute::Static(StaticRoute {
        module_id: 1,
        signature: Signature::new(&[0x48, 0x8b, 0x00], &[0xff, 0xff, 0x00]),
        indirection,
        length: 8
      })
    )
  }

  static A_ENTRIES: &[BindingEntry] = &[
    direct_entry(&[0x90, 0x11, 0x01]),
    virtual_entry(7),
    static_entry(StaticIndirection::Pointer)
  ];
  static B_ENTRIES: &[BindingEntry] = &[
    direct_entry(&[0x90, 0x22, 0x02]),
    virtual_entry(19),
    static_entry(StaticIndirection::Address)
  ];
  use andromeda_native::support::BindingProfile;

  static A_BINDINGS: BindingProfile = BindingProfile::new(1, A_ENTRIES);
  static B_BINDINGS: BindingProfile = BindingProfile::new(2, B_ENTRIES);
  static A_GENERIC: LazyLock<GenericBuildProfile> = LazyLock::new(|| GenericBuildProfile {
    fingerprint: GenericBuildFingerprint {
      game_id: GameId::new("game.ffxiv").unwrap(),
      target: TargetIdentity::new("fixture.exe", "x86_64-windows"),
      digest: [0x11; 32]
    },
    opaque_version: Some("fixture-a".to_owned()),
    bindings: &A_BINDINGS
  });
  static B_GENERIC: LazyLock<GenericBuildProfile> = LazyLock::new(|| GenericBuildProfile {
    fingerprint: GenericBuildFingerprint {
      game_id: GameId::new("game.ffxiv").unwrap(),
      target: TargetIdentity::new("fixture.exe", "x86_64-windows"),
      digest: [0x22; 32]
    },
    opaque_version: Some("fixture-b".to_owned()),
    bindings: &B_BINDINGS
  });
  static DUPLICATE_GENERIC: LazyLock<GenericBuildProfile> = LazyLock::new(|| GenericBuildProfile {
    fingerprint: GenericBuildFingerprint {
      game_id: GameId::new("game.ffxiv").unwrap(),
      target: TargetIdentity::new("fixture.exe", "x86_64-windows"),
      digest: [0x11; 32]
    },
    opaque_version: Some("fixture-duplicate".to_owned()),
    bindings: &B_BINDINGS
  });
  static TEST_PROJECTIONS: &[LayoutContract] = &[TEST_LAYOUT];
  const A_CHAT_BYTES: [u8; 3] = [0xe8, 0x11, 0x22];
  const B_CHAT_BYTES: [u8; 3] = [0xe8, 0x33, 0x44];
  const CHAT_MASK: [u8; 3] = [1, 0, 0];

  // The generic API's GameId is intentionally constructed in the fixture
  // through the fallible runtime constructor; these constants document the
  // canonical manual specs without adding a production binding entry.
  fn fixture_profile(generic: &'static GenericBuildProfile) -> BuildProfile {
    let second = generic.fingerprint.digest == [0x22; 32];
    let provenance = ProfileProvenance {
      source_version: if second { "fixture-b" } else { "fixture-a" },
      ..PROVENANCE
    };
    BuildProfile {
      implementation: NativeImplementation::Pinned,
      artifacts: None,
      generic: Some(generic),
      fingerprint: generic.fingerprint.clone(),
      provenance,
      catalog: CATALOG,
      projection_contracts: TEST_PROJECTIONS,
      execution_bindings: None,
      sheet_schema: None,
      chat: Some(ChatProjection {
        signature: Signature::new(if second { &B_CHAT_BYTES } else { &A_CHAT_BYTES }, &CHAT_MASK),
        source_member: "fixture.chat"
      }),
      selectable: true,
      test_only: true
    }
  }

  #[test]
  fn production_catalog_is_reviewed_and_metadata_is_not_selectable() {
    assert_eq!(reviewed_production_profiles().len(), 2);
    assert!(!PINNED_METADATA_PROFILE.selectable);
    assert!(PINNED_METADATA_PROFILE.validate().is_ok());
  }

  #[test]
  fn reviewed_identity_uses_complete_canonical_profile() {
    let profile = &reviewed_production_profiles()[0];
    let generic = profile.generic.expect("reviewed generic profile");
    assert_eq!(profile.fingerprint, ffxiv_identity(REVIEWED_IMAGE_SHA256));
    assert_eq!(generic.opaque_version.as_deref(), Some(SOURCE_VERSION));
    assert!(std::ptr::eq(
      generic.bindings,
      &andromeda_ffxiv_api::native::bindings::PINNED_BINDING_PROFILE
    ));
    assert!(!profile.test_only);
    assert!(profile.selectable);
    assert_eq!(generic.bindings.entries.len(), CALLABLE_BINDING_COUNT);
    let mut direct = 0;
    let mut virtual_count = 0;
    let mut static_count = 0;
    for entry in generic.bindings.entries {
      match entry.route {
        BindingRoute::Direct(_) => direct += 1,
        BindingRoute::Virtual(_) => virtual_count += 1,
        BindingRoute::Static(_) => static_count += 1
      }
    }
    assert_eq!((direct, virtual_count, static_count), (1_808, 906, 117));
    assert!(profile.validate().is_ok());
    assert!(profile.chat.is_some());
  }

  #[test]
  fn reviewed_selection_rejects_identity_mutations() {
    let fingerprint = ffxiv_identity(REVIEWED_IMAGE_SHA256);
    assert!(select_profile(reviewed_production_profiles(), &fingerprint).is_ok());
    let mut digest = REVIEWED_IMAGE_SHA256;
    digest[0] ^= 1;
    assert!(matches!(
      select_profile(reviewed_production_profiles(), &ffxiv_identity(digest)),
      Err(ProfileError::UnknownBuild)
    ));
    assert!(matches!(
      select_profile(
        reviewed_production_profiles(),
        &GenericBuildFingerprint {
          target: TargetIdentity::new("other.exe", FFXIV_ARCHITECTURE),
          ..fingerprint.clone()
        }
      ),
      Err(ProfileError::UnknownBuild)
    ));
    assert!(matches!(
      select_profile(
        reviewed_production_profiles(),
        &GenericBuildFingerprint {
          target: TargetIdentity::new(FFXIV_EXE, "x86-windows"),
          ..fingerprint
        }
      ),
      Err(ProfileError::UnknownBuild)
    ));
  }

  #[test]
  fn canonical_fixture_profiles_select_exact_identity_and_routes_differ() {
    let profiles = [fixture_profile(&A_GENERIC), fixture_profile(&B_GENERIC)];
    let selected = select_profile(&profiles, &B_GENERIC.fingerprint).unwrap();
    assert_eq!(selected.fingerprint.digest, [0x22; 32]);
    let (BindingRoute::Direct(a), BindingRoute::Direct(b)) = (A_ENTRIES[0].route, B_ENTRIES[0].route) else {
      panic!("fixture direct routes")
    };
    assert_ne!(a.signature.bytes(), b.signature.bytes());
    let (BindingRoute::Virtual(a), BindingRoute::Virtual(b)) = (A_ENTRIES[1].route, B_ENTRIES[1].route) else {
      panic!("fixture virtual routes")
    };
    assert_ne!(a.slot, b.slot);
    assert!(matches!(
      A_ENTRIES[2].route,
      BindingRoute::Static(StaticRoute {
        indirection: StaticIndirection::Pointer,
        ..
      })
    ));
    assert!(matches!(
      B_ENTRIES[2].route,
      BindingRoute::Static(StaticRoute {
        indirection: StaticIndirection::Address,
        ..
      })
    ));
    assert!(matches!(
      select_profile(&profiles, &ffxiv_identity([0x33; 32])),
      Err(ProfileError::UnknownBuild)
    ));
  }

  #[test]
  fn per_profile_provenance_is_not_a_singleton_and_malformed_records_fail_closed() {
    let profiles = [fixture_profile(&A_GENERIC), fixture_profile(&B_GENERIC)];
    assert_ne!(
      profiles[0].provenance.source_version,
      profiles[1].provenance.source_version
    );
    assert!(profiles[0].validate().is_ok());
    assert!(profiles[1].validate().is_ok());

    let mut malformed = profiles[1].clone();
    malformed.provenance.source_commit = "not-reviewed";
    assert_eq!(malformed.validate(), Err(ProfileError::InvalidProvenance));
    malformed = profiles[1].clone();
    malformed.catalog.sha256 = "different-manifest";
    assert_eq!(malformed.validate(), Err(ProfileError::InvalidProvenance));
  }

  #[test]
  fn duplicate_exact_identity_is_ambiguous_even_with_distinct_binding_profiles() {
    let mut duplicate = fixture_profile(&A_GENERIC);
    duplicate.generic = Some(&DUPLICATE_GENERIC);
    duplicate.fingerprint = A_GENERIC.fingerprint.clone();
    let catalog = [fixture_profile(&A_GENERIC), duplicate];
    assert!(matches!(
      select_profile(&catalog, &A_GENERIC.fingerprint),
      Err(ProfileError::AmbiguousBuild)
    ));
  }

  #[test]
  fn canonical_binding_abi_and_schema_breaks_fail_before_invocation() {
    let broken = BindingSpec::new(
      DIRECT_ID,
      BindingKind::Direct,
      AbiContract::new(
        CallingConvention::Win64,
        ReceiverPlacement::None,
        HiddenReturn::None,
        &[ValueCarrier::Integer(64)],
        ValueCarrier::Integer(32)
      ),
      TEST_LAYOUT
    );
    assert_eq!(
      validate_entry_against_spec(&A_ENTRIES[0], &broken),
      Err(ProfileError::ContractMismatch)
    );
    let wrong_schema = BindingSpec::new(
      DIRECT_ID,
      BindingKind::Direct,
      TEST_ABI,
      LayoutContract::new(9, 32, 8, 32)
    );
    assert_eq!(
      validate_entry_against_spec(&A_ENTRIES[0], &wrong_schema),
      Err(ProfileError::ContractMismatch)
    );
  }

  #[test]
  fn duplicate_identity_is_ambiguous_and_empty_catalog_is_unknown() {
    let profile = fixture_profile(&A_GENERIC);
    assert!(matches!(
      select_profile(&[profile.clone(), profile], &A_GENERIC.fingerprint),
      Err(ProfileError::AmbiguousBuild)
    ));
    assert!(matches!(
      select_profile(&[], &A_GENERIC.fingerprint),
      Err(ProfileError::UnknownBuild)
    ));
  }

  #[test]
  fn supplements_extend_but_never_override_canonical_bindings() {
    fn with_execution(entries: Vec<BindingEntry>, id: u64) -> BuildProfile {
      let mut profile = fixture_profile(&A_GENERIC);
      profile.execution_bindings = Some(Box::leak(Box::new(BindingProfile::new(
        id,
        Box::leak(entries.into_boxed_slice())
      ))));
      profile
    }
    let mut extended = A_ENTRIES.to_vec();
    let mut extra = A_ENTRIES[0];
    extra.id = BindingId::new("fixture", "Supplement", "extra", "(u32) -> u32");
    extended.push(extra);
    assert!(with_execution(extended, A_BINDINGS.profile_id).validate().is_ok());
    assert_eq!(
      with_execution(A_ENTRIES[1..].to_vec(), A_BINDINGS.profile_id).validate(),
      Err(ProfileError::ContractMismatch)
    );
    for replacement in [
      B_ENTRIES[0],
      BindingEntry {
        abi: B_ENTRIES[1].abi,
        ..A_ENTRIES[0]
      },
      BindingEntry {
        layout: LayoutContract::new(9, 32, 8, 32),
        ..A_ENTRIES[0]
      }
    ] {
      let mut entries = A_ENTRIES.to_vec();
      entries[0] = replacement;
      assert_eq!(
        with_execution(entries, A_BINDINGS.profile_id).validate(),
        Err(ProfileError::ContractMismatch)
      );
    }
    assert_eq!(
      with_execution(A_ENTRIES.to_vec(), 999).validate(),
      Err(ProfileError::InvalidIdentity)
    );
    let mut entries = A_ENTRIES.to_vec();
    let BindingRoute::Direct(mut route) = extra.route else {
      unreachable!()
    };
    route.module_id = 999;
    extra.route = BindingRoute::Direct(route);
    entries.push(extra);
    assert_eq!(
      with_execution(entries, A_BINDINGS.profile_id).validate(),
      Err(ProfileError::MixedModuleRoutes)
    );
    assert!(reviewed_production_profiles()[0].validate().is_ok());
  }
}
