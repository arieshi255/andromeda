use crate::game_api::{factory_with_test_catalog, test_chat_group};
use crate::profiles::{self, BuildProfile};
use andromeda_abi::native::AnNativeApiV1;
use andromeda_common::adapters::{
  ActiveAdapter, AdapterServices, ProbeResult, ProcessObservation, SessionAccess, UiRequestSink
};
use andromeda_common::services::CommonServices;
use std::ffi::c_void;
use std::mem::size_of;
use std::sync::Arc;

pub(crate) struct NoopSession;
impl SessionAccess for NoopSession {
  fn validate(&self, _: *mut c_void) -> Result<u64, andromeda_abi::AnStatus> {
    Ok(1)
  }
}

pub(crate) struct NoopUi;
impl UiRequestSink for NoopUi {
  fn request(&self, _: andromeda_common::adapters::UiRequest) {}
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
#[test]
fn recovered_factory_omits_unimplemented_capabilities() {
  let services = CommonServices::new();
  let (metadata, _) = services.open_module_retained(0xfeed33, "").unwrap();
  let profile = crate::recovered33::fixture::profile(
    profiles::ffxiv_identity(metadata.sha256),
    &crate::recovered33::BINDINGS,
    1
  );
  let catalog = Box::leak(Box::new([profile]));
  let locator = Arc::new(|services: &CommonServices, session: u64| services.open_module_retained(session, ""));
  let factory = factory_with_test_catalog(catalog, Some(locator));
  let services = AdapterServices::new(services, Arc::new(NoopSession), Arc::new(NoopUi));
  let observation = ProcessObservation {
    executable_name: "ffxiv_dx11.exe".into(),
    architecture: "amd64".into(),
    fingerprint: None,
    version_hint: None
  };
  let ProbeResult::Verified(adapter) =
    factory.prepare_with_version_reader(&observation, &services, || Some("2016.07.05.0000.0001".into()))
  else {
    panic!("recovered fixture must compose");
  };
  let publications = adapter.interfaces();
  let names: Vec<_> = publications
    .iter()
    .map(|publication| publication.namespace.as_str())
    .collect();
  assert_eq!(
    names,
    [
      "ffxiv.client_state",
      "game.framework",
      "game.commands",
      "ffxiv.presence_state"
    ]
  );
  assert!(
    adapter.optional_attachment().is_none(),
    "test catalogs cannot admit installed sheets"
  );
  adapter.deactivate();
  println!(
    "RECOVERED_33_CAPABILITIES_BODY_DONE native_c=absent conditions=absent lifecycle=absent interception=absent enriched_chat=absent"
  );
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
#[test]
fn real_factory_composes_runtime_from_injected_test_catalog_and_locator() {
  let services = CommonServices::new();
  let (metadata, _) = services.open_module_retained(0xfeed, "").expect("current module");
  let generic = Box::leak(Box::new(andromeda_native::GenericBuildProfile {
    fingerprint: profiles::ffxiv_identity(metadata.sha256),
    opaque_version: Some(String::from("factory-fixture")),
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
  let adapter_services = AdapterServices::new(services, Arc::new(NoopSession), Arc::new(NoopUi));
  let observation = ProcessObservation {
    executable_name: String::from("ffxiv_dx11.exe"),
    architecture: String::from("amd64"),
    fingerprint: None,
    version_hint: None
  };
  let result = factory.prepare_with_version_reader(&observation, &adapter_services, || {
    Some(String::from("factory-fixture"))
  });
  let ProbeResult::Verified(adapter) = result else {
    panic!("test catalog should compose through the real factory")
  };
  assert_eq!(adapter.identity().game_id.as_str(), "game.ffxiv");
  let publications = adapter.interfaces();
  assert_eq!(publications.len(), 10);
  assert_eq!(publications[5].namespace, andromeda_abi::commands::COMMANDS_NAMESPACE);
  assert_eq!(publications[6].namespace, "ffxiv.condition");
  assert_eq!(publications[6].major, 1);
  assert_eq!(
    publications[7].namespace,
    andromeda_ffxiv_api::presence_state::PRESENCE_STATE_NAMESPACE
  );
  assert_eq!(publications[8].namespace, andromeda_abi::chat::ENRICHED_CHAT_NAMESPACE);
  assert_eq!(
    publications[9].namespace,
    andromeda_abi::notifications::NOTIFICATIONS_NAMESPACE
  );
  assert_eq!(publications[4].namespace, "game.object_lifecycle");
  assert_eq!(publications[4].major, 1);
  assert_eq!(publications[3].namespace, "game.interception");
  assert_eq!(publications[3].major, 1);
  assert_eq!(publications[2].namespace, "game.framework");
  assert_eq!(publications[2].major, 1);
  assert_eq!(publications[1].namespace, "ffxiv.client_state");
  assert_eq!(publications[1].major, 1);
  assert_eq!(publications[0].namespace, "game.ffxiv.native");
  assert_eq!(publications[0].major, 1);
  let table = publications[0]
    .provider
    .resolve(std::ptr::null_mut())
    .expect("factory publication provider");
  assert_eq!(table.header().major, 1);
  assert_eq!(table.header().minor, 0);
  assert!(table.header().struct_size >= size_of::<AnNativeApiV1>() as u32);
  let api = unsafe { &*(table.as_ptr().cast::<AnNativeApiV1>()) };
  assert_ne!(api.interface_token, 0);
  assert_eq!(api.binding_count as usize, andromeda_ffxiv_api::c_api::BINDING_COUNT);
  assert_eq!(api.schema, andromeda_ffxiv_api::c_api::SCHEMA);
  assert_eq!(api.build_digest.bytes, generic.fingerprint.digest);
  let chat_group = test_chat_group().expect("factory-owned chat group");
  assert!(!chat_group.is_cancelled());
  adapter.deactivate();
  assert!(chat_group.is_cancelled());
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub(crate) mod external_fixture {
  use super::*;
  use crate::game_api::test_runtime;
  use andromeda_common::adapters::ActiveAdapter;
  use andromeda_ffxiv_api::native::{
    application::network::lobby_client::LobbyRequestCallback,
    binding_metadata::{Binding_6a5bf4ede911, Binding_d008b05ce903, Binding_e061c7b55ead, Binding_e518dca0fd1c},
    client::{system::string::Utf8String, ui::UIModule},
    component::{shell::ShellCommands, text::MacroDecoder},
    support::{
      Binding, BindingEntry, BindingProfile, BindingRoute, DirectRoute, LayoutContract, RelativeFollow, Signature,
      StaticIndirection, StaticRoute, TargetDomain, ValueCarrier, VirtualRoute
    }
  };
  use andromeda_native::support::{AbiContract, CallingConvention, HiddenReturn, NativeProvider, ReceiverPlacement};
  use std::mem::size_of;
  use windows::Win32::Foundation::HMODULE;
  use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
  use windows::core::{PCSTR, PCWSTR};

  const MODULE_ID: u64 = profiles::REVIEWED_LOGICAL_MODULE_ID;
  const PROFILE_A: u64 = 0xA11C_E001;
  const PROFILE_B: u64 = 0xB22C_E002;
  const PROFILE_WRONG_ABI: u64 = 0xBAD0_AB1;
  const PROFILE_WRONG_SCHEMA: u64 = 0xBAD0_5C1;
  const PROFILE_MISSING: u64 = 0xBAD0_551;

  const DIRECT_A_BYTES: [u8; 21] = [
    0xa1, 0x11, 0x3b, 0x7c, 0x02, 0x4d, 0x91, 0xe8, 0x55, 0x63, 0x19, 0xc0, 0x7e, 0x2a, 0xd4, 0x88, 0xe9, 0, 0, 0, 0
  ];
  const DIRECT_B_BYTES: [u8; 21] = [
    0xb2, 0x22, 0x4c, 0x8d, 0x13, 0x5e, 0xa2, 0xf9, 0x66, 0x74, 0x2a, 0xd1, 0x8f, 0x3b, 0xe5, 0x99, 0xe9, 0, 0, 0, 0
  ];
  const STATIC_A_BYTES: [u8; 20] = [
    0xa1, 0x91, 0x2b, 0x6c, 0x01, 0x4c, 0x90, 0xe7, 0x54, 0x62, 0x18, 0xbf, 0x7d, 0x29, 0xd3, 0x87, 0, 0, 0, 0
  ];
  const STATIC_B_BYTES: [u8; 20] = [
    0xb2, 0xa2, 0x3c, 0x7d, 0x12, 0x5d, 0xa1, 0xf8, 0x65, 0x73, 0x29, 0xd0, 0x8e, 0x3a, 0xe4, 0x98, 0, 0, 0, 0
  ];
  const BOOL_DIRECT_A_BYTES: [u8; 21] = [
    0xc1, 0x12, 0x4b, 0x8d, 0x13, 0x5e, 0xa2, 0xf9, 0x66, 0x74, 0x2a, 0xd1, 0x8f, 0x3b, 0xe5, 0x99, 0xe9, 0, 0, 0, 0
  ];
  const BOOL_DIRECT_B_BYTES: [u8; 21] = [
    0xd2, 0x23, 0x5c, 0x9e, 0x24, 0x6f, 0xb3, 0xea, 0x77, 0x85, 0x3b, 0xe2, 0x9f, 0x4c, 0xf6, 0xaa, 0xe9, 0, 0, 0, 0
  ];
  const DIRECT_MASK: [u8; 21] = [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0];
  const STATIC_MASK: [u8; 20] = [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0];
  const DIRECT_FOLLOW: &[u16] = &[17];
  const STATIC_FOLLOW: &[u16] = &[16];

  const fn direct_entry(spec: andromeda_native::support::BindingSpec, bytes: &'static [u8; 21]) -> BindingEntry {
    BindingEntry::new(
      spec.id,
      spec.abi,
      spec.layout,
      BindingRoute::Direct(DirectRoute {
        module_id: MODULE_ID,
        signature: Signature::new(bytes, &DIRECT_MASK).with_follow(RelativeFollow::Explicit { offsets: DIRECT_FOLLOW }),
        domain: TargetDomain::MainExecutable
      })
    )
  }

  const fn virtual_entry(spec: andromeda_native::support::BindingSpec, slot: u32) -> BindingEntry {
    BindingEntry::new(
      spec.id,
      spec.abi,
      spec.layout,
      BindingRoute::Virtual(VirtualRoute {
        module_id: MODULE_ID,
        slot,
        receiver_adjustment: 0,
        domain: TargetDomain::MainExecutable
      })
    )
  }

  const fn static_entry(
    spec: andromeda_native::support::BindingSpec,
    bytes: &'static [u8; 20],
    indirection: StaticIndirection
  ) -> BindingEntry {
    BindingEntry::new(
      spec.id,
      spec.abi,
      spec.layout,
      BindingRoute::Static(StaticRoute {
        module_id: MODULE_ID,
        signature: Signature::new(bytes, &STATIC_MASK).with_follow(RelativeFollow::Explicit { offsets: STATIC_FOLLOW }),
        indirection,
        length: 36
      })
    )
  }

  static ENTRIES_A: &[BindingEntry] = &[
    direct_entry(<Binding_6a5bf4ede911 as Binding>::SPEC, &DIRECT_A_BYTES),
    direct_entry(<Binding_e518dca0fd1c as Binding>::SPEC, &BOOL_DIRECT_A_BYTES),
    virtual_entry(<Binding_d008b05ce903 as Binding>::SPEC, 0),
    static_entry(
      <Binding_e061c7b55ead as Binding>::SPEC,
      &STATIC_A_BYTES,
      StaticIndirection::Address
    )
  ];
  static ENTRIES_B: &[BindingEntry] = &[
    direct_entry(<Binding_6a5bf4ede911 as Binding>::SPEC, &DIRECT_B_BYTES),
    direct_entry(<Binding_e518dca0fd1c as Binding>::SPEC, &BOOL_DIRECT_B_BYTES),
    virtual_entry(<Binding_d008b05ce903 as Binding>::SPEC, 3),
    static_entry(
      <Binding_e061c7b55ead as Binding>::SPEC,
      &STATIC_B_BYTES,
      StaticIndirection::Pointer
    )
  ];
  static BINDINGS_A: BindingProfile = BindingProfile::new(PROFILE_A, ENTRIES_A);
  static BINDINGS_B: BindingProfile = BindingProfile::new(PROFILE_B, ENTRIES_B);
  static MISSING_BINDINGS: &[BindingEntry] = &[virtual_entry(<Binding_d008b05ce903 as Binding>::SPEC, 0)];
  static MISSING_PROFILE_BINDINGS: BindingProfile = BindingProfile::new(PROFILE_MISSING, MISSING_BINDINGS);

  pub(crate) fn profile(
    metadata: andromeda_abi::AnModuleV1,
    version: &'static str,
    bindings: &'static BindingProfile
  ) -> &'static BuildProfile {
    let generic = Box::leak(Box::new(andromeda_native::GenericBuildProfile {
      fingerprint: profiles::ffxiv_identity(metadata.sha256),
      opaque_version: Some(version.to_owned()),
      bindings
    }));
    Box::leak(Box::new(BuildProfile {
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
    }))
  }

  unsafe fn export<T: Copy>(module: u64, name: &'static [u8]) -> T {
    let proc = unsafe { GetProcAddress(HMODULE(module as *mut c_void), PCSTR(name.as_ptr())) }.expect("fixture export");
    unsafe { std::mem::transmute_copy(&proc) }
  }

  pub(crate) fn load_fixture_directory() -> (Vec<HMODULE>, String) {
    let directory = std::env::var("FFXIV_FACTORY_FIXTURE_DIR").expect("FFXIV_FACTORY_FIXTURE_DIR");
    let mut guards = Vec::new();
    for build in [1, 2] {
      let path = format!(r"{directory}\factory-{build}.dll");
      let wide = path.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
      let module = unsafe { LoadLibraryW(PCWSTR(wide.as_ptr())).expect("LoadLibraryW fixture") };
      guards.push(module);
    }
    (guards, directory)
  }

  fn read_record(services: &CommonServices, address: u64) -> [i32; 9] {
    let mut bytes = [0u8; 36];
    let (status, count) = unsafe { services.read(address, bytes.as_mut_ptr(), bytes.len() as u64) };
    assert_eq!((status, count), (andromeda_abi::AN_OK, 36));
    let mut result = [0i32; 9];
    for (value, bytes) in result.iter_mut().zip(bytes.chunks_exact(4)) {
      *value = i32::from_le_bytes(bytes.try_into().expect("record word"));
    }
    result
  }

  fn observation() -> ProcessObservation {
    ProcessObservation {
      executable_name: String::from("ffxiv_dx11.exe"),
      architecture: String::from("amd64"),
      fingerprint: None,
      version_hint: None
    }
  }

  pub(crate) fn fixture_catalog(
    metadata_a: andromeda_abi::AnModuleV1,
    metadata_b: andromeda_abi::AnModuleV1
  ) -> &'static [BuildProfile] {
    let profile_a = profile(metadata_a, "fixture-a", &BINDINGS_A);
    let profile_b = profile(metadata_b, "fixture-b", &BINDINGS_B);
    Box::leak(Box::new([profile_a.clone(), profile_b.clone()]))
  }

  pub(crate) fn missing_catalog(metadata: andromeda_abi::AnModuleV1) -> &'static [BuildProfile] {
    Box::leak(Box::new([profile(
      metadata,
      "fixture-missing-direct",
      &MISSING_PROFILE_BINDINGS
    )
    .clone()]))
    .as_slice()
  }

  pub(crate) fn run_one(
    services: &CommonServices,
    catalog: &'static [BuildProfile],
    version: &'static str,
    metadata: andromeda_abi::AnModuleV1,
    build: u32
  ) -> (
    Arc<dyn ActiveAdapter>,
    Arc<crate::native_runtime::FfxivNativeRuntime<'static>>
  ) {
    run_one_with_session(services, catalog, version, metadata, build, Arc::new(NoopSession))
  }

  pub(crate) fn run_one_with_session(
    services: &CommonServices,
    catalog: &'static [BuildProfile],
    version: &'static str,
    metadata: andromeda_abi::AnModuleV1,
    build: u32,
    sessions: Arc<dyn SessionAccess>
  ) -> (
    Arc<dyn ActiveAdapter>,
    Arc<crate::native_runtime::FfxivNativeRuntime<'static>>
  ) {
    let locator_name = format!("factory-{build}.dll");
    let locator =
      Arc::new(move |services: &CommonServices, session: u64| services.open_module_retained(session, &locator_name));
    let factory = factory_with_test_catalog(catalog, Some(locator));
    let adapter_services = AdapterServices::new(services.clone(), sessions, Arc::new(NoopUi));
    let result = factory.prepare_with_version_reader(&observation(), &adapter_services, || Some(version.to_owned()));
    let ProbeResult::Verified(adapter) = result else {
      panic!("real factory did not verify fixture {build}");
    };
    let runtime = test_runtime().expect("factory-owned runtime accessor");
    assert_eq!(runtime.module().metadata().sha256, metadata.sha256);
    assert_ne!(
      runtime.provider().identity().module_id,
      runtime.module().handle(),
      "route identity must not be loader handle"
    );
    (adapter, runtime)
  }

  #[test]
  #[ignore = "requires the independently built C/assembly DLL pair and Wine"]
  fn two_fingerprints_execute_generated_bindings() {
    let (_loader_guards, _directory) = load_fixture_directory();
    let services = CommonServices::new();
    let (metadata_a, _retained_a) = services
      .open_module_retained(0xF1A, "factory-1.dll")
      .expect("fixture A module");
    let (metadata_b, _retained_b) = services
      .open_module_retained(0xF1B, "factory-2.dll")
      .expect("fixture B module");
    assert_ne!(
      metadata_a.sha256, metadata_b.sha256,
      "fixture DLL fingerprints must differ"
    );
    assert_eq!(size_of::<LobbyRequestCallback>(), 8);
    assert_eq!(size_of::<ShellCommands>() % 8, 0);

    let profile_a = profile(metadata_a, "fixture-a", &BINDINGS_A);
    let profile_b = profile(metadata_b, "fixture-b", &BINDINGS_B);
    let catalog: &'static [BuildProfile] = Box::leak(Box::new([profile_a.clone(), profile_b.clone()]));
    assert_eq!(catalog[0].generic.unwrap().bindings.profile_id, PROFILE_A);
    assert_eq!(catalog[1].generic.unwrap().bindings.profile_id, PROFILE_B);

    let families_a = profiles::select_families(catalog, &catalog[0].fingerprint, "fixture-a").unwrap();
    let families_b = profiles::select_families(catalog, &catalog[1].fingerprint, "fixture-b").unwrap();
    assert_eq!(families_a.native(), families_b.native());
    assert_ne!(families_a.binding(), families_b.binding());
    assert_ne!(
      families_a.routes().entries[0].route,
      families_b.routes().entries[0].route
    );
    let mut cached_a: Option<(
      Arc<crate::native_runtime::FfxivNativeRuntime<'static>>,
      andromeda_native::support::PreparedCall,
      andromeda_native::support::PreparedData,
      andromeda_native::support::PreparedHook
    )> = None;

    for (build, metadata, version, profile_id) in [
      (1u32, metadata_a, "fixture-a", PROFILE_A),
      (2u32, metadata_b, "fixture-b", PROFILE_B)
    ] {
      let (adapter, runtime) = run_one(&services, catalog, version, metadata, build);
      assert_eq!(
        runtime.selected_profile().generic.unwrap().bindings.profile_id,
        profile_id
      );
      let fixture_module = metadata.handle;
      unsafe { export::<unsafe extern "system" fn()>(fixture_module, b"fixture_reset\0")() };
      let counter =
        unsafe { export::<unsafe extern "system" fn() -> i32>(fixture_module, b"fixture_direct_counter\0") };
      let virtual_counter =
        unsafe { export::<unsafe extern "system" fn() -> i32>(fixture_module, b"fixture_virtual_counter\0") };
      let flags = unsafe { export::<unsafe extern "system" fn() -> u32>(fixture_module, b"fixture_last_flags\0") };
      let last_message =
        unsafe { export::<unsafe extern "system" fn() -> u64>(fixture_module, b"fixture_last_message\0") };
      let last_ui = unsafe { export::<unsafe extern "system" fn() -> u64>(fixture_module, b"fixture_last_ui\0") };
      let setup_vtable =
        unsafe { export::<unsafe extern "system" fn(*mut u64, u32)>(fixture_module, b"fixture_setup_vtable\0") };
      let mut receiver_words = [0u64; 5];
      let receiver = receiver_words.as_mut_ptr() as *mut ShellCommands;
      let message = 0x1111_0000u64 + u64::from(build);
      let ui = 0x2222_0000u64 + u64::from(build);
      let context = runtime.context().expect("active factory runtime context");
      let prepared_call = runtime.prepare::<Binding_6a5bf4ede911>(receiver as u64).unwrap();
      let prepared_data = runtime.prepare_data::<Binding_e061c7b55ead>().unwrap();
      let prepared_hook = context
        .prepare_hook::<Binding_6a5bf4ede911>(Some(receiver as u64))
        .unwrap();
      if let Some((_, call, data, hook)) = &cached_a {
        assert!(matches!(
          call.revalidate(&context),
          Err(andromeda_native::support::ContextError::StaleGeneration)
        ));
        assert!(matches!(
          data.revalidate(&context),
          Err(andromeda_native::support::ContextError::StaleGeneration)
        ));
        assert!(matches!(
          hook.validate_for::<Binding_6a5bf4ede911>(&context),
          Err(andromeda_native::support::ContextError::StaleGeneration)
        ));
      }
      if build == 1 {
        cached_a = Some((runtime.clone(), prepared_call, prepared_data, prepared_hook));
      }
      let direct = unsafe {
        ShellCommands::try_invoke_debug_command::<andromeda_common::services::NativeServicesProvider<'static>>(
          receiver,
          &context,
          message as *mut Utf8String,
          ui as *mut UIModule
        )
      }
      .expect("generated direct binding");
      assert_eq!(direct, 1000 * i32::try_from(build).unwrap() + 1);
      assert_eq!(unsafe { counter() }, 1);
      assert_eq!(unsafe { last_message() }, message);
      assert_eq!(unsafe { last_ui() }, ui);
      assert_eq!(receiver_words[0] as u32, build);
      assert_eq!((receiver_words[0] >> 32) as u32, 1);

      // Consume the same generated direct binding through the factory's
      // published negotiated table. This proves that publication is backed by
      // the retained runtime owner rather than only by the Rust wrapper path.
      let publication = adapter
        .interfaces()
        .into_iter()
        .find(|publication| publication.namespace == "game.ffxiv.native")
        .expect("factory native publication");
      let table = publication
        .provider
        .resolve(std::ptr::null_mut())
        .expect("published native table");
      let api = unsafe { &*(table.as_ptr().cast::<andromeda_abi::native::AnNativeApiV1>()) };
      let mut published_context = 0;
      assert_eq!(
        unsafe {
          (api.open.expect("published open"))(
            std::ptr::null_mut(),
            api.interface_token,
            &api.schema,
            &mut published_context
          )
        },
        andromeda_abi::AN_OK
      );
      let direct_id = andromeda_abi::native::AnNativeBindingId {
        bytes: [
          0x6a, 0x5b, 0xf4, 0xed, 0xe9, 0x11, 0x9b, 0x3e, 0x05, 0xc2, 0xc0, 0x41, 0x44, 0x28, 0xdc, 0x18
        ]
      };
      let direct_info = andromeda_ffxiv_api::c_api::describe(direct_id).expect("generated direct metadata");
      let published_message = 1u64;
      let published_ui = 2u64;
      let values = [
        andromeda_abi::native::AnNativeValueV1 {
          kind: andromeda_abi::native::AN_NATIVE_KIND_ADDRESS,
          reserved: 0,
          bits: published_message
        },
        andromeda_abi::native::AnNativeValueV1 {
          kind: andromeda_abi::native::AN_NATIVE_KIND_ADDRESS,
          reserved: 0,
          bits: published_ui
        }
      ];
      let mut published_result = andromeda_abi::native::AnNativeValueV1::default();
      assert_eq!(
        unsafe {
          (api.invoke.expect("published invoke"))(
            std::ptr::null_mut(),
            api.interface_token,
            published_context,
            &direct_id,
            &direct_info.wire_contract,
            receiver as u64,
            values.as_ptr(),
            values.len() as u32,
            &mut published_result
          )
        },
        andromeda_abi::AN_OK
      );
      assert_eq!(published_result.kind, andromeda_abi::native::AN_NATIVE_KIND_I32);
      assert_eq!(published_result.bits as i32, 1000 * i32::try_from(build).unwrap() + 2);
      assert_eq!(unsafe { counter() }, 2);
      assert_eq!(unsafe { last_message() }, published_message);
      assert_eq!(unsafe { last_ui() }, published_ui);
      assert_eq!((receiver_words[0] >> 32) as u32, 2);
      assert_eq!(
        unsafe { (api.close.expect("published close"))(std::ptr::null_mut(), api.interface_token, published_context) },
        andromeda_abi::AN_OK
      );

      let mut vtable = Box::new([0u64; 4]);
      unsafe { setup_vtable(vtable.as_mut_ptr(), if build == 1 { 0 } else { 3 }) };
      let mut object = Box::new(LobbyRequestCallback {
        virtual_table: vtable.as_mut_ptr() as *mut _
      });
      let object_ptr = object.as_mut() as *mut LobbyRequestCallback;
      let virtual_flags = 0xA0u8 + u8::try_from(build).unwrap();
      let returned = unsafe {
        LobbyRequestCallback::dtor::<andromeda_common::services::NativeServicesProvider<'static>>(
          object_ptr,
          &context,
          virtual_flags
        )
      }
      .expect("generated virtual binding");
      assert_eq!(returned, object_ptr);
      assert_eq!(unsafe { virtual_counter() }, 1);
      assert_eq!(unsafe { flags() }, u32::from(virtual_flags));

      let data = unsafe {
        MacroDecoder::get_macro_time::<andromeda_common::services::NativeServicesProvider<'static>>(&context)
      }
      .expect("generated static binding")
      .expect("fixture static record");
      let record = read_record(&services, data.address());
      assert_eq!(record[0], i32::try_from(build * 100).unwrap() + 2003);
      assert_eq!(
        record[1],
        i32::try_from(build * 100 + 1).unwrap() + 2000 + i32::from(virtual_flags)
      );
      for (index, value) in record.iter().enumerate().skip(2) {
        assert_eq!(
          *value,
          i32::try_from(build * 100 + u32::try_from(index).unwrap()).unwrap()
        );
      }

      if build == 2 {
        let set_macro_slot =
          unsafe { export::<unsafe extern "system" fn(u64)>(fixture_module, b"fixture_set_macro_slot\0") };
        unsafe { set_macro_slot(0) };
        let absent = unsafe {
          MacroDecoder::get_macro_time_e061c7b55e::<andromeda_common::services::NativeServicesProvider<'static>>(
            &context
          )
        }
        .expect("nullable static access should succeed");
        assert!(absent.is_none(), "null pointer slot must remain absent");

        unsafe { set_macro_slot(data.address()) };
        let restored = unsafe {
          MacroDecoder::get_macro_time_e061c7b55e::<andromeda_common::services::NativeServicesProvider<'static>>(
            &context
          )
        }
        .expect("restored static access should succeed")
        .expect("restored pointer slot");
        assert_eq!(read_record(&services, restored.address()), record);

        unsafe { set_macro_slot(0) };
        adapter.deactivate();
        assert!(
          unsafe {
            MacroDecoder::get_macro_time_e061c7b55e::<andromeda_common::services::NativeServicesProvider<'static>>(
              &context
            )
          }
          .is_err()
        );
      }

