use andromeda_abi::{
  ABI_MAJOR, AN_OK, AN_STATUS_BUFFER_TOO_SMALL, AN_STATUS_FAULT, AN_STATUS_INVALID_ARGUMENT, AN_STATUS_NOT_READY,
  AN_STATUS_REVOKED, AnFfxivPlayerSnapshotV1, AnFfxivPlayerV1, AnHeader, AnStatus
};
use andromeda_common::{
  adapters::{
    ActiveAdapter, AdapterFactory, AdapterServices, BuildIdentity, GameId, GameRequirement, InterfaceProvider,
    InterfacePublication, InterfaceTable, ProbeResult, ProcessObservation
  },
  games::{
    Availability, FFXIV_SOURCE_COMMIT, FFXIV_SOURCE_PROFILE, GameRegistry, VERIFIED_FFXIV_BUILDS, VerifiedChatTarget
  }
};
use std::{
  ffi::c_void,
  panic::{AssertUnwindSafe, catch_unwind},
  ptr,
  sync::{
    Arc, Mutex, OnceLock,
    atomic::{AtomicBool, Ordering}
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
  sessions: Arc<dyn andromeda_common::adapters::SessionAccess>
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
      sessions: services.sessions.clone()
    });
    Ok(adapter)
  }

  #[cfg(test)]
  fn fixture(snapshot: AnFfxivPlayerSnapshotV1, status: AnStatus, ready: bool) -> Arc<Self> {
    let sessions = crate::plugins::session_access();
    let state = Arc::new(Mutex::new(GameApiState {
      source: Box::new(FixtureSource {
        snapshot,
        status,
        ready
      }),
      sessions: sessions.clone(),
      active: true
    }));
    let state = install_game_state(state);
    let identity = BuildIdentity {
      game_id: GameId::new("game.ffxiv").expect("fixture game ID"),
      version: "fixture".to_string(),
      fingerprint: "fixture".to_string()
    };
    let adapter = Arc::new(Self {
      identity,
      state: state.clone(),
      active: Arc::new(AtomicBool::new(true)),
      sessions
    });
    adapter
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
      major: ABI_MAJOR,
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
    if !observation.executable_name.eq_ignore_ascii_case("ffxiv_dx11.exe") {
      return ProbeResult::Unsupported;
    }
    if observation.architecture != "amd64" {
      return ProbeResult::Failed {
        diagnostic: format!("FFXIV adapter rejected architecture {}", observation.architecture)
      };
    }
    let version = observation.version_hint.as_deref().unwrap_or_default();
    match GameRegistry::from_services(
      services.memory.clone(),
      GAME_API_SESSION_ID,
      version,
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

pub(crate) fn factory() -> Arc<dyn AdapterFactory> {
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

pub(crate) fn verified_chat_target() -> Result<VerifiedChatTarget, AnStatus> {
  let state = current_game_state().ok_or(AN_STATUS_NOT_READY)?;
  let state = state.lock().map_err(|_| AN_STATUS_NOT_READY)?;
  if !state.active {
    return Err(AN_STATUS_NOT_READY);
  }
  state.source.verified_chat_target()
}

pub(super) static FFXIV_PLAYER_TABLE: AnFfxivPlayerV1 = AnFfxivPlayerV1 {
  header: AnHeader {
    struct_size: std::mem::size_of::<AnFfxivPlayerV1>() as u32,
    major: ABI_MAJOR,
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
  let state = current_game_state();
  let sessions = state
    .as_ref()
    .and_then(|state| state.lock().ok().map(|state| state.sessions.clone()))
    .unwrap_or_else(crate::plugins::session_access);
  if sessions.validate(context).is_err() {
    return AN_STATUS_REVOKED;
  }
  let Some(state) = state else {
    return AN_STATUS_NOT_READY;
  };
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
        value.header.major != ABI_MAJOR ||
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
struct FixtureSource {
  snapshot: AnFfxivPlayerSnapshotV1,
  status: AnStatus,
  ready: bool
}

#[cfg(test)]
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

#[cfg(test)]
struct FixtureFactory {
  adapter: Arc<FfxivAdapter>
}

#[cfg(test)]
impl AdapterFactory for FixtureFactory {
  fn id(&self) -> &GameId {
    &self.adapter.identity.game_id
  }

  fn prepare(&self, _observation: &ProcessObservation, _services: &AdapterServices) -> ProbeResult {
    ProbeResult::Verified(self.adapter.clone())
  }
}

#[cfg(test)]
pub(super) fn install_test_fixture(snapshot: AnFfxivPlayerSnapshotV1, status: AnStatus, ready: bool) {
  let adapter = FfxivAdapter::fixture(snapshot, status, ready);
  crate::adapters::install_test_factory(
    Arc::new(FixtureFactory { adapter }),
    ProcessObservation {
      executable_name: String::from("ffxiv_dx11.exe"),
      architecture: String::from("amd64"),
      fingerprint: Some(String::from("fixture")),
      version_hint: Some(String::from("fixture"))
    },
    crate::composition::adapter_services(),
    super::loader::session_runtime_access()
  );
}
