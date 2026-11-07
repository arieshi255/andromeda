use std::sync::{Arc, OnceLock};

#[cfg(all(test, feature = "capability-fixture"))]
pub(crate) use andromeda_adapter_ffxiv::host_test::InstalledDataFixture as DataFixture;

use andromeda_common::{
  adapters::{AdapterServices, ProcessObservation, UiRequest, UiRequestSink},
  services::CommonServices
};

#[derive(Clone, Copy)]
pub(crate) struct RuntimeMetadata {
  pub human_version_ptr: usize,
  pub human_version_len: u64,
  pub game_fingerprint_ptr: usize,
  pub game_fingerprint_len: u64
}

struct HostUi;

impl UiRequestSink for HostUi {
  fn request(&self, request: UiRequest) {
    match request {
      UiRequest::OpenMainWindow => crate::ui::control::show_main_window()
    }
  }
}

static INITIALIZED: OnceLock<()> = OnceLock::new();
static RUNTIME_METADATA: OnceLock<RuntimeMetadata> = OnceLock::new();
const OBSERVATION_SESSION_ID: u64 = u64::MAX;

pub(crate) fn initialize(process_name: &str, version: &str) {
  INITIALIZED.get_or_init(|| {
    let services = crate::plugins::common_services();
    let (fingerprint, architecture) = inspect_process(&services);
    let version_hint = (!version.is_empty()).then(|| version.to_owned());
    let (game_fingerprint_ptr, game_fingerprint_len) = fingerprint.clone().map(leaked_string).unwrap_or((0, 0));

    let observation = ProcessObservation {
      executable_name: process_name.to_owned(),
      architecture,
      fingerprint,
      version_hint: version_hint.clone()
    };
    let runtime_sessions = crate::plugins::session_runtime_access();
    let adapter_services = adapter_services();
    let _ = crate::adapters::initialize(observation, adapter_services, builtin_factories(), runtime_sessions);
    let published_version = crate::adapters::selected_version().or(version_hint).unwrap_or_default();
    let (human_version_ptr, human_version_len) = leaked_string(published_version);
    let _ = RUNTIME_METADATA.set(RuntimeMetadata {
      human_version_ptr,
      human_version_len,
      game_fingerprint_ptr,
      game_fingerprint_len
    });
  });
}

#[cfg(feature = "ffxiv")]
fn builtin_factories() -> Vec<Arc<dyn andromeda_common::adapters::AdapterFactory>> {
  vec![andromeda_adapter_ffxiv::factory()]
}

#[cfg(not(feature = "ffxiv"))]
fn builtin_factories() -> Vec<Arc<dyn andromeda_common::adapters::AdapterFactory>> {
  Vec::new()
}

pub(crate) fn adapter_services() -> AdapterServices {
  AdapterServices::new(
    crate::plugins::common_services().clone(),
    crate::plugins::session_access(),
    Arc::new(HostUi)
  )
}

pub(crate) fn runtime_metadata() -> RuntimeMetadata {
  RUNTIME_METADATA.get().copied().unwrap_or(RuntimeMetadata {
    human_version_ptr: 0,
    human_version_len: 0,
    game_fingerprint_ptr: 0,
    game_fingerprint_len: 0
  })
}

fn inspect_process(services: &CommonServices) -> (Option<String>, String) {
  let module = match services.open_module(OBSERVATION_SESSION_ID, "") {
    Ok(module) => module,
    Err(_) => return (None, String::from("unknown"))
  };
  let fingerprint = Some(
    module
      .sha256
      .iter()
      .map(|byte| format!("{byte:02x}"))
      .collect::<String>()
  );
  let architecture = if module.machine == 0x8664 { "amd64" } else { "unknown" }.to_string();
  let _ = services.close_module(OBSERVATION_SESSION_ID, module.handle, module.generation);
  (fingerprint, architecture)
}

fn leaked_string(value: String) -> (usize, u64) {
  let value: &'static str = Box::leak(value.into_boxed_str());
  (value.as_ptr() as usize, value.len() as u64)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn host_ui_open_request_is_idempotent_and_reaches_control_state() {
    let _lock = crate::ui::control::test_lock();
    crate::ui::control::hide_main_window();
    let sink = HostUi;
    sink.request(UiRequest::OpenMainWindow);
    sink.request(UiRequest::OpenMainWindow);
    assert!(crate::ui::control::main_window_visible());
  }
}
