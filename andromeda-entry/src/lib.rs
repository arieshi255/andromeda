mod composition;
mod early_bootstrap;
mod entrypoint;
mod initialization;
#[cfg(feature = "loader")]
pub mod loader;
#[cfg(feature = "proxy-dinput8")]
mod proxy_startup;
mod utils;

use andromeda_common::config::startup_config::StartupStr;
use andromeda_common::config::{
  AndromedaConfig, StartupConfig, create_andromeda_config, get_andromeda_config, get_andromeda_loader_path,
  get_andromeda_log_path
};
use andromeda_common::errors::AndromedaError;
use andromeda_common::logging::{andromeda_file_logging_format, andromeda_stdout_logging_format};
use andromeda_common::utils::win32;
use log::{error, info};
use std::ffi::CString;
use std::ffi::c_void;
use std::fs::OpenOptions;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use windows::Win32::Graphics::Direct3D::{D3D_DRIVER_TYPE, D3D_FEATURE_LEVEL};
use windows::Win32::Graphics::Direct3D11::{D3D11_CREATE_DEVICE_FLAG, ID3D11Device, ID3D11DeviceContext};
use windows::Win32::Graphics::Dxgi::IDXGIAdapter;
use windows::Win32::System::SystemServices::DLL_PROCESS_ATTACH;
use windows::core::{GUID, HRESULT, IUnknown, PCSTR, PCWSTR};
use windows::{Win32::Foundation::*, Win32::System::LibraryLoader::*};

use crate::utils::win32::process::Process;
use andromeda_common::startup;

pub use initialization::AndromedaStatus;

type DirectInput8CreateFn = unsafe extern "system" fn(
  hinst: HINSTANCE,
  dw_version: u32,
  riidltf: *const GUID,
  ppv_out: *mut *mut c_void,
  punk_outer: *mut IUnknown
) -> HRESULT;

static PAYLOAD_LOADED: AtomicBool = AtomicBool::new(false);
static ENTRY_MODULE: AtomicIsize = AtomicIsize::new(0);
static COORDINATOR: initialization::Coordinator = initialization::Coordinator::new();

fn ensure_payload_loaded(config: AndromedaConfig) -> Result<(), initialization::StartupFailure> {
  ensure_payload_loaded_with(config, early_bootstrap::ensure_preload_gate, load_payload_library)
}

fn ensure_payload_loaded_with<Gate, Loader>(
  config: AndromedaConfig,
  gate: Gate,
  load_payload: Loader
) -> Result<(), initialization::StartupFailure>
where
  Gate: FnOnce() -> Result<u32, String>,
  Loader: FnOnce(&str) -> Result<HMODULE, AndromedaError>
{
  if PAYLOAD_LOADED.load(Ordering::Acquire) {
    return Ok(());
  }
  let bootstrap_results =
    gate().map_err(|error| initialization::StartupFailure::new(initialization::ERROR_PRELOAD_GATE, error))?;
  const PAYLOAD_NAME: &str = "andromeda.dll";
  let loader_path = get_andromeda_loader_path(config).map_or(PAYLOAD_NAME.into(), |path| path.join(PAYLOAD_NAME));
  let loader_path = loader_path.to_str().ok_or_else(|| {
    initialization::StartupFailure::new(initialization::ERROR_PAYLOAD_LOAD, "Invalid payload path was specified")
  })?;
  info!("Loader path: {}", loader_path);

  unsafe {
    let payload = load_payload(loader_path)
      .map_err(|error| initialization::StartupFailure::new(initialization::ERROR_PAYLOAD_LOAD, error.to_string()))?;
    let proc = GetProcAddress(
      payload,
      PCSTR(
        CString::new("andromeda_startup_v1")
          .expect("CString had internal null byte present")
          .as_ptr() as *const u8
      )
    )
    .ok_or_else(|| {
      initialization::StartupFailure::new(
        initialization::ERROR_MISSING_PAYLOAD_EXPORT,
        "Payload export andromeda_startup_v1 was not found; matching bootstrap/payload required"
      )
    })?;

    let entrypoint: startup::Entrypoint = std::mem::transmute(proc);
    let process = Process::current();
    let process_name = process
      .base_name()
      .map(|p| p.to_string_lossy().into_owned())
      .unwrap_or_default();

    let process_name = process_name;
    let version = String::new();
    let startup_config = StartupConfig {
      process_name: StartupStr {
        ptr: process_name.as_ptr(),
        len: process_name.len()
      },
      version: StartupStr {
        ptr: version.as_ptr(),
        len: version.len()
      }
    };

    let request = startup::Request::new(startup_config, bootstrap_results);
    let mut acknowledgement = startup::Acknowledgement::default();
    let status = entrypoint(
      &request,
      std::mem::size_of_val(&request) as u32,
      &mut acknowledgement,
      std::mem::size_of::<startup::Acknowledgement>() as u32
    );
    info!("Payload handshake status={status} acknowledgement={acknowledgement:?}");
    if status != startup::OK || !acknowledgement.accepts(&request) {
      return Err(initialization::StartupFailure::new(
        initialization::ERROR_PAYLOAD_REJECTED,
        "Payload handshake failed or returned an invalid acknowledgement"
      ));
    }

    // Keep the payload resident for the lifetime of the process. The payload
    // owns installed hooks and must not be unloaded after a failed init.
    PAYLOAD_LOADED.store(true, Ordering::Release);
  }
  Ok(())
}

