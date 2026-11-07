use super::*;
use andromeda_native::support::Signature;

#[test]
fn unknown_production_digest_has_no_authorization_capability() {
  let fingerprint = profiles::ffxiv_identity([0x5a; 32]);
  assert!(matches!(
    FfxivNativeRuntime::select_reviewed(&fingerprint),
    Err(ProfileError::UnknownBuild)
  ));
}

#[test]
fn forged_production_flags_are_rejected_by_test_catalog_injection() {
  let forged = profiles::PINNED_METADATA_PROFILE.clone();
  assert!(matches!(
    ReviewedProfileCapability::test_catalog(&forged),
    Err(ProfileError::UnknownBuild)
  ));
}

#[test]
fn selected_synthetic_families_do_not_grant_production_authorization() {
  let catalog = profiles::fixtures::catalog();
  let selected = profiles::select_families(catalog, &catalog[0].fingerprint, "fixture-a").unwrap();
  assert!(matches!(
    FfxivNativeRuntime::authorize_selected(selected),
    Err(ProfileError::UnknownBuild)
  ));
}

#[test]
fn mixed_logical_modules_are_rejected_before_runtime_construction() {
  use andromeda_native::support::{
    AbiContract, BindingEntry, BindingId, BindingRoute, CallingConvention, DirectRoute, HiddenReturn, LayoutContract,
    ReceiverPlacement, TargetDomain, ValueCarrier
  };
  const ABI: AbiContract = AbiContract::new(
    CallingConvention::Win64,
    ReceiverPlacement::None,
    HiddenReturn::None,
    &[],
    ValueCarrier::Integer(32)
  );
  const LAYOUT: LayoutContract = LayoutContract::new(1, 4, 4, 4);
  const ID_A: BindingId = BindingId::new("fixture", "Fixture", "a", "() -> u32");
  const ID_B: BindingId = BindingId::new("fixture", "Fixture", "b", "() -> u32");
  const ENTRY_A: BindingEntry = BindingEntry::new(
    ID_A,
    ABI,
    LAYOUT,
    BindingRoute::Direct(DirectRoute {
      module_id: profiles::REVIEWED_LOGICAL_MODULE_ID,
      signature: Signature::new(b"MZ", b"\xff\xff"),
      domain: TargetDomain::MainExecutable
    })
  );
  const ENTRY_B: BindingEntry = BindingEntry::new(
    ID_B,
    ABI,
    LAYOUT,
    BindingRoute::Direct(DirectRoute {
      module_id: profiles::REVIEWED_LOGICAL_MODULE_ID + 1,
      signature: Signature::new(b"PE", b"\xff\xff"),
      domain: TargetDomain::MainExecutable
    })
  );
  let entries: &'static [BindingEntry] = Box::leak(Box::new([ENTRY_A, ENTRY_B]));
  let bindings = Box::leak(Box::new(andromeda_native::support::BindingProfile::new(
    0xfeed, entries
  )));
  let generic = Box::leak(Box::new(andromeda_native::GenericBuildProfile {
    fingerprint: profiles::ffxiv_identity([0x44; 32]),
    opaque_version: Some("mixed-module-fixture".to_owned()),
    bindings
  }));
  let profile = profiles::BuildProfile {
    implementation: profiles::NativeImplementation::Pinned,
    generic: Some(generic),
    fingerprint: generic.fingerprint.clone(),
    provenance: profiles::PROVENANCE,
    catalog: profiles::CATALOG,
    projection_contracts: &[],
    artifacts: None,
    execution_bindings: None,
    sheet_schema: None,
    chat: None,
    selectable: true,
    test_only: true
  };
  assert_eq!(profile.validate(), Err(ProfileError::MixedModuleRoutes));
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
mod windows_runtime_fixtures {
  use super::*;
  use andromeda_common::services::CommonServices;
  use andromeda_ffxiv_api::native::{binding_metadata, component::text::MacroDecoder};
  use andromeda_native::support::{
    Binding, BindingEntry, BindingProfile, BindingRoute, StaticIndirection, StaticRoute
  };

  const STATIC_SPEC: andromeda_native::support::BindingSpec = <binding_metadata::Binding_e061c7b55ead as Binding>::SPEC;
  fn fixture_profile(
    services: &CommonServices,
    metadata: andromeda_abi::AnModuleV1,
    version: &'static str
  ) -> (&'static profiles::BuildProfile, u64) {
    // Static wrappers now discover instruction anchors in .text, not the DOS
    // header. Keep two independently fingerprinted, retained system modules.
    let mut headers = [0u8; 4096];
    assert_eq!(
      unsafe { services.read(metadata.base, headers.as_mut_ptr(), 4096) },
      (0, 4096)
    );
    let nt = u32::from_le_bytes(headers[60..64].try_into().unwrap()) as usize;
    let count = u16::from_le_bytes(headers[nt + 6..nt + 8].try_into().unwrap()) as usize;
    let optional = u16::from_le_bytes(headers[nt + 20..nt + 22].try_into().unwrap()) as usize;
    let table = nt + 24 + optional;
    let text = headers[table..table + count * 40]
      .chunks_exact(40)
      .find(|section| &section[..8] == b".text\0\0\0")
      .expect("fixture module .text");
    let anchor = metadata.base + u32::from_le_bytes(text[12..16].try_into().unwrap()) as u64;
    let mut pattern = [0u8; 64];
    let (status, actual) = unsafe { services.read(anchor, pattern.as_mut_ptr(), pattern.len() as u64) };
    assert_eq!((status, actual), (0, pattern.len() as u64));
    let pattern: &'static [u8] = Box::leak(Box::new(pattern));
    let mask: &'static [u8] = Box::leak(Box::new([1u8; 64]));
    let entry = BindingEntry::new(
      STATIC_SPEC.id,
      STATIC_SPEC.abi,
      STATIC_SPEC.layout,
      BindingRoute::Static(StaticRoute {
        module_id: profiles::REVIEWED_LOGICAL_MODULE_ID,
        signature: Signature::new(pattern, mask),
        indirection: StaticIndirection::Address,
        length: 2
      })
    );
    let entries: &'static [BindingEntry] = Box::leak(Box::new([entry]));
    let profile_id = if version == "fixture-a" { 0xA11C_E001 } else { 0xB22C_E002 };
    let bindings: &'static BindingProfile = Box::leak(Box::new(BindingProfile::new(profile_id, entries)));
    let generic = Box::leak(Box::new(andromeda_native::GenericBuildProfile {
      fingerprint: profiles::ffxiv_identity(metadata.sha256),
      opaque_version: Some(version.to_owned()),
      bindings
    }));
    let profile = Box::leak(Box::new(profiles::BuildProfile {
      implementation: profiles::NativeImplementation::Pinned,
      generic: Some(generic),
      fingerprint: generic.fingerprint.clone(),
      provenance: profiles::PROVENANCE,
      catalog: profiles::CATALOG,
      projection_contracts: &[],
      artifacts: None,
      execution_bindings: None,
      sheet_schema: None,
      chat: None,
      selectable: true,
      test_only: true
    }));
    (profile, anchor)
  }

  #[test]
  fn two_exact_fixture_fingerprints_construct_and_call_static_wrapper() {
    let services = CommonServices::new();
    let (metadata_a, module_a) = services
      .open_module_retained(801, "kernel32.dll")
      .expect("kernel module");
    let (metadata_b, module_b) = services.open_module_retained(802, "ntdll.dll").expect("ntdll module");
    let (profile_a, anchor_a) = fixture_profile(&services, metadata_a, "fixture-a");
    let (profile_b, anchor_b) = fixture_profile(&services, metadata_b, "fixture-b");
    assert_ne!(profile_a.fingerprint, profile_b.fingerprint);
    assert_ne!(
      profile_a.generic.unwrap().bindings.profile_id,
      profile_b.generic.unwrap().bindings.profile_id
    );

    let runtime_a = FfxivNativeRuntime::new(
      services.clone(),
      801,
      module_a,
      &profile_a.fingerprint,
      ReviewedProfileCapability::test_catalog(profile_a).unwrap()
    )
    .unwrap();
    let runtime_b = FfxivNativeRuntime::new(
      services.clone(),
      802,
      module_b,
      &profile_b.fingerprint,
      ReviewedProfileCapability::test_catalog(profile_b).unwrap()
    )
    .unwrap();

    let context_a = runtime_a.context().unwrap();
    let context_b = runtime_b.context().unwrap();
    let data_a = unsafe { MacroDecoder::get_macro_time_e061c7b55e(&context_a) }
      .unwrap()
      .unwrap();
    let data_b = unsafe { MacroDecoder::get_macro_time_e061c7b55e(&context_b) }
      .unwrap()
      .unwrap();
    assert_eq!(data_a.address(), anchor_a);
    assert_eq!(data_b.address(), anchor_b);
    assert_ne!(runtime_a.module().handle(), profiles::REVIEWED_LOGICAL_MODULE_ID);
    assert_ne!(runtime_b.module().handle(), profiles::REVIEWED_LOGICAL_MODULE_ID);
  }

  #[test]
  fn revocation_and_deactivate_are_nonblocking_with_an_admitted_owner() {
    let services = CommonServices::new();
    let (metadata, module) = services
      .open_module_retained(803, "kernel32.dll")
      .expect("kernel module");
    let (profile, anchor) = fixture_profile(&services, metadata, "retention-fixture");
    let runtime = FfxivNativeRuntime::new(
      services.clone(),
      803,
      module,
      &profile.fingerprint,
      ReviewedProfileCapability::test_catalog(profile).unwrap()
    )
    .unwrap();
    let prepared = runtime
      .prepare_data::<binding_metadata::Binding_e061c7b55ead>()
      .unwrap();
    assert_eq!(runtime.provider().admission().active(), 1);
    services.revoke_session(803);
    assert_eq!(runtime.deactivate(), TeardownResult::FailedResident);
    drop(runtime);
    assert_eq!(prepared.data().address(), anchor);
    drop(prepared);
  }
}
