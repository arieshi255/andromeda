//! Factory publication checks for the generated FFXIV native table.

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
mod windows {
  use super::super::factory_runtime_tests::{NoopSession, NoopUi};
  use crate::game_api::factory_with_test_catalog;
  use crate::profiles::{self, BuildProfile};
  use andromeda_abi::native::{AnNativeApiV1, AnNativeBindingId, AnNativeBindingInfoV1, AnNativeContext, AnNativeHash};
  use andromeda_common::adapters::{AdapterServices, ProbeResult, ProcessObservation, SessionAccess};
  use andromeda_common::services::CommonServices;
  use std::ffi::c_void;
  use std::mem::size_of;
  use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering}
  };

  struct ToggleSession {
    revoked: AtomicBool
  }

  impl SessionAccess for ToggleSession {
    fn validate(&self, _: *mut c_void) -> Result<u64, andromeda_abi::AnStatus> {
      if self.revoked.load(Ordering::Acquire) {
        Err(andromeda_abi::AN_STATUS_REVOKED)
      } else {
        Ok(1)
      }
    }
  }

  fn fixture_adapter_with_session(
    sessions: Arc<dyn SessionAccess>
  ) -> (Arc<dyn andromeda_common::adapters::ActiveAdapter>, [u8; 32]) {
    let services = CommonServices::new();
    let (metadata, _) = services.open_module_retained(0xfeed, "").expect("current module");
    let generic = Box::leak(Box::new(andromeda_native::GenericBuildProfile {
      fingerprint: profiles::ffxiv_identity(metadata.sha256),
      opaque_version: Some(String::from("publication-fixture")),
      bindings: &andromeda_ffxiv_api::native::bindings::PINNED_BINDING_PROFILE
    }));
    let profile: &'static BuildProfile = Box::leak(Box::new(BuildProfile {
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
    let catalog: &'static [BuildProfile] = Box::leak(Box::new([profile.clone()]));
    let locator = Arc::new(|services: &CommonServices, session: u64| services.open_module_retained(session, ""));
    let factory = factory_with_test_catalog(catalog, Some(locator));
    let adapter_services = AdapterServices::new(services, sessions, Arc::new(NoopUi));
    let observation = ProcessObservation {
      executable_name: String::from("ffxiv_dx11.exe"),
      architecture: String::from("amd64"),
      fingerprint: None,
      version_hint: None
    };
    let ProbeResult::Verified(adapter) = factory.prepare_with_version_reader(&observation, &adapter_services, || {
      Some("publication-fixture".to_owned())
    }) else {
      panic!("publication fixture must compose through the real factory")
    };
    (adapter, generic.fingerprint.digest)
  }

  fn fixture_adapter() -> (Arc<dyn andromeda_common::adapters::ActiveAdapter>, [u8; 32]) {
    fixture_adapter_with_session(Arc::new(NoopSession))
  }

  fn table(adapter: &Arc<dyn andromeda_common::adapters::ActiveAdapter>) -> &'static AnNativeApiV1 {
    let publication = adapter.interfaces().into_iter().next().expect("native publication");
    assert_eq!(publication.namespace, "game.ffxiv.native");
    assert_eq!(publication.major, 1);
    let table = publication
      .provider
      .resolve(std::ptr::null_mut())
      .expect("published provider");
    assert_eq!(table.header().major, 1);
    assert_eq!(table.header().minor, 0);
    assert!(table.header().struct_size >= size_of::<AnNativeApiV1>() as u32);
    unsafe { &*(table.as_ptr().cast::<AnNativeApiV1>()) }
  }

  fn open(api: &AnNativeApiV1) -> AnNativeContext {
    let mut context = 0;
    let status = unsafe {
      (api.open.expect("open callback"))(std::ptr::null_mut(), api.interface_token, &api.schema, &mut context)
    };
    assert_eq!(status, andromeda_abi::AN_OK);
    assert_ne!(context, 0);
    context
  }

  fn assert_descriptor_matches(actual: AnNativeBindingInfoV1, expected: AnNativeBindingInfoV1) {
    assert_eq!(actual.header.struct_size, expected.header.struct_size);
    assert_eq!(actual.header.major, expected.header.major);
    assert_eq!(actual.header.minor, expected.header.minor);
    assert_eq!(actual.binding, expected.binding);
    assert_eq!(actual.wire_contract, expected.wire_contract);
    assert_eq!(actual.argument_count, expected.argument_count);
    assert_eq!(actual.result_kind, expected.result_kind);
    assert_eq!(actual.flags, expected.flags);
    assert_eq!(actual.reason, expected.reason);
    assert_eq!(actual.marshal_status, expected.marshal_status);
    assert_eq!(actual.reserved, expected.reserved);
  }

  #[test]
  fn promoted_schema_rejects_pre_layout_manifest_clients() {
    let (adapter, _) = fixture_adapter();
    let api = table(&adapter);
    let old_schema = AnNativeHash {
      bytes: [
        0x57, 0xfc, 0x91, 0x00, 0x90, 0x7c, 0x63, 0xad, 0xdc, 0x9b, 0xdf, 0x7b, 0x07, 0x5b, 0x90, 0x39, 0xd0, 0xd7,
        0x45, 0xcb, 0x37, 0xa6, 0x30, 0x8c, 0x01, 0xbc, 0x57, 0xdf, 0x19, 0xe4, 0xfc, 0x34
      ]
    };
    assert_ne!(api.schema, old_schema);
    let mut context = 0;
    let status = unsafe {
      (api.open.expect("open callback"))(std::ptr::null_mut(), api.interface_token, &old_schema, &mut context)
    };
    assert_eq!(status, andromeda_abi::AN_STATUS_VERSION);
    assert_eq!(context, 0);
    let accepted = open(api);
    unsafe { (api.close.expect("close callback"))(std::ptr::null_mut(), api.interface_token, accepted) };
    println!(
      "SCHEMA_PROMOTION_BODY_DONE old-schema=rejected current-schema=accepted count={}",
      api.binding_count
    );
    adapter.deactivate();
  }

  #[test]
  fn factory_publishes_exact_generated_namespace_and_versioned_table() {
    let (adapter, digest) = fixture_adapter();
    let api = table(&adapter);
    assert_eq!(api.binding_count as usize, andromeda_ffxiv_api::c_api::BINDING_COUNT);
    assert_eq!(api.schema, andromeda_ffxiv_api::c_api::SCHEMA);
    assert_eq!(api.build_digest.bytes, digest);
    assert_ne!(api.interface_token, 0);
    adapter.deactivate();
  }

  #[test]
  fn published_table_negotiates_direct_descriptors_and_all_callback_exclusions() {
    let (adapter, _) = fixture_adapter();
    let api = table(&adapter);
    let context = open(api);
    let direct_id = AnNativeBindingId {
      bytes: [
        0x6a, 0x5b, 0xf4, 0xed, 0xe9, 0x11, 0x9b, 0x3e, 0x05, 0xc2, 0xc0, 0x41, 0x44, 0x28, 0xdc, 0x18
      ]
    };
    let direct = andromeda_ffxiv_api::c_api::describe(direct_id).expect("generated direct descriptor");
    let mut out = AnNativeBindingInfoV1::default();
    let status = unsafe {
      (api.describe.expect("describe callback"))(
        std::ptr::null_mut(),
        api.interface_token,
        context,
        &direct.binding,
        &mut out,
        size_of::<AnNativeBindingInfoV1>() as u32
      )
    };
    assert_eq!(status, andromeda_abi::AN_OK);
    assert_eq!(out.header.struct_size, direct.header.struct_size);
    assert_eq!(out.header.major, direct.header.major);
    assert_eq!(out.header.minor, direct.header.minor);
    assert_eq!(out.binding, direct.binding);
    assert_eq!(out.wire_contract, direct.wire_contract);
    assert_eq!(out.argument_count, direct.argument_count);
    assert_eq!(out.result_kind, direct.result_kind);
    assert_eq!(out.flags, direct.flags);
    assert_eq!(out.reason, direct.reason);
    assert_eq!(out.marshal_status, direct.marshal_status);
    assert_eq!(out.reserved, direct.reserved);

    let unsupported = [
      AnNativeBindingId {
        bytes: [
          0xb2, 0xd7, 0x2b, 0x07, 0x70, 0x29, 0x1c, 0x01, 0x5b, 0x5f, 0x49, 0x13, 0x3e, 0xf1, 0x33, 0x44
        ]
      },
      AnNativeBindingId {
        bytes: [
          0x50, 0x2f, 0x10, 0xc1, 0x1c, 0xe8, 0x8d, 0x0e, 0xf3, 0x1e, 0xe5, 0xff, 0xa8, 0x68, 0xce, 0xc7
        ]
      },
      AnNativeBindingId {
        bytes: [
          0x65, 0x67, 0x3e, 0xbd, 0xf9, 0x05, 0x18, 0xdf, 0x53, 0x66, 0x2c, 0x31, 0x85, 0x69, 0x66, 0x1d
        ]
      },
      AnNativeBindingId {
        bytes: [
          0xc3, 0xbe, 0xe0, 0x97, 0xf1, 0x18, 0xf8, 0xaa, 0x8e, 0xf2, 0xda, 0x92, 0x8c, 0xc1, 0x8d, 0xee
        ]
      },
      AnNativeBindingId {
        bytes: [
          0x35, 0x7f, 0x70, 0x20, 0x19, 0xa2, 0x1e, 0xc5, 0x21, 0x11, 0x8b, 0x34, 0xb0, 0x1e, 0x8d, 0x56
        ]
      },
      AnNativeBindingId {
        bytes: [
          0x8e, 0x5f, 0xeb, 0xea, 0x28, 0x65, 0x7c, 0x62, 0x03, 0x8a, 0x56, 0x88, 0xae, 0x05, 0x5e, 0x3e
        ]
      },
      AnNativeBindingId {
        bytes: [
          0x1c, 0xec, 0x16, 0x56, 0x66, 0x60, 0x6b, 0xf7, 0x49, 0xca, 0x48, 0xda, 0x56, 0xa7, 0x25, 0x0e
        ]
      }
    ];
    for binding in unsupported {
      let expected = andromeda_ffxiv_api::c_api::describe(binding).expect("generated callback descriptor");
      let mut info = AnNativeBindingInfoV1::default();
      let status = unsafe {
        (api.describe.expect("describe callback"))(
          std::ptr::null_mut(),
          api.interface_token,
          context,
          &binding,
          &mut info,
          size_of::<AnNativeBindingInfoV1>() as u32
        )
      };
      assert_eq!(status, andromeda_abi::AN_OK);
      assert_descriptor_matches(info, expected);
      assert_eq!(info.marshal_status, andromeda_abi::AN_STATUS_UNSUPPORTED);
    }
    let unknown = AnNativeBindingId { bytes: [0xff; 16] };
    let mut info = AnNativeBindingInfoV1::default();
    assert_eq!(
      unsafe {
        (api.describe.expect("describe callback"))(
          std::ptr::null_mut(),
          api.interface_token,
          context,
          &unknown,
          &mut info,
          size_of::<AnNativeBindingInfoV1>() as u32
        )
      },
      andromeda_abi::AN_STATUS_NOT_FOUND
    );
    adapter.deactivate();
  }

  #[test]
  fn cached_context_is_rejected_after_deactivation_and_session_rejection_is_early() {
    let (adapter, _) = fixture_adapter();
    let api = table(&adapter);
    let context = open(api);
    assert_eq!(
      unsafe { (api.close.expect("close callback"))(std::ptr::null_mut(), api.interface_token, context) },
      andromeda_abi::AN_OK
    );
    let mut result = andromeda_abi::native::AnNativeValueV1::default();
    let binding = AnNativeBindingId { bytes: [0xff; 16] };
    let contract = AnNativeHash::default();
    assert_eq!(
      unsafe {
        (api.invoke.expect("invoke callback"))(
          std::ptr::null_mut(),
          api.interface_token,
          context,
          &binding,
          &contract,
          0,
          std::ptr::null(),
          0,
          &mut result
        )
      },
      andromeda_abi::AN_STATUS_STALE
    );

    let context = open(api);
    adapter.deactivate();
    assert_eq!(
      unsafe {
        (api.invoke.expect("invoke callback"))(
          std::ptr::null_mut(),
          api.interface_token,
          context,
          &binding,
          &contract,
          0,
          std::ptr::null(),
          0,
          &mut result
        )
      },
      andromeda_abi::AN_STATUS_STALE
    );

    let session = Arc::new(ToggleSession {
      revoked: AtomicBool::new(false)
    });
    let (adapter, _) = fixture_adapter_with_session(session.clone());
    let api = table(&adapter);
    let context = open(api);
    session.revoked.store(true, Ordering::Release);
    assert_eq!(
      unsafe {
        (api.invoke.expect("invoke callback"))(
          std::ptr::null_mut(),
          api.interface_token,
          context,
          &binding,
          &contract,
          0,
          std::ptr::null(),
          0,
          &mut result
        )
      },
      andromeda_abi::AN_STATUS_REVOKED
    );
    adapter.deactivate();
  }

  #[allow(dead_code)]
  fn _opaque_session_type_marker(_: *mut c_void) {}
}

#[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
mod non_windows {
  #[test]
  fn publication_tests_require_the_configured_windows_gnu_fixture_target() {}
}
