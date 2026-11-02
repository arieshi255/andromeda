//! External-DLL verification for the FFXIV clock example.
//!
//! This is intentionally one ignored test.  The driver builds the two C
//! fixture images and the actual example DLL, then runs this test under Wine.
//! The game table is never described or fabricated here: it is obtained from
//! the real adapter factory publication for the retained fixture module.

use crate::factory_runtime_tests::external_fixture::{
  fixture_catalog, load_fixture_directory, missing_catalog, run_one
};
use andromeda_abi::native::AnNativeApiV1;
use andromeda_abi::{
  AnHeader, AnHostV1, AnPluginV1, AnStatus, AnStr, AnUiV1, ABI_MAJOR, ABI_MINOR, AN_OK, AN_STATUS_INVALID_ARGUMENT,
  AN_STATUS_NOT_FOUND, AN_STATUS_VERSION
};
use andromeda_common::adapters::InterfaceProvider;
use andromeda_common::services::CommonServices;
use std::ffi::c_void;
use std::mem::size_of;
use std::ptr;
use std::sync::{Arc, Mutex, OnceLock};
use windows::core::{PCSTR, PCWSTR};
use windows::Win32::Foundation::HMODULE;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

const GAME_NAMESPACE: &[u8] = b"game.ffxiv.native";
const UI_NAMESPACE: &[u8] = b"ui.immediate";
const TM_BYTES: usize = 36;

#[derive(Default)]
struct UiCapture {
  panels: usize,
  labels: Vec<String>,
  buttons: usize,
  logs: Vec<String>
}

static UI_CAPTURE: OnceLock<Mutex<UiCapture>> = OnceLock::new();

fn capture() -> &'static Mutex<UiCapture> {
  UI_CAPTURE.get_or_init(|| Mutex::new(UiCapture::default()))
}

fn clear_capture() {
  *capture().lock().expect("clock UI capture") = UiCapture::default();
}

fn captured_labels() -> Vec<String> {
  capture().lock().expect("clock UI capture").labels.clone()
}

fn captured_count() -> usize {
  let capture = capture().lock().expect("clock UI capture");
  capture.panels + capture.labels.len() + capture.buttons
}

fn captured_logs() -> Vec<String> {
  capture().lock().expect("clock UI capture").logs.clone()
}

fn contains_text(needle: &str) -> bool {
  let needle = needle.to_ascii_lowercase();
  captured_labels()
    .into_iter()
    .any(|label| label.to_ascii_lowercase().contains(&needle))
}

#[track_caller]
fn assert_clock(clock: &str) {
  assert!(
    clock.len() == 8 && clock.as_bytes()[2] == b':' && clock.as_bytes()[5] == b':',
    "{clock:?}"
  );
  assert!(
    contains_text(clock),
    "clock label {clock:?} was not emitted: labels={:?}, logs={:?}",
    captured_labels(),
    captured_logs()
  );
}

fn assert_unavailable() {
  assert!(
    contains_text("unavailable"),
    "missing unavailable status: {:?}",
    captured_labels()
  );
}

fn an_str(value: AnStr) -> Option<String> {
  if value.ptr.is_null() {
    return if value.len == 0 { Some(String::new()) } else { None };
  }
  let len = usize::try_from(value.len).ok()?;
  let bytes = unsafe { std::slice::from_raw_parts(value.ptr, len) };
  Some(String::from_utf8_lossy(bytes).into_owned())
}

unsafe extern "C" fn log_message(_context: *mut c_void, level: u32, message: AnStr) -> AnStatus {
  let Some(message) = an_str(message) else {
    return AN_STATUS_INVALID_ARGUMENT;
  };
  capture()
    .lock()
    .expect("clock UI capture")
    .logs
    .push(format!("{level}:{message}"));
  AN_OK
}

unsafe extern "C" fn panel(
  frame: u64,
  scope: u64,
  _id: u64,
  _title: AnStr,
  body: Option<andromeda_abi::AnUiScopeFn>,
  user: *mut c_void
) -> AnStatus {
  capture().lock().expect("clock UI capture").panels += 1;
  let Some(body) = body else {
    return AN_STATUS_INVALID_ARGUMENT;
  };
  unsafe { body(frame, scope + 1, user) }
}

unsafe extern "C" fn label(_frame: u64, _scope: u64, text: AnStr) -> AnStatus {
  let Some(text) = an_str(text) else {
    return AN_STATUS_INVALID_ARGUMENT;
  };
  capture().lock().expect("clock UI capture").labels.push(text);
  AN_OK
}

