use andromeda_abi::{
  AN_OK, AN_STATUS_BUFFER_TOO_SMALL, AN_STATUS_FAULT, AN_STATUS_INVALID_ARGUMENT, AN_STATUS_NOT_READY,
  AN_STATUS_REVOKED, AnHeader, AnStatus
};
use andromeda_common::adapters::{
  ActiveAdapter, AdapterFactory, AdapterServices, BuildIdentity, GameId, GameRequirement, InterfaceProvider,
  InterfacePublication, InterfaceTable, ProbeResult, ProcessObservation, UiRequestSink
};
use andromeda_ffxiv_api::{AnFfxivPlayerSnapshotV1, AnFfxivPlayerV1, FFXIV_PLAYER_MAJOR};
use std::{
  ffi::c_void,
  panic::{AssertUnwindSafe, catch_unwind},
  ptr,
  sync::{
    Arc, Mutex, OnceLock,
    atomic::{AtomicBool, Ordering}
  }
};

use crate::{
  chat,
  registry::{
    Availability, FFXIV_EXE, FFXIV_SOURCE_COMMIT, FFXIV_SOURCE_PROFILE, GameRegistry, VERIFIED_FFXIV_BUILDS,
    VerifiedChatTarget, read_game_version
  }
};

pub(crate) const GAME_API_SESSION_ID: u64 = u64::MAX;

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
  sessions: Arc<dyn andromeda_common::adapters::SessionAccess>,
  active: bool
}

struct GameApiSlot {
  current: Arc<Mutex<GameApiState>>,
  retired: Vec<Arc<Mutex<GameApiState>>>
}

static GAME_API: OnceLock<Mutex<GameApiSlot>> = OnceLock::new();

struct FfxivAdapter {
  identity: BuildIdentity,
  state: Arc<Mutex<GameApiState>>,
  active: Arc<AtomicBool>,
  sessions: Arc<dyn andromeda_common::adapters::SessionAccess>,
  ui: Arc<dyn UiRequestSink>
}

impl FfxivAdapter {
  fn new(registry: GameRegistry, services: &AdapterServices) -> Result<Arc<Self>, AnStatus> {
    let observed = registry.observed_identity().cloned().ok_or(AN_STATUS_NOT_READY)?;
    let game_id = GameId::new("game.ffxiv").map_err(|_| AN_STATUS_FAULT)?;
    let fingerprint = observed
      .sha256
      .iter()
      .map(|byte| format!("{byte:02x}"))
      .collect::<String>();
    let identity = BuildIdentity {
      game_id,
      version: observed.version,
      fingerprint
    };
    let state = Arc::new(Mutex::new(GameApiState {
      source: Box::new(RegistrySource { registry }),
      sessions: services.sessions.clone(),
      active: true
    }));
    let state = install_game_state(state);
    let active = Arc::new(AtomicBool::new(true));
    let adapter = Arc::new(Self {
      identity,
      state: state.clone(),
      active,
      sessions: services.sessions.clone(),
      ui: services.ui.clone()
    });
    Ok(adapter)
  }

  fn verified_chat_target(&self) -> Result<VerifiedChatTarget, AnStatus> {
    let state = self.state.lock().map_err(|_| AN_STATUS_NOT_READY)?;
    if !state.active {
      return Err(AN_STATUS_NOT_READY);
    }
    state.source.verified_chat_target()
  }
}

impl ActiveAdapter for FfxivAdapter {
  fn identity(&self) -> &BuildIdentity {
    &self.identity
  }

  fn matches_requirement(&self, requirement: &GameRequirement) -> bool {
    requirement
      .game_id
      .as_ref()
      .is_none_or(|id| id == &self.identity.game_id) &&
      requirement
        .version
        .as_ref()
        .is_none_or(|version| version == &self.identity.version) &&
      requirement
        .fingerprint
        .as_ref()
        .is_none_or(|fingerprint| fingerprint == &self.identity.fingerprint)
  }

  fn interfaces(&self) -> Vec<InterfacePublication> {
    vec![InterfacePublication {
      namespace: "game.ffxiv.player".to_string(),
      major: FFXIV_PLAYER_MAJOR,
      provider: Arc::new(FfxivInterfaceProvider {
        state: self.state.clone(),
        active: self.active.clone(),
        sessions: self.sessions.clone()
      })
    }]
  }

  fn deactivate(&self) {
    self.active.store(false, Ordering::Release);
    if let Ok(mut state) = self.state.lock() {
      state.active = false;
    }
  }

  fn install_hooks(&self) -> Result<(), AnStatus> {
    chat::try_install_verified_chat_hook(self.verified_chat_target(), self.ui.clone(), self.active.clone())
      .map(|_| ())
      .map_err(|_| andromeda_abi::AN_STATUS_FAULT)
  }
}

struct FfxivInterfaceProvider {
  state: Arc<Mutex<GameApiState>>,
  active: Arc<AtomicBool>,
  sessions: Arc<dyn andromeda_common::adapters::SessionAccess>
}