      // The context was obtained from this adapter's actual owner. Once the
      // owner closes admission, even a cached context rejects later calls.
      adapter.deactivate();
      assert!(
        unsafe {
          ShellCommands::try_invoke_debug_command_6a5bf4ede9::<
            andromeda_common::services::NativeServicesProvider<'static>
          >(receiver, &context, message as *mut Utf8String, ui as *mut UIModule)
        }
        .is_err()
      );
      assert_eq!(unsafe { counter() }, 2);
      drop(object);
      println!(
        "FAMILY_EXECUTION_BODY_DONE build={build} digest={:02x?} family={:?} binding={:?} direct={direct} c_result={} virtual_slot={} static_marker={} cached-after-close=rejected",
        metadata.sha256,
        runtime.selected_families().native(),
        runtime.selected_families().binding(),
        published_result.bits,
        if build == 1 { 0 } else { 3 },
        record[0]
      );
      drop(vtable);
      adapter.deactivate();
      drop(adapter);
    }

    // A mismatched ABI and a mismatched layout schema are both rejected by
    // the generated wrapper before a fixture counter can change.
    const WRONG_ABI: AbiContract = AbiContract::new(
      CallingConvention::Win64,
      ReceiverPlacement::FirstArgument,
      HiddenReturn::None,
      &[ValueCarrier::Integer(64), ValueCarrier::Pointer],
      ValueCarrier::Integer(32)
    );
    // A physically different compiled receiver layout, not a changed hash
    // standing in for one. Keep the schema ID equal to expose layout checks.
    #[repr(C)]
    struct ShiftedShellCommands {
      prefix: u64,
      original: ShellCommands
    }
    assert_ne!(size_of::<ShiftedShellCommands>(), size_of::<ShellCommands>());
    assert_eq!(std::mem::offset_of!(ShiftedShellCommands, original), 8);
    const WRONG_LAYOUT: LayoutContract = LayoutContract::new(
      <Binding_6a5bf4ede911 as Binding>::SPEC.layout.schema_id,
      size_of::<ShiftedShellCommands>() as u32,
      std::mem::align_of::<ShiftedShellCommands>() as u32,
      size_of::<ShiftedShellCommands>() as u32
    )
    .with_fields(<Binding_6a5bf4ede911 as Binding>::SPEC.layout.fields);
    const WRONG_ABI_ENTRY: BindingEntry = BindingEntry::new(
      <Binding_6a5bf4ede911 as Binding>::SPEC.id,
      WRONG_ABI,
      <Binding_6a5bf4ede911 as Binding>::SPEC.layout,
      BindingRoute::Direct(DirectRoute {
        module_id: MODULE_ID,
        signature: Signature::new(&DIRECT_A_BYTES, &DIRECT_MASK)
          .with_follow(RelativeFollow::Explicit { offsets: DIRECT_FOLLOW }),
        domain: TargetDomain::MainExecutable
      })
    );
    const WRONG_SCHEMA_ENTRY: BindingEntry = BindingEntry::new(
      <Binding_6a5bf4ede911 as Binding>::SPEC.id,
      <Binding_6a5bf4ede911 as Binding>::SPEC.abi,
      WRONG_LAYOUT,
      BindingRoute::Direct(DirectRoute {
        module_id: MODULE_ID,
        signature: Signature::new(&DIRECT_A_BYTES, &DIRECT_MASK)
          .with_follow(RelativeFollow::Explicit { offsets: DIRECT_FOLLOW }),
        domain: TargetDomain::MainExecutable
      })
    );
    static WRONG_ABI_BINDINGS: &[BindingEntry] = &[WRONG_ABI_ENTRY];
    static WRONG_SCHEMA_BINDINGS: &[BindingEntry] = &[WRONG_SCHEMA_ENTRY];
    static WRONG_ABI_PROFILE: std::sync::OnceLock<&'static BindingProfile> = std::sync::OnceLock::new();
    static WRONG_SCHEMA_PROFILE: std::sync::OnceLock<&'static BindingProfile> = std::sync::OnceLock::new();
    static MISSING_PROFILE: std::sync::OnceLock<&'static BindingProfile> = std::sync::OnceLock::new();
    let wrong_abi_bindings =
      WRONG_ABI_PROFILE.get_or_init(|| Box::leak(Box::new(BindingProfile::new(PROFILE_WRONG_ABI, WRONG_ABI_BINDINGS))));
    let wrong_schema_bindings = WRONG_SCHEMA_PROFILE.get_or_init(|| {
      Box::leak(Box::new(BindingProfile::new(
        PROFILE_WRONG_SCHEMA,
        WRONG_SCHEMA_BINDINGS
      )))
    });
    let missing_bindings =
      MISSING_PROFILE.get_or_init(|| Box::leak(Box::new(BindingProfile::new(PROFILE_MISSING, MISSING_BINDINGS))));
    for (bindings, profile_id) in [
      (*wrong_abi_bindings, PROFILE_WRONG_ABI),
      (*wrong_schema_bindings, PROFILE_WRONG_SCHEMA),
      (*missing_bindings, PROFILE_MISSING)
    ] {
      let reset = unsafe { export::<unsafe extern "system" fn()>(metadata_a.handle, b"fixture_reset\0") };
      unsafe { reset() };
      let bad_profile = profile(metadata_a, "bad-fixture", bindings);
      let bad_catalog: &'static [BuildProfile] = Box::leak(Box::new([bad_profile.clone()]));
      let locator =
        Arc::new(|services: &CommonServices, session: u64| services.open_module_retained(session, "factory-1.dll"));
      let factory = factory_with_test_catalog(bad_catalog, Some(locator));
      let adapter_services = AdapterServices::new(services.clone(), Arc::new(NoopSession), Arc::new(NoopUi));
      let ProbeResult::Verified(adapter) =
        factory.prepare_with_version_reader(&observation(), &adapter_services, || Some("bad-fixture".to_owned()))
      else {
        panic!("bad catalog should still compose an owner");
      };
      let runtime = test_runtime().expect("bad runtime owner accessor");
      assert_eq!(runtime.provider().identity().profile_id, profile_id);
      let context = runtime.context().expect("bad runtime context");
      let mut receiver_words = [0u64; 5];
      let result = unsafe {
        ShellCommands::try_invoke_debug_command_6a5bf4ede9::<andromeda_common::services::NativeServicesProvider<'static>>(
          receiver_words.as_mut_ptr() as *mut ShellCommands,
          &context,
          std::ptr::null_mut(),
          std::ptr::null_mut()
        )
      };
      assert!(result.is_err(), "wrong ABI/schema must fail before native call");
      let counter =
        unsafe { export::<unsafe extern "system" fn() -> i32>(metadata_a.handle, b"fixture_direct_counter\0") };
      assert_eq!(unsafe { counter() }, 0);
      println!(
        "FAMILY_NEGATIVE_BODY_DONE profile={profile_id} native-counter=0 generated-layout={} shifted-layout={} shifted-offset=8 rejected=true",
        size_of::<ShellCommands>(),
        size_of::<ShiftedShellCommands>()
      );
      adapter.deactivate();
    }
    println!("FAMILY_CACHE_BODY_DONE prepared-call=stale prepared-data=stale prepared-hook=stale cross-build=blocked");
  }
}
