use andromeda_abi::{
  AN_OK, AN_STATUS_BUFFER_TOO_SMALL, AN_STATUS_FAULT, AN_STATUS_INVALID_ARGUMENT, AN_STATUS_NOT_READY,
  AnFfxivPlayerSnapshotV1, AnFfxivPlayerV1, AnHeader, AnStatus
};
use andromeda_common::games::{
  Availability, FFXIV_SOURCE_COMMIT, FFXIV_SOURCE_PROFILE, GameRegistry, VERIFIED_FFXIV_BUILDS, VerifiedChatTarget
};
use std::{
  ffi::c_void,
  panic::{AssertUnwindSafe, catch_unwind},
  ptr,
  sync::{Mutex, OnceLock}
};

use super::{common_api, loader::checked_session_id};

pub(super) const GAME_API_SESSION_ID: u64 = u64::MAX;

#[derive(Clone, Copy)]
pub(super) struct RuntimeMetadata {
  pub human_version_ptr: usize,
  pub human_version_len: u64,
  pub game_fingerprint_ptr: usize,
  pub game_fingerprint_len: u64
}

static RUNTIME_METADATA: OnceLock<RuntimeMetadata> = OnceLock::new();
static INITIALIZED: OnceLock<()> = OnceLock::new();

trait SnapshotSource: Send {
  fn ready(&self) -> bool;
  fn snapshot(&mut self) -> Result<AnFfxivPlayerSnapshotV1, AnStatus>;
  fn verified_chat_target(&self) -> Result<VerifiedChatTarget, AnStatus>;
}

struct RegistrySource {
  registry: GameRegistry
}

impl SnapshotSource for RegistrySource {
  fn ready(&self) -> bool {
    matches!(self.registry.availability(), Availability::Ready)
  }

  fn snapshot(&mut self) -> Result<AnFfxivPlayerSnapshotV1, AnStatus> {
    self.registry.snapshot()
  }

  fn verified_chat_target(&self) -> Result<VerifiedChatTarget, AnStatus> {
    self.registry.verified_chat_target()
  }
}

struct GameApiState {
  source: Box<dyn SnapshotSource>,
  #[allow(dead_code)]
  diagnostic: String
}

static GAME_API: OnceLock<Mutex<GameApiState>> = OnceLock::new();

pub(crate) fn initialize_game_api(version: &str) {
  INITIALIZED.get_or_init(|| {
    let services = common_api::services().clone();
    let fingerprint = inspect_current_module(&services);
    let (human_version_ptr, human_version_len) = leaked_str(version);
    let (game_fingerprint_ptr, game_fingerprint_len) = fingerprint.map(leaked_string).unwrap_or((0, 0));
    let metadata = RuntimeMetadata {
      human_version_ptr,
      human_version_len,
      game_fingerprint_ptr,
      game_fingerprint_len
    };
    let _ = RUNTIME_METADATA.set(metadata);

    let result =
      GameRegistry::from_services(services.clone(), GAME_API_SESSION_ID, version, VERIFIED_FFXIV_BUILDS);
    let (registry, diagnostic) = match result {
      Ok(registry) => {
        log::info!(
          "FFXIV player adapter ready for pinned source {} profile {}",
          FFXIV_SOURCE_COMMIT,
          FFXIV_SOURCE_PROFILE.version
        );
        (registry, String::from("verified FFXIV build"))
      }
      Err(status) => {
        let diagnostic = format!(
          "FFXIV player adapter unavailable: status {status}; no verified build allowlist entry for source {} profile {}",
          FFXIV_SOURCE_COMMIT, FFXIV_SOURCE_PROFILE.version
        );
        log::warn!("{diagnostic}");
        (GameRegistry::new(), diagnostic)
      }
    };

    let _ = GAME_API.set(Mutex::new(GameApiState {
      source: Box::new(RegistrySource { registry }),
      diagnostic
    }));
  });
}

pub(crate) fn verified_chat_target() -> Result<VerifiedChatTarget, AnStatus> {
  let state = GAME_API.get().ok_or(AN_STATUS_NOT_READY)?;
  let state = state.lock().map_err(|_| AN_STATUS_NOT_READY)?;
  state.source.verified_chat_target()
}

fn leaked_str(value: &str) -> (usize, u64) {
  let value: &'static str = Box::leak(value.to_owned().into_boxed_str());
  (value.as_ptr() as usize, value.len() as u64)
}

fn leaked_string(value: String) -> (usize, u64) {
  let value: &'static str = Box::leak(value.into_boxed_str());
  (value.as_ptr() as usize, value.len() as u64)
}