unsafe extern "C" fn button(_frame: u64, _scope: u64, _id: u64, _text: AnStr, clicked: *mut u8) -> AnStatus {
  if clicked.is_null() {
    return AN_STATUS_INVALID_ARGUMENT;
  }
  unsafe { *clicked = 0 };
  capture().lock().expect("clock UI capture").buttons += 1;
  AN_OK
}

unsafe extern "C" fn checkbox(_frame: u64, _scope: u64, _id: u64, _text: AnStr, value: *mut u8) -> AnStatus {
  if value.is_null() {
    return AN_STATUS_INVALID_ARGUMENT;
  }
  AN_OK
}

unsafe extern "C" fn slider(
  _frame: u64,
  _scope: u64,
  _id: u64,
  _text: AnStr,
  value: *mut f32,
  min: f32,
  max: f32
) -> AnStatus {
  if value.is_null() || !min.is_finite() || !max.is_finite() || min > max {
    return AN_STATUS_INVALID_ARGUMENT;
  }
  unsafe { *value = min };
  AN_OK
}

static UI: AnUiV1 = AnUiV1 {
  header: AnHeader {
    struct_size: size_of::<AnUiV1>() as u32,
    major: ABI_MAJOR,
    minor: ABI_MINOR
  },
  panel: Some(panel),
  label: Some(label),
  button: Some(button),
  checkbox: Some(checkbox),
  slider_f32: Some(slider),
  panel_ex: None,
  input_text: None
};

struct HostState {
  native: Option<Arc<dyn InterfaceProvider>>,
  ui: bool,
  queries: Mutex<Vec<String>>
}

fn name_matches(value: AnStr, expected: &[u8]) -> bool {
  let Some(value) = an_str(value) else {
    return false;
  };
  value.as_bytes() == expected
}

unsafe extern "C" fn query_interface(
  context: *mut c_void,
  name: AnStr,
  requested_major: u32,
  min_minor: u32,
  min_size: u32,
  out_table: *mut *const c_void
) -> AnStatus {
  if context.is_null() || out_table.is_null() || requested_major != 1 || min_minor > 0 {
    return AN_STATUS_NOT_FOUND;
  }
  unsafe { *out_table = ptr::null() };
  let state = unsafe { &*(context.cast::<HostState>()) };
  if let Some(name) = an_str(name) {
    state.queries.lock().expect("clock query log").push(name);
  }
  if name_matches(name, UI_NAMESPACE) {
    if !state.ui || min_size > size_of::<AnUiV1>() as u32 {
      return AN_STATUS_NOT_FOUND;
    }
    unsafe { *out_table = (&UI as *const AnUiV1).cast() };
    return AN_OK;
  }
  if !name_matches(name, GAME_NAMESPACE) {
    return AN_STATUS_NOT_FOUND;
  }
  let Some(provider) = &state.native else {
    return AN_STATUS_NOT_FOUND;
  };
  let table = match provider.resolve(context) {
    Ok(table) => table,
    Err(status) => {
      return status;
    }
  };
  let header = table.header();
  if header.major != 1 || header.struct_size < min_size {
    return AN_STATUS_VERSION;
  }
  if min_size > size_of::<AnNativeApiV1>() as u32 {
    return AN_STATUS_VERSION;
  }
  unsafe { *out_table = table.as_ptr() };
  AN_OK
}

fn host(state: &HostState) -> AnHostV1 {
  AnHostV1 {
    header: AnHeader {
      struct_size: size_of::<AnHostV1>() as u32,
      major: ABI_MAJOR,
      minor: ABI_MINOR
    },
    session_context: (state as *const HostState).cast_mut().cast(),
    log: Some(log_message),
    query_interface: Some(query_interface)
  }
}

unsafe fn export<T: Copy>(module: HMODULE, name: &'static [u8]) -> T {
  let symbol = unsafe { GetProcAddress(module, PCSTR(name.as_ptr())) }.expect("fixture export");
  unsafe { std::mem::transmute_copy(&symbol) }
}

unsafe fn plugin_entry(
  module: HMODULE
) -> unsafe extern "system" fn(u32, *const AnHeader, *mut c_void, u32) -> AnStatus {
  unsafe { export(module, b"andromeda_plugin_entry\0") }
}

unsafe fn load_plugin() -> HMODULE {
  let path = std::env::var("FFXIV_CLOCK_PLUGIN_DLL").expect("FFXIV_CLOCK_PLUGIN_DLL");
  let wide = path.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
  unsafe { LoadLibraryW(PCWSTR(wide.as_ptr())).expect("clock plugin DLL") }
}

