//! External C11/C++17 consumers of the published generated FFXIV table.

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
mod windows {
  use super::super::factory_runtime_tests::external_fixture::{
    fixture_catalog, load_fixture_directory, missing_catalog, run_one_with_session
  };
  use andromeda_abi::native::AnNativeValueV1;
  use andromeda_abi::{AnHeader, AnHostV1, AnStatus};
  use andromeda_common::adapters::{InterfaceProvider, SessionAccess};
  use andromeda_common::services::CommonServices;
  use std::ffi::c_void;
  use std::mem::size_of;
  use std::sync::Arc;
  use windows::Win32::Foundation::HMODULE;
  use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
  use windows::core::{PCSTR, PCWSTR};

  #[repr(C)]
  #[derive(Clone, Copy)]
  struct ClientResult {
    query_wrong_name: AnStatus,
    query_wrong_major: AnStatus,
    query_wrong_minor: AnStatus,
    query_short_table: AnStatus,
    open_wrong_schema: AnStatus,
    describe_status: AnStatus,
    copy_status: AnStatus,
    copied: u64,
    direct: AnNativeValueV1,
    virtual_result: AnNativeValueV1,
    static_result: AnNativeValueV1,
    bool_positive: AnStatus,
    bool_zero: AnStatus,
    bool_one: AnStatus,
    bool_invalid: AnStatus,
    bool_zero_result: AnNativeValueV1,
    bool_one_result: AnNativeValueV1,
    bool_result: AnNativeValueV1,
    record: [u8; 36],
    wrong_contract: AnStatus,
    wrong_tag: AnStatus,
    wrong_count: AnStatus,
    wrong_reserved: AnStatus,
    unknown_binding: AnStatus,
    wrong_context: AnStatus,
    cross_session: AnStatus,
    closed_context: AnStatus,
    callback_statuses: [AnStatus; 7]
  }

  impl Default for ClientResult {
    fn default() -> Self {
      Self {
        query_wrong_name: 0,
        query_wrong_major: 0,
        query_wrong_minor: 0,
        query_short_table: 0,
        open_wrong_schema: 0,
        describe_status: 0,
        copy_status: 0,
        copied: 0,
        direct: AnNativeValueV1::default(),
        virtual_result: AnNativeValueV1::default(),
        static_result: AnNativeValueV1::default(),
        bool_positive: 0,
        bool_zero: 0,
        bool_one: 0,
        bool_invalid: 0,
        bool_zero_result: AnNativeValueV1::default(),
        bool_one_result: AnNativeValueV1::default(),
        bool_result: AnNativeValueV1::default(),
        record: [0; 36],
        wrong_contract: 0,
        wrong_tag: 0,
        wrong_count: 0,
        wrong_reserved: 0,
        unknown_binding: 0,
        wrong_context: 0,
        cross_session: 0,
        closed_context: 0,
        callback_statuses: [0; 7]
      }
    }
  }

  #[repr(C)]
  #[derive(Clone, Copy)]
  struct ClientStaticResult {
    status: AnStatus,
    copy_status: AnStatus,
    copied: u64,
    value: AnNativeValueV1,
    record: [u8; 36]
  }

  impl Default for ClientStaticResult {
    fn default() -> Self {
      Self {
        status: 0,
        copy_status: 0,
        copied: 0,
        value: AnNativeValueV1::default(),
        record: [0; 36]
      }
    }
  }

  struct TestSession {
    allowed: usize
  }

  impl SessionAccess for TestSession {
    fn validate(&self, session: *mut c_void) -> Result<u64, AnStatus> {
      if session as usize == self.allowed {
        Ok(1)
      } else {
        Err(andromeda_abi::AN_STATUS_REVOKED)
      }
    }
  }

  struct QueryState {
    provider: Option<Arc<dyn InterfaceProvider>>
  }

  unsafe extern "C" fn query_interface(
    session: *mut c_void,
    name: andromeda_abi::AnStr,
    requested_major: u32,
    min_minor: u32,
    min_size: u32,
    output: *mut *const c_void
  ) -> AnStatus {
    if output.is_null() {
      return andromeda_abi::AN_STATUS_INVALID_ARGUMENT;
    }
    unsafe { *output = std::ptr::null() };
    if name.ptr.is_null() || name.len != "game.ffxiv.native".len() as u64 {
      return andromeda_abi::AN_STATUS_NOT_FOUND;
    }
    let name_bytes = unsafe { std::slice::from_raw_parts(name.ptr, name.len as usize) };
    if name_bytes != b"game.ffxiv.native" {
      return andromeda_abi::AN_STATUS_NOT_FOUND;
    }
    if requested_major != 1 || min_minor > 0 {
      return andromeda_abi::AN_STATUS_VERSION;
    }
    let state = unsafe { &*(session as *const QueryState) };
    let Some(provider) = state.provider.as_ref() else {
      return andromeda_abi::AN_STATUS_NOT_READY;
    };
    let table = match provider.resolve(session) {
      Ok(table) => table,
      Err(status) => return status
    };
    if min_size > table.header().struct_size {
      return andromeda_abi::AN_STATUS_BUFFER_TOO_SMALL;
    }
    unsafe { *output = table.as_ptr() };
    andromeda_abi::AN_OK
  }