fn load_payload_library(path: &str) -> Result<HMODULE, AndromedaError> {
  let wide = win32::widestring(path);
  unsafe {
    LoadLibraryW(PCWSTR::from_raw(wide.as_ptr()))
      .map_err(|err| AndromedaError::IO(format!("Error loading payload: {err}")))
  }
}

struct FileStream {
  file: std::fs::File
}

impl FileStream {
  fn new<S: AsRef<std::path::Path>>(s: S) -> std::io::Result<Self> {
    let file = OpenOptions::new().create(true).append(true).open(s)?;
    Ok(Self { file })
  }
}

impl std::io::Write for FileStream {
  fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
    self.file.write(buf)
  }

  fn flush(&mut self) -> std::io::Result<()> {
    self.file.flush()
  }
}

impl color_backtrace::termcolor::WriteColor for FileStream {
  fn supports_color(&self) -> bool {
    false
  }

  fn set_color(&mut self, _spec: &color_backtrace::termcolor::ColorSpec) -> std::io::Result<()> {
    Ok(())
  }

  fn reset(&mut self) -> std::io::Result<()> {
    Ok(())
  }
}

pub fn init_logger() -> Result<(), AndromedaError> {
  let log_dir = get_andromeda_log_path().unwrap_or_else(|| "logs".into());
  std::fs::create_dir_all(&log_dir)?;

  let log_file = OpenOptions::new()
    .write(true)
    .create(true)
    .truncate(true)
    .open(log_dir.join("Andromeda.Entry.log"))?;

  let logger = fern::Dispatch::new().level(log::LevelFilter::Debug);

  // Output to stdout and files
  let file_config = fern::Dispatch::new()
    .format(andromeda_file_logging_format)
    .chain(log_file);
  let stdout_config = fern::Dispatch::new()
    .format(andromeda_stdout_logging_format)
    .chain(std::io::stdout());

  logger.chain(file_config).chain(stdout_config).apply()?;

  color_backtrace::BacktracePrinter::new().install(FileStream::new(log_dir.join("Andromeda.Entry.log"))?);
  // log_panics::init();

  Ok(())
}

fn run_startup() -> Result<(), initialization::StartupFailure> {
  if let Err(error) = init_logger() {
    eprintln!("Failed to initialize entry logger: {error}");
  }

  let config = match get_andromeda_config() {
    Some(config) => config,
    None => create_andromeda_config().unwrap_or_default()
  };
  ensure_payload_loaded(config).map_err(|failure| {
    error!("Failed to load payload: {}", failure.diagnostic);
    failure
  })
}

