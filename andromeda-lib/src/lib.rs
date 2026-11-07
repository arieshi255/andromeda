#![allow(unexpected_cfgs)]

mod adapters;
mod composition;
mod egui_backend;
mod exports;
mod graphics;
mod hooks;
mod host_publication;
mod internal;
mod log_history;
mod platform;
mod plugins;
pub(crate) mod settings;
mod ui;
mod util;

pub use plugins::repositories::{
  CatalogReleaseSnapshot, InstallPlanPreview, PlannedRelease, RepositorySnapshot, RepositoryStatus, SelectedVersion,
  add, cancel_plan, confirm_install, initialize, remove, review_install, snapshot, sync
};

#[cfg(andromeda_cursor_fixture)]
mod cursor_fixture;

use andromeda_common::{
  config::{
    AndromedaConfig, StartupConfig, UiShortcut, andromeda_config::get_andromeda_config_path, get_andromeda_config,
    get_andromeda_log_path
  },
  errors::AndromedaError,
  logging::{andromeda_file_logging_format, andromeda_stdout_logging_format}
};
use chrono::Local;
use log::{info, warn};
use std::{
  ffi::c_void,
  fs::OpenOptions,
  panic::{self, AssertUnwindSafe},
  sync::Mutex
};
use windows::{
  Win32::{Foundation::HINSTANCE, System::SystemServices::DLL_PROCESS_ATTACH},
  core::BOOL
};

use crate::{
  graphics::dx11::{late_capture_eligible, probe_and_arm, publish_eligible, try_install_dx11_hooks_with_preparation},
  internal::{INTERFACES, interfaces::Interfaces},
  util::log
};

unsafe fn try_install_hooks() -> Result<(), AndromedaError> {
  info!("Attempt to hook functions with MinHook");
  let preparation = || {
    min_hook_rs::initialize().map_err(|error| error.to_string())?;
    if let Err(status) = crate::adapters::install_selected_hooks() {
      warn!("Adapter hook installation failed (status {status}); continuing generic startup");
    }
    Ok(())
  };

  if unsafe { try_install_dx11_hooks_with_preparation(preparation).is_ok() } {
    info!("Hooked DX11 functions successfully!");
    return Ok(());
  }

  Err(AndromedaError::Hooking("Failed to install any hooks!".to_string()))
}

pub fn init_logger() -> Result<(), AndromedaError> {
  let log_dir = get_andromeda_log_path().unwrap_or_else(|| "logs".into());
  std::fs::create_dir_all(&log_dir)?;

  let log_file = OpenOptions::new()
    .write(true)
    .create(true)
    .truncate(true)
    .open(log_dir.join("Andromeda.log"))?;

  let logger = fern::Dispatch::new().level(log::LevelFilter::Trace);

  // Output to stdout and files
  let file_config = fern::Dispatch::new()
    .level(log::LevelFilter::Debug)
    .format(andromeda_file_logging_format)
    .chain(log_file);
  let stdout_config = fern::Dispatch::new()
    .level(log::LevelFilter::Debug)
    .format(andromeda_stdout_logging_format)
    .chain(std::io::stdout());

  logger
    .chain(file_config)
    .chain(stdout_config)
    .chain(log_history::output())
    .apply()?;

  Ok(())
}

fn configured_ui_shortcut(config: Option<&AndromedaConfig>) -> UiShortcut {
  config.map(|config| *config.ui_shortcut()).unwrap_or_default()
}

#[unsafe(no_mangle)]
unsafe extern "system" fn inject_andromeda_entrypoint(startup_config: StartupConfig) -> bool {
  match panic::catch_unwind(AssertUnwindSafe(|| inject_andromeda_entrypoint_impl(startup_config))) {
    Ok(result) => result,
    Err(_) => {
      eprintln!("[Andromeda] panic while initializing payload");
      false
    }
  }
}

#[unsafe(no_mangle)]
unsafe extern "system" fn andromeda_startup_v1(
  request: *const andromeda_common::startup::Request,
  request_capacity: u32,
  acknowledgement: *mut andromeda_common::startup::Acknowledgement,
  acknowledgement_capacity: u32
) -> u32 {
  // The shared receiver clears output before validation and copies both spans
  // before any service, composition, or hook initialization.
  panic::catch_unwind(AssertUnwindSafe(|| unsafe {
    andromeda_common::startup::receive(
      request,
      request_capacity,
      acknowledgement,
      acknowledgement_capacity,
      initialize_owned
    )
  }))
  .unwrap_or(andromeda_common::startup::FAILED)
}

fn inject_andromeda_entrypoint_impl(startup_config: StartupConfig) -> bool {
  let process_name = match unsafe { startup_config.process_name.to_owned() } {
    Ok(value) => value,
    Err(error) => {
      eprintln!("[Andromeda] invalid process name from bootstrap: {error}");
      return false;
    }
  };
  let version = match unsafe { startup_config.version.to_owned() } {
    Ok(value) => value,
    Err(error) => {
      eprintln!("[Andromeda] invalid game version from bootstrap: {error}");
      return false;
    }
  };

  initialize_owned(process_name, version)
}