  unsafe fn export<T: Copy>(module: u64, name: &'static [u8]) -> T {
    let proc = unsafe { GetProcAddress(HMODULE(module as *mut c_void), PCSTR(name.as_ptr())) }
      .unwrap_or_else(|| panic!("missing export: {}", String::from_utf8_lossy(name)));
    unsafe { std::mem::transmute_copy(&proc) }
  }

  unsafe fn load_client(directory: &str, name: &str) -> HMODULE {
    let path = format!(r"{directory}\{name}.dll");
    let wide = path.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
    unsafe { LoadLibraryW(PCWSTR(wide.as_ptr())).expect("C client DLL") }
  }

  fn host_for(session: *mut QueryState) -> AnHostV1 {
    let host = AnHostV1 {
      header: AnHeader {
        struct_size: size_of::<AnHostV1>() as u32,
        major: 1,
        minor: 0
      },
      session_context: session.cast(),
      log: None,
      query_interface: Some(query_interface)
    };
    host
  }

  fn assert_result(result: &ClientResult, build: u32) {
    assert_eq!(result.query_wrong_name, andromeda_abi::AN_STATUS_NOT_FOUND);
    assert_eq!(result.query_wrong_major, andromeda_abi::AN_STATUS_VERSION);
    assert_eq!(result.query_wrong_minor, andromeda_abi::AN_STATUS_VERSION);
    assert_eq!(result.query_short_table, andromeda_abi::AN_STATUS_BUFFER_TOO_SMALL);
    assert_eq!(result.open_wrong_schema, andromeda_abi::AN_STATUS_VERSION);
    assert_eq!(result.describe_status, andromeda_abi::AN_OK);
    assert_eq!(result.direct.kind, andromeda_ffxiv_api::c_api::VALUE_I32);
    assert_eq!(result.direct.bits as i32, 1000 * build as i32 + 1);
    assert_eq!(result.virtual_result.kind, andromeda_ffxiv_api::c_api::VALUE_ADDRESS);
    assert_ne!(result.virtual_result.bits, 0);
    assert_eq!(result.static_result.kind, andromeda_ffxiv_api::c_api::VALUE_ADDRESS);
    assert_eq!(result.bool_positive, andromeda_abi::AN_OK);
    assert_eq!(result.bool_zero, andromeda_abi::AN_OK);
    assert_eq!(result.bool_one, andromeda_abi::AN_OK);
    assert_eq!(result.bool_invalid, andromeda_abi::AN_STATUS_INVALID_ARGUMENT);
    assert_eq!(result.bool_zero_result.kind, andromeda_ffxiv_api::c_api::VALUE_U8);
    assert_eq!(result.bool_zero_result.bits, 0);
    assert_eq!(result.bool_one_result.kind, andromeda_ffxiv_api::c_api::VALUE_U8);
    assert_eq!(result.bool_one_result.bits, 1);
    assert_eq!(result.bool_result.kind, andromeda_ffxiv_api::c_api::VALUE_U8);
    assert_eq!(result.bool_result.bits, 1);
    assert_eq!(result.copy_status, andromeda_abi::AN_OK);
    assert_eq!(result.copied, 36);
    assert_eq!(result.wrong_contract, andromeda_abi::AN_STATUS_VERSION);
    assert_eq!(result.wrong_tag, andromeda_abi::AN_STATUS_INVALID_ARGUMENT);
    assert_eq!(result.wrong_count, andromeda_abi::AN_STATUS_INVALID_ARGUMENT);
    assert_eq!(result.wrong_reserved, andromeda_abi::AN_STATUS_INVALID_ARGUMENT);
    assert_eq!(result.unknown_binding, andromeda_abi::AN_STATUS_NOT_FOUND);
    assert_eq!(result.wrong_context, andromeda_abi::AN_STATUS_STALE);
    assert_eq!(result.cross_session, andromeda_abi::AN_STATUS_REVOKED);
    assert_eq!(result.closed_context, andromeda_abi::AN_STATUS_STALE);
    assert!(
      result
        .callback_statuses
        .iter()
        .all(|status| *status == andromeda_abi::AN_STATUS_UNSUPPORTED)
    );
  }