#[cfg(test)]
mod tests {
  use super::*;
  use andromeda_common::bootstrap::{BootstrapObservation, EarlyBootstrapAdapter, EarlyBootstrapPlan};
  use std::path::Path;
  use std::sync::atomic::{AtomicIsize, AtomicUsize, Ordering};
  use std::sync::{Arc, Mutex};
  use windows::Win32::System::Threading::{CreateEventW, SetEvent};

  struct TestPlan {
    event: isize,
    installs: Arc<AtomicUsize>
  }

  impl EarlyBootstrapPlan for TestPlan {
    fn install(&self) -> Result<(), String> {
      self.installs.fetch_add(1, Ordering::SeqCst);
      unsafe { SetEvent(HANDLE(self.event as _)).map_err(|error| error.to_string()) }
    }
  }

  struct FixtureAdapter {
    plan: Arc<TestPlan>
  }

  impl EarlyBootstrapAdapter for FixtureAdapter {
    fn id(&self) -> &str {
      "entry.fixture"
    }

    fn prepare(&self, _observation: &BootstrapObservation) -> Result<Option<Arc<dyn EarlyBootstrapPlan>>, String> {
      Ok(Some(self.plan.clone()))
    }
  }

  fn fixture_path() -> String {
    std::env::var("ANDROMEDA_TEST_FIXTURE_DLL").expect("ANDROMEDA_TEST_FIXTURE_DLL must name the compiled fixture DLL")
  }

  fn fixture_event() -> (HANDLE, Vec<u16>) {
    let name = std::env::var("ANDROMEDA_TEST_BOOTSTRAP_READY_EVENT")
      .expect("ANDROMEDA_TEST_BOOTSTRAP_READY_EVENT must name the readiness event");
    let wide = name.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
    let event =
      unsafe { CreateEventW(None, true, false, PCWSTR(wide.as_ptr())).expect("failed to create readiness event") };
    (event, wide)
  }

  unsafe fn fixture_counter(module: HMODULE, symbol: &'static [u8]) -> i32 {
    let proc = GetProcAddress(module, PCSTR(symbol.as_ptr())).expect("fixture counter export was not found");
    let counter: unsafe extern "system" fn() -> i32 = std::mem::transmute(proc);
    counter()
  }

  fn fixture_loaded(path: &str) -> bool {
    let module_name = Path::new(path)
      .file_name()
      .expect("fixture path must include a file name")
      .to_string_lossy();
    let wide = module_name.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
    unsafe { GetModuleHandleW(PCWSTR(wide.as_ptr())).is_ok() }
  }

  #[test]
  fn prerequisite_failure_blocks_the_real_payload_load_boundary() {
    let load_calls = Arc::new(AtomicUsize::new(0));
    let recorder = load_calls.clone();
    let result = ensure_payload_loaded_with(
      AndromedaConfig::default(),
      || Err("synthetic prerequisite failure".to_string()),
      move |_| {
        recorder.fetch_add(1, Ordering::SeqCst);
        Err(AndromedaError::IO("payload boundary reached".to_string()))
      }
    );
    assert!(result.is_err());
    assert_eq!(load_calls.load(Ordering::SeqCst), 0);
  }

  #[test]
  fn successful_prerequisite_reaches_the_payload_load_boundary_once() {
    let load_calls = Arc::new(AtomicUsize::new(0));
    let recorder = load_calls.clone();
    let result = ensure_payload_loaded_with(
      AndromedaConfig::default(),
      || Ok(startup::GATE_COMPLETE | startup::PLAN_NOT_APPLICABLE),
      move |_| {
        recorder.fetch_add(1, Ordering::SeqCst);
        Err(AndromedaError::IO("synthetic payload boundary stop".to_string()))
      }
    );
    assert!(result.is_err());
    assert_eq!(load_calls.load(Ordering::SeqCst), 1);
  }