fn inspect_current_module(services: &andromeda_common::services::CommonServices) -> Option<String> {
  let module = services.open_module(GAME_API_SESSION_ID, "").ok()?;
  let fingerprint = module
    .sha256
    .iter()
    .map(|byte| format!("{byte:02x}"))
    .collect::<String>();
  let _ = services.close_module(GAME_API_SESSION_ID, module.handle, module.generation);
  Some(fingerprint)
}

pub(super) fn runtime_metadata() -> RuntimeMetadata {
  RUNTIME_METADATA.get().copied().unwrap_or(RuntimeMetadata {
    human_version_ptr: 0,
    human_version_len: 0,
    game_fingerprint_ptr: 0,
    game_fingerprint_len: 0
  })
}

pub(super) fn table() -> Option<&'static AnFfxivPlayerV1> {
  let state = GAME_API.get()?.lock().ok()?;
  if state.source.ready() { Some(&FFXIV_PLAYER_TABLE) } else { None }
}

pub(super) static FFXIV_PLAYER_TABLE: AnFfxivPlayerV1 = AnFfxivPlayerV1 {
  header: AnHeader {
    struct_size: std::mem::size_of::<AnFfxivPlayerV1>() as u32,
    major: andromeda_abi::ABI_MAJOR,
    minor: andromeda_abi::ABI_MINOR
  },
  snapshot: Some(snapshot)
};

unsafe extern "C" fn snapshot(
  context: *mut c_void,
  output: *mut AnFfxivPlayerSnapshotV1,
  out_capacity: u32
) -> AnStatus {
  catch_unwind(AssertUnwindSafe(|| unsafe {
    snapshot_inner(context, output, out_capacity)
  }))
  .unwrap_or(AN_STATUS_FAULT)
}

unsafe fn snapshot_inner(context: *mut c_void, output: *mut AnFfxivPlayerSnapshotV1, out_capacity: u32) -> AnStatus {
  if checked_session_id(context).is_err() {
    return andromeda_abi::AN_STATUS_REVOKED;
  }
  if output.is_null() {
    return AN_STATUS_INVALID_ARGUMENT;
  }
  if out_capacity < std::mem::size_of::<AnFfxivPlayerSnapshotV1>() as u32 {
    return AN_STATUS_BUFFER_TOO_SMALL;
  }
  let Some(state) = GAME_API.get() else {
    return AN_STATUS_NOT_READY;
  };
  let Ok(mut state) = state.lock() else {
    return AN_STATUS_NOT_READY;
  };
  match state.source.snapshot() {
    Ok(value) => {
      if value.header.struct_size != std::mem::size_of::<AnFfxivPlayerSnapshotV1>() as u32 ||
        value.header.major != andromeda_abi::ABI_MAJOR ||
        value.header.minor < andromeda_abi::ABI_MINOR
      {
        return andromeda_abi::AN_STATUS_VERSION;
      }
      if value.reserved != [0; 2] ||
        value.name_len > value.name_utf8.len() as u32 ||
        core::str::from_utf8(&value.name_utf8[..value.name_len as usize]).is_err()
      {
        return AN_STATUS_INVALID_ARGUMENT;
      }
      unsafe {
        ptr::write(output, value);
      }
      AN_OK
    }
    Err(status) => status
  }
}

#[cfg(test)]
pub(super) fn install_test_fixture(snapshot: AnFfxivPlayerSnapshotV1, status: AnStatus, ready: bool) {
  struct FixtureSource {
    snapshot: AnFfxivPlayerSnapshotV1,
    status: AnStatus,
    ready: bool
  }

  impl SnapshotSource for FixtureSource {
    fn ready(&self) -> bool {
      self.ready
    }

    fn snapshot(&mut self) -> Result<AnFfxivPlayerSnapshotV1, AnStatus> {
      if self.status == AN_OK {
        Ok(self.snapshot)
      } else {
        Err(self.status)
      }
    }

    fn verified_chat_target(&self) -> Result<VerifiedChatTarget, AnStatus> {
      Err(AN_STATUS_NOT_READY)
    }
  }

  let state = GAME_API.get_or_init(|| {
    Mutex::new(GameApiState {
      source: Box::new(FixtureSource {
        snapshot,
        status,
        ready
      }),
      diagnostic: String::from("test-only fixture")
    })
  });
  if let Ok(mut state) = state.lock() {
    state.source = Box::new(FixtureSource {
      snapshot,
      status,
      ready
    });
    state.diagnostic = String::from("test-only fixture");
  }
}