impl InterfaceProvider for FfxivInterfaceProvider {
  fn resolve(&self, context: *mut c_void) -> Result<InterfaceTable, AnStatus> {
    self.sessions.validate(context)?;
    if !self.active.load(Ordering::Acquire) {
      return Err(AN_STATUS_NOT_READY);
    }
    let state = self.state.lock().map_err(|_| AN_STATUS_NOT_READY)?;
    if !state.active || !state.source.ready() {
      return Err(AN_STATUS_NOT_READY);
    }
    unsafe { InterfaceTable::from_raw((&FFXIV_PLAYER_TABLE as *const AnFfxivPlayerV1).cast()) }
  }
}

struct FfxivFactory {
  id: GameId
}

impl AdapterFactory for FfxivFactory {
  fn id(&self) -> &GameId {
    &self.id
  }

  fn prepare(&self, observation: &ProcessObservation, services: &AdapterServices) -> ProbeResult {
    self.prepare_with_version_reader(observation, services, read_game_version)
  }
}

impl FfxivFactory {
  fn prepare_with_version_reader<F>(
    &self,
    observation: &ProcessObservation,
    services: &AdapterServices,
    version_reader: F
  ) -> ProbeResult
  where
    F: FnOnce() -> Option<String>
  {
    if !observation.executable_name.eq_ignore_ascii_case(FFXIV_EXE) {
      return ProbeResult::Unsupported;
    }
    if observation.architecture != "amd64" {
      return ProbeResult::Failed {
        diagnostic: format!("FFXIV adapter rejected architecture {}", observation.architecture)
      };
    }
    let Some(version) = version_reader() else {
      return ProbeResult::Candidate {
        diagnostic: String::from("FFXIV adapter version file was unavailable")
      };
    };
    match GameRegistry::from_services(
      services.memory.clone(),
      GAME_API_SESSION_ID,
      &version,
      VERIFIED_FFXIV_BUILDS
    ) {
      Ok(registry) => match FfxivAdapter::new(registry, services) {
        Ok(adapter) => ProbeResult::Verified(adapter),
        Err(status) => ProbeResult::Failed {
          diagnostic: format!("FFXIV adapter identity construction failed with status {status}")
        }
      },
      Err(status) => ProbeResult::Candidate {
        diagnostic: format!(
          "FFXIV adapter unavailable: status {status}; no verified build allowlist entry for source {} profile {}",
          FFXIV_SOURCE_COMMIT, FFXIV_SOURCE_PROFILE.version
        )
      }
    }
  }
}

pub fn factory() -> Arc<dyn AdapterFactory> {
  Arc::new(FfxivFactory {
    id: GameId::new("game.ffxiv").expect("static FFXIV adapter ID")
  })
}

fn install_game_state(state: Arc<Mutex<GameApiState>>) -> Arc<Mutex<GameApiState>> {
  let slot = GAME_API.get_or_init(|| {
    Mutex::new(GameApiSlot {
      current: state.clone(),
      retired: Vec::new()
    })
  });
  let mut slot = slot.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
  if !Arc::ptr_eq(&slot.current, &state) {
    let previous = std::mem::replace(&mut slot.current, state);
    slot.retired.push(previous);
  }
  slot.current.clone()
}

fn current_game_state() -> Option<Arc<Mutex<GameApiState>>> {
  GAME_API
    .get()
    .and_then(|slot| slot.lock().ok().map(|slot| slot.current.clone()))
}

