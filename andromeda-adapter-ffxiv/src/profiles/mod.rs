//! FFXIV-owned provenance and profile metadata over the generic native contract.
//!
//! Binding IDs, ABI carriers, routes, layout contracts, and exact identity
//! selection are the canonical `andromeda-native` types.  This module owns only
//! FFXIV provenance, projections, and the normalized catalog dependency.  The
//! the generated 2,831-entry `BindingProfile` and immutable reviewed build
//! catalog.

use andromeda_ffxiv_api::native::binding_metadata::PINNED_MODULE_ID;
use andromeda_ffxiv_api::native::bindings::{
  SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_ENTRY, SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_SOURCE_MEMBER
};
use andromeda_native::support::{BindingEntry, BindingError, BindingSpec, LayoutContract, Signature};
use andromeda_native::{GameId, GenericBuildFingerprint, GenericBuildProfile, TargetIdentity};
use std::sync::LazyLock;

mod reviewed;

pub use reviewed::{reviewed_production_profiles, REVIEWED_IMAGE_SHA256};

pub use andromeda_native::support::{BindingId, BindingKind, BindingRoute, CallingConvention, HiddenReturn};

pub const FFXIV_GAME_ID: &str = "game.ffxiv";
pub const FFXIV_EXE: &str = "ffxiv_dx11.exe";
pub const FFXIV_ARCHITECTURE: &str = "x86_64-windows";
pub const SOURCE_COMMIT: &str = "cbc865fb8a24b434db4437daa565e024e4285f7b";
pub const SOURCE_VERSION: &str = "2026.10.16.0000.0000";
pub const IR_SCHEMA: u16 = 2;
pub const IR_SHA256: &str = "f155531ec31eed5df5244ed9f607c857405d688276241ef6d07b2c4d8cebaf1f";
pub const SOURCE_MANIFEST_SHA256: &str = "884405af626ccfe7f9749ed6dfdcfbb042ebef28024b86306729f4e61caa5581";
pub const GENERATED_SOURCE_SHA256: &str = "cb49665956596a3a706a10ac12fee7ccea5df63fbe1f883c19ecb43c33065296";
pub const PROFILE_MANIFEST_PATH: &str = "src/profiles/profile_manifest.json";
pub const CALLABLE_BINDING_COUNT: usize = 2_831;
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

/// One immutable adapter profile.  The canonical generic profile is optional
/// only for the pinned metadata record: it is not selectable and has no route
/// or executable-session entry.  An accepted production profile must carry a
/// validated canonical `BindingProfile`.
#[derive(Clone, Debug)]
pub struct BuildProfile {
  pub generic: Option<&'static GenericBuildProfile>,
  pub fingerprint: GenericBuildFingerprint,
  pub provenance: ProfileProvenance,
  pub catalog: CatalogDependency,
  pub projection_contracts: &'static [LayoutContract],
  pub chat: Option<ChatProjection>,
  pub selectable: bool,
  pub test_only: bool
}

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

pub fn ffxiv_identity(digest: [u8; 32]) -> GenericBuildFingerprint {
  GenericBuildFingerprint {
    game_id: GameId::new(FFXIV_GAME_ID).expect("static FFXIV game ID"),
    target: TargetIdentity::new(FFXIV_EXE, FFXIV_ARCHITECTURE),
    digest
  }
}

pub static PINNED_METADATA_PROFILE: LazyLock<BuildProfile> = LazyLock::new(|| BuildProfile {
  generic: None,
  fingerprint: ffxiv_identity([0; 32]),
  provenance: PROVENANCE,
  catalog: CATALOG,
  projection_contracts: &[],
  chat: Some(canonical_chat_projection()),
  selectable: false,
  test_only: false
});

/// The reviewed production catalog is initialized once because the generic
/// profile owns a version `String`. It remains immutable after initialization.
pub static REVIEWED_PRODUCTION_PROFILES: LazyLock<&'static [BuildProfile]> =
  LazyLock::new(|| reviewed_production_profiles());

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
    if self.provenance != PROVENANCE || self.catalog != CATALOG || self.catalog.binding_count != CALLABLE_BINDING_COUNT
    {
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
        if !self.test_only && profile.opaque_version.as_deref() != Some(SOURCE_VERSION) {
          return Err(ProfileError::InvalidIdentity);
        }
        profile.bindings.validate().map_err(ProfileError::CanonicalBinding)?;
        let module_id = self.module_id()?;
        if !self.test_only && module_id != REVIEWED_LOGICAL_MODULE_ID {
          return Err(ProfileError::InvalidIdentity);
        }
      }
      None if self.selectable => return Err(ProfileError::MissingCanonicalBindings),
      None => {}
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
  static TEST_PROJECTIONS: &[LayoutContract] = &[TEST_LAYOUT];
  const A_CHAT_BYTES: [u8; 3] = [0xe8, 0x11, 0x22];
  const B_CHAT_BYTES: [u8; 3] = [0xe8, 0x33, 0x44];
  const CHAT_MASK: [u8; 3] = [1, 0, 0];

  // The generic API's GameId is intentionally constructed in the fixture
  // through the fallible runtime constructor; these constants document the
  // canonical manual specs without adding a production binding entry.
  fn fixture_profile(generic: &'static GenericBuildProfile) -> BuildProfile {
    let second = generic.fingerprint.digest == [0x22; 32];
    BuildProfile {
      generic: Some(generic),
      fingerprint: generic.fingerprint.clone(),
      provenance: PROVENANCE,
      catalog: CATALOG,
      projection_contracts: TEST_PROJECTIONS,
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
    assert_eq!(reviewed_production_profiles().len(), 1);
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
}