fn initialize_owned(process_name: String, version: String) -> bool {
  // Initialize singletons
  INTERFACES.get_or_init(|| Mutex::new(Interfaces::new()));

  match init_logger() {
    Ok(_) => info!("Logger initialized!"),
    Err(e) => println!("Failed to initialize logger! {e}")
  }

  info!("Process: {process_name}; diagnostic version hint: {version}");

  let config = get_andromeda_config();
  if config.is_none() {
    warn!("Andromeda configuration unavailable; using the default F12 UI shortcut in memory");
  }
  if let Err(error) = settings::initialize(config.as_ref()) {
    warn!("Settings initialization failed: {error}");
  }

  // The neutral plugin-message broker is a host publication.  Install it,
  // together with its immutable startup policy, before composition creates the
  // adapter registry and before plugin discovery can create any sessions.
  let message_service = andromeda_common::plugin_messages::PluginMessagesService::new(plugins::session_access());
  if !plugins::install_plugin_messages(message_service) {
    warn!("Plugin message service was already installed; retaining the process-lifetime instance");
  }
  let policy_installed = config.as_ref().map_or_else(
    || plugins::install_plugin_message_policy(&AndromedaConfig::default()),
    |config| plugins::install_plugin_message_policy(config)
  );
  if !policy_installed {
    warn!("Plugin message policy was already installed; retaining the process-lifetime policy");
  }

  // Game discovery and file identity inspection run once on this bootstrap /
  // control thread, never from a render callback or DllMain. An unavailable
  // adapter is diagnostic-only and does not prevent common/UI startup.
  composition::initialize(&process_name, &version);

  // Setup Andromeda and install hooks
  match unsafe { try_install_hooks() } {
    Ok(()) => {
      if let Some(config_path) = get_andromeda_config_path() {
        let plugin_path = config_path.join("plugins");
        if let Err(error) = std::fs::create_dir_all(&plugin_path) {
          log::error!("Failed to create plugin directory {}: {error}", plugin_path.display());
        }
        if let Err(error) = plugins::repositories::initialize(plugin_path.clone()) {
          log::error!("Failed to initialize plugin repositories: {error}");
        }
        plugins::stage_directory(plugin_path);
      } else {
        log::error!("Unable to resolve the Andromeda config directory; plugin staging skipped");
      }
      // Probe only after export arming and plugin staging.  A hardware probe
      // preflight failure leaves early interception usable; a partial native
      // candidate installation is retained failed-resident and fails startup.
      graphics::dx11::diagnostics::start();
      match unsafe { probe_and_arm() } {
        Ok(true) => {
          publish_eligible();
          plugins::publish_host_init_complete();
          debug_assert!(late_capture_eligible());
          true
        }
        Ok(false) => {
          warn!("DX11 late capture is unavailable; early export interception remains active");
          plugins::publish_host_init_complete();
          true
        }
        Err(error) => {
          log::error!("DX11 late capture candidate arming failed-resident: {error}");
          false
        }
      }
    }
    Err(error) => {
      info!("Failed to install hooks: {error}");
      false
    }
  }
}

unsafe extern "system" fn thread_main(_: *mut c_void) -> u32 {
  log("[Andromeda] thread_main running");
  // A console may be useful for printing to 'stdout'
  unsafe {
    inject_andromeda_entrypoint(StartupConfig::default());
  }

  log("[Andromeda] thread_main finished");
  0
}

#[unsafe(no_mangle)]
#[allow(non_snake_case, unused_variables)]
pub unsafe extern "system" fn DllMain(_module: HINSTANCE, call_reason: u32, _: *mut ()) -> BOOL {
  if call_reason == DLL_PROCESS_ATTACH {
    log("[Andromeda] DllMain: PROCESS_ATTACH");

    // unsafe {
    //   let mut cookie: *mut c_void = std::ptr::null_mut();
    //   let status = LdrRegisterDllNotification(0, dll_notify, std::ptr::null_mut(), &mut cookie);
    //   if status.0 != 0 {
    //       println!("[-] Failed to register DLL notification: 0x{:X}", status.0);
    //   } else {
    //       println!("[+] DLL notification registered");
    //   }

    //   // Call LdrUnregisterDllNotification(cookie) when your DLL unloads
    // }

    // unsafe {
    //   let handle = CreateThread(
    //     None,
    //     0,
    //     Some(thread_main),
    //     None,
    //     THREAD_CREATION_FLAGS(0),
    //     None
    //   );

    //   if handle.is_err() {
    //     // fallback: try std::thread if CreateThread failed (unlikely)
    //     log("[Andromeda] CreateThread failed; falling back to std::thread");
    //     std::thread::spawn(|| {
    //       match crate::thread_main(ptr::null_mut()) {
    //         0 => 0,
    //         err => {
    //           println!("[Andromeda] Error occurred when injecting: {}", err);
    //           1
    //         }
    //       }
    //     });
    //   } else {
    //     log("[Andromeda] background thread spawned");
    //   }
    // }
  }
  true.into()
}