  #[test]
  fn startup_failure_codes_are_source_typed_not_diagnostic_substrings() {
    let load_error = ensure_payload_loaded_with(
      AndromedaConfig::default(),
      || Ok(startup::GATE_COMPLETE | startup::PLAN_NOT_APPLICABLE),
      |_| Err(AndromedaError::IO("Payload export Early-bootstrap preload".to_string()))
    )
    .unwrap_err();
    assert_eq!(load_error.error_code, initialization::ERROR_PAYLOAD_LOAD);

    let gate_error = ensure_payload_loaded_with(
      AndromedaConfig::default(),
      || Err("generic native gate failure".to_string()),
      |_| Err(AndromedaError::IO("loader must not run".to_string()))
    )
    .unwrap_err();
    assert_eq!(gate_error.error_code, initialization::ERROR_PRELOAD_GATE);
  }

  #[test]
  #[ignore = "run scripts/check-bootstrap-preload.sh"]
  fn real_payload_fixture_loads_after_preload_gate() {
    let fixture = fixture_path();
    assert!(!fixture_loaded(&fixture), "fixture must not already be loaded");
    let (event, _event_name) = fixture_event();
    let installs = Arc::new(AtomicUsize::new(0));
    let gate_calls = Arc::new(AtomicUsize::new(0));
    let loader_calls = Arc::new(AtomicUsize::new(0));
    let module_handle = Arc::new(AtomicIsize::new(0));
    let module_counters = Arc::new(Mutex::new(None::<(i32, i32)>));
    let gate = early_bootstrap::PreloadGate::new();
    let plan = Arc::new(TestPlan {
      event: event.0 as isize,
      installs: installs.clone()
    });
    let adapter = Arc::new(FixtureAdapter { plan });
    let fixture_for_loader = fixture.clone();
    let loader_calls_for_loader = loader_calls.clone();
    let module_handle_for_loader = module_handle.clone();
    let counters_for_loader = module_counters.clone();
    let first = ensure_payload_loaded_with(
      AndromedaConfig::default(),
      || {
        gate_calls.fetch_add(1, Ordering::SeqCst);
        gate
          .ensure(
            BootstrapObservation {
              executable_name: "fixture.exe".to_string(),
              architecture: "amd64".to_string()
            },
            || vec![adapter],
            |plans| {
              for plan in plans {
                plan.install()?;
              }
              Ok(())
            }
          )
          .map(|()| startup::GATE_COMPLETE | startup::PLAN_INSTALLED)
      },
      move |_| {
        loader_calls_for_loader.fetch_add(1, Ordering::SeqCst);
        let module = load_payload_library(&fixture_for_loader)?;
        module_handle_for_loader.store(module.0 as isize, Ordering::SeqCst);
        let load_saw_ready = unsafe { fixture_counter(module, b"load_saw_ready\0") };
        *counters_for_loader.lock().unwrap() = Some((load_saw_ready, -1));
        Ok(module)
      }
    );
    assert!(first.is_ok(), "real fixture payload load failed");
    assert_eq!(gate_calls.load(Ordering::SeqCst), 1);
    assert_eq!(installs.load(Ordering::SeqCst), 1);
    assert_eq!(loader_calls.load(Ordering::SeqCst), 1);
    let module = HMODULE(module_handle.load(Ordering::SeqCst) as _);
    let entry_call_count = unsafe { fixture_counter(module, b"entry_call_count\0") };
    assert_eq!(*module_counters.lock().unwrap(), Some((1, -1)));
    assert_eq!(entry_call_count, 1);
    assert!(PAYLOAD_LOADED.load(Ordering::Acquire));

    let second_gate_calls = gate_calls.clone();
    let second_loader_calls = loader_calls.clone();
    let second = ensure_payload_loaded_with(
      AndromedaConfig::default(),
      move || {
        second_gate_calls.fetch_add(1, Ordering::SeqCst);
        Err("payload gate was retried after success".to_string())
      },
      move |_| {
        second_loader_calls.fetch_add(1, Ordering::SeqCst);
        Err(AndromedaError::IO(
          "payload loader was retried after success".to_string()
        ))
      }
    );
    assert!(second.is_ok());
    assert_eq!(gate_calls.load(Ordering::SeqCst), 1);
    assert_eq!(installs.load(Ordering::SeqCst), 1);
    assert_eq!(loader_calls.load(Ordering::SeqCst), 1);
    assert_eq!(unsafe { fixture_counter(module, b"entry_call_count\0") }, 1);
    assert_eq!(*module_counters.lock().unwrap(), Some((1, -1)));
    unsafe { CloseHandle(event).expect("failed to close readiness event") };
  }