  #[test]
  #[ignore = "requires two independently built factory DLLs, C11/C++17 client DLLs, and Wine"]
  fn c_and_cpp_clients_execute_factory_profiles() {
    let (_factory_guards, directory) = load_fixture_directory();
    let services = CommonServices::new();
    let (metadata_a, _) = services
      .open_module_retained(0xF1A, "factory-1.dll")
      .expect("fixture A");
    let (metadata_b, _) = services
      .open_module_retained(0xF1B, "factory-2.dll")
      .expect("fixture B");
    assert_ne!(metadata_a.sha256, metadata_b.sha256);
    let catalog = fixture_catalog(metadata_a, metadata_b);

    for (client_name, client_file) in [("C11", "client-c"), ("C++17", "client-cpp")] {
      let selected_file = if client_name == "C11" && std::env::var_os("FFXIV_C_CLIENT_MUTANT").is_some() {
        "client-c-mutant"
      } else {
        client_file
      };
      let client_module = unsafe { load_client(&directory, selected_file) };
      let reset = unsafe { export::<unsafe extern "C" fn()>(client_module.0 as u64, b"andromeda_c_client_reset\0") };
      let run = unsafe {
        export::<unsafe extern "C" fn(*const AnHostV1, *mut c_void, u64, u64, u64, u64, *mut ClientResult) -> i32>(
          client_module.0 as u64,
          b"andromeda_c_client_cache\0"
        )
      };
      let static_probe = unsafe {
        export::<unsafe extern "C" fn(*mut ClientStaticResult) -> i32>(
          client_module.0 as u64,
          b"andromeda_c_client_static_probe\0"
        )
      };
      let after_deactivate = unsafe {
        export::<unsafe extern "C" fn(*const AnHostV1, *mut AnStatus, *mut AnStatus) -> i32>(
          client_module.0 as u64,
          b"andromeda_c_client_after_deactivate\0"
        )
      };
      for (build, metadata, version) in [(1u32, metadata_a, "fixture-a"), (2, metadata_b, "fixture-b")] {
        unsafe { reset() };
        let session_context = Box::into_raw(Box::new(QueryState { provider: None }));
        let sessions: Arc<dyn SessionAccess> = Arc::new(TestSession {
          allowed: session_context as usize
        });
        let (adapter, _runtime) = run_one_with_session(&services, catalog, version, metadata, build, sessions);
        let publication = adapter
          .interfaces()
          .into_iter()
          .find(|publication| publication.namespace == "game.ffxiv.native")
          .expect("factory native publication");
        unsafe { (*session_context).provider = Some(publication.provider) };
        let host = host_for(session_context);
        let foreign = 2usize as *mut c_void;
        let mut receiver_words = [0u64; 5];
        let mut vtable = [0u64; 4];
        let setup_vtable =
          unsafe { export::<unsafe extern "system" fn(*mut u64, u32)>(metadata.handle, b"fixture_setup_vtable\0") };
        let fixture_reset = unsafe { export::<unsafe extern "system" fn()>(metadata.handle, b"fixture_reset\0") };
        unsafe { fixture_reset() };
        unsafe { setup_vtable(vtable.as_mut_ptr(), if build == 1 { 0 } else { 3 }) };
        let mut object = [0u64; 1];
        object[0] = vtable.as_mut_ptr() as u64;
        let mut result = ClientResult::default();
        let code = unsafe {
          run(
            &host,
            foreign,
            receiver_words.as_mut_ptr() as u64,
            0x11,
            0x22,
            object.as_mut_ptr() as u64,
            &mut result
          )
        };
        assert_eq!(code, 0, "{client_name} client failed to run");
        assert_result(&result, build);
        assert_eq!(unsafe { receiver_words[0] as u32 }, build);
        assert_eq!(unsafe { receiver_words[0] >> 32 }, 1);
        let last_message =
          unsafe { export::<unsafe extern "system" fn() -> u64>(metadata.handle, b"fixture_last_message\0") };
        let last_ui = unsafe { export::<unsafe extern "system" fn() -> u64>(metadata.handle, b"fixture_last_ui\0") };
        let last_flags =
          unsafe { export::<unsafe extern "system" fn() -> u32>(metadata.handle, b"fixture_last_flags\0") };
        assert_eq!(unsafe { last_message() }, 0x11);
        assert_eq!(unsafe { last_ui() }, 0x22);
        assert_eq!(unsafe { last_flags() }, 0xa0);
        assert_eq!(result.virtual_result.bits, object.as_mut_ptr() as u64);
        let direct_counter =
          unsafe { export::<unsafe extern "system" fn() -> i32>(metadata.handle, b"fixture_direct_counter\0") };
        let virtual_counter =
          unsafe { export::<unsafe extern "system" fn() -> i32>(metadata.handle, b"fixture_virtual_counter\0") };
        assert_eq!(
          unsafe { direct_counter() },
          1,
          "{client_name} invalid calls changed direct counter"
        );
        assert_eq!(
          unsafe { virtual_counter() },
          1,
          "{client_name} invalid calls changed virtual counter"
        );
        let bool_counter =
          unsafe { export::<unsafe extern "system" fn() -> i32>(metadata.handle, b"fixture_bool_direct_counter\0") };
        let last_bool =
          unsafe { export::<unsafe extern "system" fn() -> u32>(metadata.handle, b"fixture_last_bool_value\0") };
        assert_eq!(
          unsafe { bool_counter() },
          2,
          "invalid bool input changed native counter"
        );
        assert_eq!(unsafe { last_bool() }, 1);

        let set_slot =
          unsafe { export::<unsafe extern "system" fn(u64)>(metadata.handle, b"fixture_set_macro_slot\0") };
        let original_address = result.static_result.bits;
        let mut probe = ClientStaticResult::default();
        if build == 2 {
          unsafe { set_slot(0) };
          assert_eq!(unsafe { static_probe(&mut probe) }, 0);
          assert_eq!(probe.status, andromeda_abi::AN_OK);
          assert_eq!(probe.value.kind, andromeda_ffxiv_api::c_api::VALUE_ADDRESS);
          assert_eq!(probe.value.bits, 0);
          assert_eq!(probe.copied, 0);
        }
        unsafe { set_slot(original_address) };
        assert_eq!(unsafe { static_probe(&mut probe) }, 0);
        assert_eq!(probe.status, andromeda_abi::AN_OK);
        assert_eq!(probe.value.bits, original_address);
        assert_eq!(probe.copy_status, andromeda_abi::AN_OK);
        assert_eq!(probe.copied, 36);
        assert_eq!(&probe.record, &result.record);
        let mut expected_record = [0u8; 36];
        for index in 0..9 {
          let value = if index == 0 {
            i32::try_from(build * 100).unwrap() + 1001
          } else if index == 1 {
            (build * 100 + 1 + 2000 + 0xa0) as i32
          } else {
            i32::try_from(build * 100).unwrap() + i32::try_from(index).unwrap()
          };
          expected_record[index * 4..index * 4 + 4].copy_from_slice(&value.to_le_bytes());
        }
        assert_eq!(probe.record, expected_record);

        let mut query_status = 0;
        let mut invoke_status = 0;
        adapter.deactivate();
        assert_eq!(
          unsafe { after_deactivate(&host, &mut query_status, &mut invoke_status) },
          0
        );
        assert_eq!(query_status, andromeda_abi::AN_STATUS_STALE);
        assert_eq!(invoke_status, andromeda_abi::AN_STATUS_STALE);
      }

      for (build, metadata) in [(1u32, metadata_a), (2u32, metadata_b)] {
        let reset = unsafe { export::<unsafe extern "system" fn()>(metadata.handle, b"fixture_reset\0") };
        unsafe { reset() };
        let session_context = Box::into_raw(Box::new(QueryState { provider: None }));
        let sessions: Arc<dyn SessionAccess> = Arc::new(TestSession {
          allowed: session_context as usize
        });
        let (adapter, _runtime) = run_one_with_session(
          &services,
          missing_catalog(metadata),
          "fixture-missing-direct",
          metadata,
          build,
          sessions
        );
        let publication = adapter
          .interfaces()
          .into_iter()
          .find(|publication| publication.namespace == "game.ffxiv.native")
          .expect("missing-profile native publication");
        unsafe { (*session_context).provider = Some(publication.provider) };
        let host = host_for(session_context);
        let probe = unsafe {
          export::<unsafe extern "C" fn(*const AnHostV1, u64, *mut ClientResult) -> i32>(
            client_module.0 as u64,
            b"andromeda_c_client_missing_profile\0"
          )
        };
        let mut result = ClientResult::default();
        assert_eq!(unsafe { probe(&host, 0, &mut result) }, 0);
        assert_eq!(result.bool_positive, andromeda_abi::AN_STATUS_NOT_READY);
        assert_eq!(result.unknown_binding, andromeda_abi::AN_STATUS_NOT_FOUND);
        let bool_counter =
          unsafe { export::<unsafe extern "system" fn() -> i32>(metadata.handle, b"fixture_bool_direct_counter\0") };
        assert_eq!(
          unsafe { bool_counter() },
          0,
          "missing route changed native bool counter"
        );
        adapter.deactivate();
      }
    }
  }
}