fn run_plugin_once<F>(module: HMODULE, state: &HostState, mut frames: F)
where
  F: FnMut(AnPluginV1)
{
  let host = host(state);
  let entry = unsafe { plugin_entry(module) };
  let mut plugin = AnPluginV1::default();
  let status = unsafe {
    entry(
      ABI_MAJOR,
      &host.header,
      (&mut plugin as *mut AnPluginV1).cast(),
      size_of::<AnPluginV1>() as u32
    )
  };
  assert_eq!(status, AN_OK, "plugin entry negotiation");
  assert_eq!(plugin.header.major, ABI_MAJOR);
  assert!(plugin.start.is_some() && plugin.frame.is_some() && plugin.stop.is_some());
  assert_eq!(
    unsafe { plugin.start.expect("plugin start")(plugin.plugin_context, &host) },
    AN_OK
  );
  frames(plugin);
  assert_eq!(
    unsafe { plugin.stop.expect("plugin stop")(plugin.plugin_context, 0) },
    AN_OK
  );
  let count = captured_count();
  let late = unsafe { plugin.frame.expect("plugin frame")(plugin.plugin_context, 99, 100) };
  assert_ne!(late, AN_OK, "frame after stop unexpectedly succeeded");
  assert_eq!(captured_count(), count, "frame after stop reached UI callbacks");
}

fn seed_tm(services: &CommonServices, address: u64, values: [i32; 9]) {
  let mut bytes = [0u8; TM_BYTES];
  for (slot, value) in values.into_iter().enumerate() {
    bytes[slot * 4..slot * 4 + 4].copy_from_slice(&value.to_le_bytes());
  }
  let result = unsafe { services.write(address, bytes.as_ptr(), bytes.len() as u64) };
  assert_eq!(result, (AN_OK, TM_BYTES as u64), "fixture Tm seed");
}

fn expected_time(values: [i32; 9]) -> String {
  format!("{:02}:{:02}:{:02}", values[2], values[1], values[0])
}

fn fixture_slot(module: HMODULE, value: u64) {
  let setter = unsafe { export::<unsafe extern "system" fn(u64)>(module, b"fixture_set_macro_slot\0") };
  unsafe { setter(value) };
}