  #[test]
  #[ignore = "run scripts/check-bootstrap-preload.sh"]
  fn prerequisite_failure_never_reaches_real_payload_loader() {
    let fixture = fixture_path();
    assert!(!fixture_loaded(&fixture), "fixture must not already be loaded");
    let loader_calls = Arc::new(AtomicUsize::new(0));
    let gate_calls = Arc::new(AtomicUsize::new(0));
    let fixture_for_loader = fixture.clone();
    let loader_calls_for_loader = loader_calls.clone();
    let result = ensure_payload_loaded_with(
      AndromedaConfig::default(),
      || {
        gate_calls.fetch_add(1, Ordering::SeqCst);
        Err("synthetic prerequisite failure".to_string())
      },
      move |_| {
        loader_calls_for_loader.fetch_add(1, Ordering::SeqCst);
        let _ = load_payload_library(&fixture_for_loader);
        Err(AndromedaError::IO(
          "real payload loader boundary was reached".to_string()
        ))
      }
    );
    assert!(result.is_err());
    assert_eq!(gate_calls.load(Ordering::SeqCst), 1);
    assert_eq!(loader_calls.load(Ordering::SeqCst), 0);
    assert!(!PAYLOAD_LOADED.load(Ordering::Acquire));
    assert!(!fixture_loaded(&fixture));
  }
}

/// Explicitly initialize the entry DLL from outside the loader lock.
///
/// # Safety
/// `reserved` must be null. The caller must invoke this function only after
/// DLL loading has completed and must keep the entry module resident while it
/// and any returned payload-owned hooks are in use.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn AndromedaInitialize(reserved: *mut c_void) -> u32 {
  COORDINATOR.initialize(
    reserved,
    || initialization::pin_entry_module(AndromedaInitialize as *const () as usize),
    run_startup
  )
}

/// Query the explicit entry initialization snapshot.
///
/// # Safety
/// `status` must be null or point to writable, aligned caller-owned storage of
/// exactly `AndromedaStatus` size, initialized with ABI version 1 and size 16.
/// The pointer is never retained.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn AndromedaQueryStatus(status: *mut AndromedaStatus) -> u32 {
  unsafe { COORDINATOR.query(status) }
}

#[unsafe(no_mangle)]
pub extern "system" fn DllMain(
  hinst: windows::Win32::Foundation::HINSTANCE,
  reason: u32,
  _reserved: *mut std::ffi::c_void
) -> i32 {
  if reason == DLL_PROCESS_ATTACH {
    ENTRY_MODULE.store(hinst.0 as isize, Ordering::Release);
    unsafe {
      let _ = DisableThreadLibraryCalls(hinst.into());
    }
  }
  1
}

// DirectInput8Create=FORWARDER_DirectInput8Create		@1
// D3D11CreateDevice=FORWARDER_D3D11CreateDevice		@5
// CreateDXGIFactory=FORWARDER_CreateDXGIFactory		@10
// CreateDXGIFactory1=FORWARDER_CreateDXGIFactory1		@11
// CreateDXGIFactory2=FORWARDER_CreateDXGIFactory2		@12