pub(crate) static FFXIV_PLAYER_TABLE: AnFfxivPlayerV1 = AnFfxivPlayerV1 {
  header: AnHeader {
    struct_size: std::mem::size_of::<AnFfxivPlayerV1>() as u32,
    major: FFXIV_PLAYER_MAJOR,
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
  let Some(state) = current_game_state() else {
    return AN_STATUS_NOT_READY;
  };
  let sessions = match state.lock() {
    Ok(state) => state.sessions.clone(),
    Err(_) => return AN_STATUS_NOT_READY
  };
  if sessions.validate(context).is_err() {
    return AN_STATUS_REVOKED;
  }
  let Ok(mut state) = state.lock() else {
    return AN_STATUS_NOT_READY;
  };
  if !state.active {
    return AN_STATUS_NOT_READY;
  }
  if output.is_null() {
    return AN_STATUS_INVALID_ARGUMENT;
  }
  if out_capacity < std::mem::size_of::<AnFfxivPlayerSnapshotV1>() as u32 {
    return AN_STATUS_BUFFER_TOO_SMALL;
  }
  match state.source.snapshot() {
    Ok(value) => {
      if value.header.struct_size != std::mem::size_of::<AnFfxivPlayerSnapshotV1>() as u32 ||
        value.header.major != FFXIV_PLAYER_MAJOR ||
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
mod tests {
  use super::*;
  use std::mem::{MaybeUninit, size_of};
  use std::sync::Mutex;

  struct NoopSession;

  impl andromeda_common::adapters::SessionAccess for NoopSession {
    fn validate(&self, _context: *mut c_void) -> Result<u64, AnStatus> {
      Ok(1)
    }
  }

  struct NoopUi;

  impl UiRequestSink for NoopUi {
    fn request(&self, _request: andromeda_common::adapters::UiRequest) {}
  }

  struct FixtureSessions;

  impl andromeda_common::adapters::SessionAccess for FixtureSessions {
    fn validate(&self, context: *mut c_void) -> Result<u64, AnStatus> {
      if context as usize == 0x1234 {
        Ok(7)
      } else {
        Err(AN_STATUS_REVOKED)
      }
    }
  }

  struct FixtureSource {
    value: AnFfxivPlayerSnapshotV1
  }

  impl SnapshotSource for FixtureSource {
    fn ready(&self) -> bool {
      true
    }

    fn snapshot(&mut self) -> Result<AnFfxivPlayerSnapshotV1, AnStatus> {
      Ok(self.value)
    }

    fn verified_chat_target(&self) -> Result<VerifiedChatTarget, AnStatus> {
      Err(AN_STATUS_NOT_READY)
    }
  }

  #[test]
  fn adapter_table_preserves_wire_layout_and_validates_session_callbacks() {
    static TEST_LOCK: Mutex<()> = Mutex::new(());
    let _lock = TEST_LOCK.lock().unwrap();
    let mut name = [0u8; 64];
    name[..7].copy_from_slice(b"Warrior");
    let value = AnFfxivPlayerSnapshotV1 {
      header: AnHeader {
        struct_size: size_of::<AnFfxivPlayerSnapshotV1>() as u32,
        major: FFXIV_PLAYER_MAJOR,
        minor: andromeda_abi::ABI_MINOR
      },
      sampled_at_ns: 11,
      sequence: 2,
      module_generation: 3,
      entity_id: 4,
      health: 80,
      max_health: 100,
      mana: 40,
      max_mana: 60,
      current_world: 42,
      home_world: 7,
      class_job: 19,
      level: 90,
      reserved: [0; 2],
      flags: andromeda_ffxiv_api::FFXIV_PLAYER_FLAG_BEST_EFFORT,
      name_len: 7,
      name_utf8: name
    };
    let sessions: Arc<dyn andromeda_common::adapters::SessionAccess> = Arc::new(FixtureSessions);
    let state = install_game_state(Arc::new(Mutex::new(GameApiState {
      source: Box::new(FixtureSource { value }),
      sessions: sessions.clone(),
      active: true
    })));
    let mut output = MaybeUninit::<AnFfxivPlayerSnapshotV1>::uninit();
    assert_eq!(
      unsafe {
        snapshot(
          0x1234usize as *mut c_void,
          output.as_mut_ptr(),
          size_of::<AnFfxivPlayerSnapshotV1>() as u32
        )
      },
      AN_OK
    );
    assert_eq!(unsafe { output.assume_init() }.entity_id, 4);
    assert_eq!(
      FFXIV_PLAYER_TABLE.header.struct_size as usize,
      size_of::<AnFfxivPlayerV1>()
    );
    let mut revoked = MaybeUninit::<AnFfxivPlayerSnapshotV1>::uninit();
    assert_eq!(
      unsafe {
        snapshot(
          1usize as *mut c_void,
          revoked.as_mut_ptr(),
          size_of::<AnFfxivPlayerSnapshotV1>() as u32
        )
      },
      AN_STATUS_REVOKED
    );
    drop(state);
  }

  #[test]
  fn unknown_process_is_rejected_before_adapter_version_file_access() {
    let services = AdapterServices::new(
      andromeda_common::services::CommonServices::new(),
      Arc::new(NoopSession),
      Arc::new(NoopUi)
    );
    let observation = ProcessObservation {
      executable_name: String::from("unknown.exe"),
      architecture: String::from("amd64"),
      fingerprint: None,
      version_hint: None
    };
    let adapter_factory = FfxivFactory {
      id: GameId::new("game.ffxiv").unwrap()
    };
    let reads = std::sync::atomic::AtomicUsize::new(0);
    assert!(matches!(
      adapter_factory.prepare_with_version_reader(&observation, &services, || {
        reads.fetch_add(1, Ordering::AcqRel);
        Some(String::from("must-not-read"))
      }),
      ProbeResult::Unsupported
    ));
    assert_eq!(reads.load(Ordering::Acquire), 0);

    let observed = ProcessObservation {
      executable_name: String::from(FFXIV_EXE),
      architecture: String::from("amd64"),
      fingerprint: None,
      version_hint: Some(String::from("diagnostic-only"))
    };
    let reads = std::sync::atomic::AtomicUsize::new(0);
    assert!(matches!(
      adapter_factory.prepare_with_version_reader(&observed, &services, || {
        reads.fetch_add(1, Ordering::AcqRel);
        Some(String::from("fixture"))
      }),
      ProbeResult::Candidate { .. }
    ));
    assert_eq!(reads.load(Ordering::Acquire), 1);
  }
}