#[test]
#[ignore = "requires the independently built clock DLL, C fixture pair, and Wine"]
fn compiled_clock_dll_uses_real_factory_and_fails_closed() {
  let (fixture_guards, _directory) = load_fixture_directory();
  let plugin = unsafe { load_plugin() };
  let services = CommonServices::new();
  let (metadata_a, _retained_a) = services
    .open_module_retained(0xF1A, "factory-1.dll")
    .expect("fixture A module");
  let (metadata_b, _retained_b) = services
    .open_module_retained(0xF1B, "factory-2.dll")
    .expect("fixture B module");
  assert_ne!(metadata_a.sha256, metadata_b.sha256, "fixture fingerprints must differ");
  let catalog = fixture_catalog(metadata_a, metadata_b);

  for (build, metadata, valid, changed) in [
    (
      1u32,
      metadata_a,
      [7, 8, 9, 1, 2, 123, 0, 0, 0],
      [10, 11, 12, 1, 2, 123, 0, 0, 0]
    ),
    (
      2u32,
      metadata_b,
      [17, 18, 19, 1, 2, 123, 0, 0, 0],
      [20, 21, 22, 1, 2, 123, 0, 0, 0]
    )
  ] {
    let (adapter, runtime) = run_one(
      &services,
      catalog,
      if build == 1 { "fixture-a" } else { "fixture-b" },
      metadata,
      build
    );
    let provider = adapter
      .interfaces()
      .into_iter()
      .find(|publication| publication.namespace == "game.ffxiv.native")
      .expect("real factory native publication")
      .provider;
    let published = provider.resolve(ptr::null_mut()).expect("real native table");
    let published_api = unsafe { &*(published.as_ptr().cast::<AnNativeApiV1>()) };
    assert_eq!(published_api.schema, andromeda_ffxiv_api::c_api::SCHEMA);
    let mut published_context = 0;
    assert_eq!(
      unsafe {
        (published_api.open.expect("native open"))(
          ptr::null_mut(),
          published_api.interface_token,
          &andromeda_ffxiv_api::c_api::SCHEMA,
          &mut published_context
        )
      },
      AN_OK
    );
    assert_eq!(
      unsafe {
        (published_api.close.expect("native close"))(ptr::null_mut(), published_api.interface_token, published_context)
      },
      AN_OK
    );
    let context = runtime.context().expect("factory runtime context");
    let address = unsafe {
      andromeda_ffxiv_api::native::component::text::MacroDecoder::get_macro_time_e061c7b55e::<
        andromeda_common::services::NativeServicesProvider<'static>
      >(&context)
    }
    .expect("generated GetMacroTime accessor")
    .expect("fixture macro storage");
    let address = address.address();
    seed_tm(&services, address, valid);
    clear_capture();
    let host_state = HostState {
      native: Some(provider.clone()),
      ui: true,
      queries: Mutex::new(Vec::new())
    };
    run_plugin_once(plugin, &host_state, |plugin| {
      assert!(
        host_state
          .queries
          .lock()
          .expect("clock query log")
          .iter()
          .any(|query| query == "game.ffxiv.native"),
        "plugin did not query the optional native interface: {:?}",
        host_state.queries.lock().expect("clock query log")
      );
      assert_eq!(
        unsafe { plugin.frame.expect("plugin frame")(plugin.plugin_context, 11, 20) },
        AN_OK
      );
      assert_clock(&expected_time(valid));
      seed_tm(&services, address, changed);
      clear_capture();
      assert_eq!(
        unsafe { plugin.frame.expect("plugin frame")(plugin.plugin_context, 12, 21) },
        AN_OK
      );
      assert_clock(&expected_time(changed));
      assert!(
        !contains_text(&expected_time(valid)),
        "stale time remained in changed frame"
      );

      let invalid = [7, 8, 99, 1, 2, 123, 0, 0, 0];
      seed_tm(&services, address, invalid);
      clear_capture();
      assert_eq!(
        unsafe { plugin.frame.expect("plugin frame")(plugin.plugin_context, 13, 22) },
        AN_OK
      );
      assert_unavailable();
      assert!(!contains_text(&expected_time(changed)), "invalid Tm reused old time");

      if build == 2 {
        fixture_slot(fixture_guards[1], 0);
        clear_capture();
        assert_eq!(
          unsafe { plugin.frame.expect("plugin frame")(plugin.plugin_context, 14, 23) },
          AN_OK
        );
        assert_unavailable();
        fixture_slot(fixture_guards[1], 1);
        clear_capture();
        assert_eq!(
          unsafe { plugin.frame.expect("plugin frame")(plugin.plugin_context, 15, 24) },
          AN_OK
        );
        assert_unavailable();
        fixture_slot(fixture_guards[1], address);
        seed_tm(&services, address, valid);
        clear_capture();
        assert_eq!(
          unsafe { plugin.frame.expect("plugin frame")(plugin.plugin_context, 16, 25) },
          AN_OK
        );
        assert_clock(&expected_time(valid));
      }

      // The plugin may retain the table and its native context, but the
      // factory owner must revoke both cached and newly resolved calls.
      adapter.deactivate();
      clear_capture();
      assert_eq!(
        unsafe { plugin.frame.expect("plugin frame")(plugin.plugin_context, 17, 26) },
        AN_OK
      );
      assert_unavailable();
    });
    assert!(
      host_state
        .queries
        .lock()
        .expect("clock query log")
        .iter()
        .any(|query| query == "game.ffxiv.native"),
      "plugin did not query the optional native interface: {:?}",
      host_state.queries.lock().expect("clock query log")
    );
  }

  let (no_interface_adapter, _runtime) = run_one(&services, catalog, "fixture-a", metadata_a, 1);
  clear_capture();
  run_plugin_once(
    plugin,
    &HostState {
      native: None,
      ui: true,
      queries: Mutex::new(Vec::new())
    },
    |plugin| {
      assert_eq!(
        unsafe { plugin.frame.expect("plugin frame")(plugin.plugin_context, 21, 30) },
        AN_OK
      );
      assert_unavailable();
    }
  );
  no_interface_adapter.deactivate();

  let missing = missing_catalog(metadata_a);
  let (missing_adapter, _missing_runtime) = run_one(&services, missing, "fixture-missing-direct", metadata_a, 1);
  clear_capture();
  let missing_provider = missing_adapter
    .interfaces()
    .into_iter()
    .find(|publication| publication.namespace == "game.ffxiv.native")
    .expect("missing-profile publication")
    .provider;
  run_plugin_once(
    plugin,
    &HostState {
      native: Some(missing_provider),
      ui: true,
      queries: Mutex::new(Vec::new())
    },
    |plugin| {
      assert_eq!(
        unsafe { plugin.frame.expect("plugin frame")(plugin.plugin_context, 22, 31) },
        AN_OK
      );
      assert_unavailable();
    }
  );
  missing_adapter.deactivate();
}
