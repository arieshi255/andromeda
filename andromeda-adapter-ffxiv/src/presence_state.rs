//! Adapter-owned copied presence state.  Native sampling is performed by the
//! framework callback; this module only stores and publishes bounded values.
use crate::events::native::PresenceSample;
use andromeda_abi::{
  AN_OK, AN_STATUS_FAULT, AN_STATUS_INVALID_ARGUMENT, AN_STATUS_NOT_READY, AN_STATUS_REVOKED, AN_STATUS_STALE,
  AnHeader, AnStatus
};
use andromeda_common::adapters::{
  AdapterEventDrain, AdapterEventPass, InterfaceProvider, InterfaceTable, SessionAccess
};
use andromeda_ffxiv_api::presence_state::*;
use andromeda_native::support::Admission;
use std::{
  collections::BTreeMap,
  ffi::c_void,
  mem::size_of,
  sync::{Arc, Mutex, Weak},
  time::Instant
};

#[derive(Clone, Copy)]
struct Snapshot {
  value: AnFfxivPresenceStateV1,
  sample_epoch: u64,
  sampled_at: Option<Instant>,
  last_content_id: u64,
  last_name: [u8; 64]
}

impl Snapshot {
  fn new(generation: u64) -> Self {
    let mut value = AnFfxivPresenceStateV1::default();
    value.header = header::<AnFfxivPresenceStateV1>();
    value.owner_generation = generation;
    Self {
      value,
      sample_epoch: 0,
      sampled_at: None,
      last_content_id: 0,
      last_name: [0; 64]
    }
  }
}

fn header<T>() -> AnHeader {
  AnHeader {
    struct_size: size_of::<T>() as u32,
    major: PRESENCE_STATE_ABI_MAJOR,
    minor: PRESENCE_STATE_ABI_MINOR
  }
}

struct Session {
  id: u64,
  context: usize,
  gate: Admission
}

pub(crate) struct Service {
  generation: u64,
  gate: Admission,
  access: Arc<dyn SessionAccess>,
  owner: Weak<Service>,
  sessions: Mutex<BTreeMap<u64, Arc<Session>>>,
  snapshot: Mutex<Snapshot>
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ClearReason {
  ConditionFlagsMissing,
  ConditionFlagsReadFailure,
  LobbyMissing,
  LobbyReadFailure,
  LobbyLoggedOut,
  LocalCharacterMissing,
  GameMainMissing,
  NativeSampleFailure,
  ContextLivenessFailure,
  Logout
}

impl ClearReason {
  pub(crate) fn label(self) -> &'static str {
    match self {
      Self::ConditionFlagsMissing => "condition-flags-missing",
      Self::ConditionFlagsReadFailure => "condition-flags-read-failure",
      Self::LobbyMissing => "lobby-missing",
      Self::LobbyReadFailure => "lobby-read-failure",
      Self::LobbyLoggedOut => "lobby-logged-out",
      Self::LocalCharacterMissing => "local-character-missing",
      Self::GameMainMissing => "game-main-missing",
      Self::NativeSampleFailure => "native-sample-failure",
      Self::ContextLivenessFailure => "context-liveness-failure",
      Self::Logout => "logout"
    }
  }
}

impl Service {
  pub(crate) fn new(access: Arc<dyn SessionAccess>) -> Result<Arc<Self>, AnStatus> {
    static NEXT_GENERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let generation = NEXT_GENERATION
      .fetch_update(
        std::sync::atomic::Ordering::Relaxed,
        std::sync::atomic::Ordering::Relaxed,
        |n| n.checked_add(1)
      )
      .map_err(|_| AN_STATUS_FAULT)?;
    Ok(Arc::new_cyclic(|owner| Self {
      generation,
      gate: Admission::new(),
      access,
      owner: owner.clone(),
      sessions: Mutex::new(BTreeMap::new()),
      snapshot: Mutex::new(Snapshot::new(generation))
    }))
  }

  fn session(&self, context: *mut c_void) -> Result<Arc<Session>, AnStatus> {
    self
      .sessions
      .lock()
      .map_err(|_| AN_STATUS_FAULT)?
      .values()
      .find(|s| s.context == context as usize)
      .cloned()
      .ok_or(AN_STATUS_REVOKED)
  }

  fn live(&self, context: *mut c_void) -> Result<Arc<Session>, AnStatus> {
    let session = self.session(context)?;
    if self.gate.is_closed() {
      return Err(AN_STATUS_NOT_READY);
    }
    if session.gate.is_closed() || self.access.validate(context)? != session.id {
      return Err(AN_STATUS_REVOKED);
    }
    Ok(session)
  }

  pub(crate) fn begin_sample(&self, sample_epoch: u64) -> bool {
    if self.gate.is_closed() {
      return false;
    }
    self
      .snapshot
      .lock()
      .is_ok_and(|state| state.sample_epoch == sample_epoch)
  }

  pub(crate) fn sample(&self, sample_epoch: u64, native: PresenceSample) {
    let Ok(_admission) = self.gate.admit() else { return };
    let Ok(mut state) = self.snapshot.lock() else { return };
    if state.sample_epoch != sample_epoch {
      return;
    }
    let content_id = native.content_id.unwrap_or(0);
    let continuity_changed = (state.last_content_id != 0 && content_id != 0 && state.last_content_id != content_id) ||
      (state.last_name[0] != 0 && native.character_name[0] != 0 && state.last_name != native.character_name);
    let next_sequence = state.value.sample_sequence.checked_add(1);
    let Some(next_sequence) = next_sequence else {
      self.gate.close();
      return;
    };
    if continuity_changed {
      state.value.continuity_epoch = state.value.continuity_epoch.saturating_add(1);
    } else if state.value.continuity_epoch == 0 {
      state.value.continuity_epoch = 1;
    }
    state.value.sample_sequence = next_sequence;
    state.value.flags = FLAG_PRODUCER_READY | FLAG_STATE_KNOWN | FLAG_CHARACTER_CONTINUITY;
    state.value.observation_kind = OBSERVATION_KIND_READY;
    state.value.observation_provenance = OBSERVATION_PROVENANCE_NATIVE_READY;
    state.value.known = KNOWN_ONLINE | KNOWN_LOADING | KNOWN_TERRITORY;
    let (conditions, condition_known) = native.condition_flags.map_or(([0; 112], 0), |value| value.copied());
    state.value.known |= condition_known;
    state.value.content_id = content_id;
    if native.current_world_id.is_some() {
      state.value.known |= KNOWN_CURRENT_WORLD;
    }
    if native.home_world_id.is_some() {
      state.value.known |= KNOWN_HOME_WORLD;
    }
    if native.content_id.is_some() {
      state.value.known |= KNOWN_CONTENT_ID;
    }
    if native.character_name.iter().any(|byte| *byte != 0) {
      state.value.known |= KNOWN_CHARACTER_NAME;
    }
    if native.job_id.is_some() {
      state.value.known |= KNOWN_JOB;
    }
    if native.level.is_some() {
      state.value.known |= KNOWN_LEVEL;
    }
    if native.online_status_id.is_some() {
      state.value.known |= KNOWN_ONLINE_STATUS_ID;
    }
    state.value.character_name = native.character_name;
    state.value.current_world_id = native.current_world_id.unwrap_or(0);
    state.value.home_world_id = native.home_world_id.unwrap_or(0);
    state.value.free_company_tag = [0; 64];
    if let Some(tag) = native.free_company_tag {
      state.value.free_company_tag[..tag.len()].copy_from_slice(&tag);
      state.value.known |= KNOWN_FREE_COMPANY_TAG;
    }
    state.value.job_id = native.job_id.unwrap_or(0);
    state.value.level = native.level.unwrap_or(0);
    state.value.online_status_id = native.online_status_id.unwrap_or(0);
    state.value.online_state = if native.online { ONLINE_ONLINE } else { ONLINE_OFFLINE };
    // GameMain::TerritoryLoadState is a source enum-like numeric state:
    // 1=loading, 2=loaded, 3=unloading/shutting down. Preserve it rather than
    // collapsing every nonzero state into "loading".
    state.value.loading_state = native.loading_state as u8;
    // HousingManager's original territory is authoritative for an indoor
    // renovation/estate location; otherwise retain the normal GameMain
    // territory projection.
    state.value.territory_id = native.housing_original_territory_id.unwrap_or(native.territory_id);
    state.value.map_id = native.map_id;
    state.value.condition_flags = conditions;
    if let Some(count) = native.party_count {
      state.value.party_count = count;
      state.value.party_known = 1;
      state.value.known |= KNOWN_PARTY_COUNT;
    } else {
      state.value.party_count = 0;
      state.value.party_known = 0;
      state.value.known &= !KNOWN_PARTY_COUNT;
    }
    if let Some(ward) = native.housing_ward {
      state.value.housing_ward = ward;
      state.value.known |= KNOWN_HOUSING_WARD;
    } else {
      state.value.housing_ward = 0;
      state.value.known &= !KNOWN_HOUSING_WARD;
    }
    if let Some(instance_id) = native.public_instance_id {
      state.value.public_instance_id = instance_id;
      state.value.known |= KNOWN_PUBLIC_INSTANCE;
    } else {
      state.value.public_instance_id = 0;
      state.value.known &= !KNOWN_PUBLIC_INSTANCE;
    }
    state.last_content_id = content_id;
    state.last_name = native.character_name;
    state.sampled_at = Some(Instant::now());
  }

  /// Record only the qualifying, logged-in local-character absence. The
  /// envelope is deliberately NOT_READY to prevent consumers from publishing
  /// new activity data. It advances the same sequence and age contract as a
  /// normal sample, while retaining prior identity only for a subsequent
  /// sample in the same live epoch.
  pub(crate) fn local_character_missing(&self, sample_epoch: u64) -> bool {
    let Ok(_admission) = self.gate.admit() else {
      return false;
    };
    let Ok(mut state) = self.snapshot.lock() else {
      return false;
    };
    if state.sample_epoch != sample_epoch {
      return false;
    }
    let Some(next_sequence) = state.value.sample_sequence.checked_add(1) else {
      self.gate.close();
      return false;
    };
    let continuity_epoch = if state.value.continuity_epoch == 0 {
      1
    } else {
      state.value.continuity_epoch
    };
    let mut value = AnFfxivPresenceStateV1::default();
    value.header = header::<AnFfxivPresenceStateV1>();
    value.flags = FLAG_PRODUCER_READY | FLAG_LOCAL_CHARACTER_ABSENT;
    value.observation_kind = OBSERVATION_KIND_LOCAL_CHARACTER_ABSENT;
    value.observation_provenance = OBSERVATION_PROVENANCE_LOGGED_IN_LOCAL_CHARACTER_MISSING;
    value.owner_generation = self.generation;
    value.sample_sequence = next_sequence;
    value.continuity_epoch = continuity_epoch;
    state.value = value;
    state.sampled_at = Some(Instant::now());
    true
  }

  pub(crate) fn clear_sample(&self, sample_epoch: u64) -> bool {
    let Ok(_admission) = self.gate.admit() else {
      return false;
    };
    let Ok(mut state) = self.snapshot.lock() else {
      return false;
    };
    if state.sample_epoch != sample_epoch {
      return false;
    }
    // Logout is a durable verified observation, not a failed projection. Keep
    // it visible through subsequent incomplete menu-frame reads until a ready
    // or logged-in-absence sample supersedes it.
    if state.value.observation_kind == OBSERVATION_KIND_LOGGED_OUT {
      return false;
    }
    let was_ready = state.sampled_at.is_some();
    let sequence = state.value.sample_sequence;
    let continuity_epoch = state.value.continuity_epoch.saturating_add(1);
    state.value = AnFfxivPresenceStateV1::default();
    state.value.header = header::<AnFfxivPresenceStateV1>();
    state.value.owner_generation = self.generation;
    state.value.sample_sequence = sequence;
    state.value.continuity_epoch = continuity_epoch;
    state.sampled_at = None;
    state.last_content_id = 0;
    state.last_name = [0; 64];
    was_ready
  }

  /// Preserve verified logout provenance; failures/missing projections still
  /// use the distinct zero unknown NOT_READY result.
  pub(crate) fn logged_out(&self, sample_epoch: u64) -> bool {
    let Ok(_admission) = self.gate.admit() else {
      return false;
    };
    let Ok(mut state) = self.snapshot.lock() else {
      return false;
    };
    if state.sample_epoch != sample_epoch || state.value.observation_kind == OBSERVATION_KIND_LOGGED_OUT {
      return false;
    }
    self.write_logout(&mut state);
    true
  }

  fn write_logout(&self, state: &mut Snapshot) {
    let sequence = state.value.sample_sequence;
    let continuity_epoch = state.value.continuity_epoch.saturating_add(1);
    state.value = AnFfxivPresenceStateV1::default();
    state.value.header = header::<AnFfxivPresenceStateV1>();
    state.value.owner_generation = self.generation;
    state.value.sample_sequence = sequence;
    state.value.continuity_epoch = continuity_epoch;
    state.value.observation_kind = OBSERVATION_KIND_LOGGED_OUT;
    state.value.observation_provenance = OBSERVATION_PROVENANCE_LOBBY_LOGGED_OUT;
    state.sampled_at = Some(Instant::now());
    state.last_content_id = 0;
    state.last_name = [0; 64];
  }

  pub(crate) fn logout(&self) -> bool {
    if let Ok(mut state) = self.snapshot.lock() {
      let was_ready = state.sampled_at.is_some() && state.value.observation_kind != OBSERVATION_KIND_LOGGED_OUT;
      let sample_epoch = state.sample_epoch.saturating_add(1);
      self.write_logout(&mut state);
      state.sample_epoch = sample_epoch;
      was_ready
    } else {
      false
    }
  }

  pub(crate) fn deactivate(&self) {
    self.gate.close();
  }

  fn snapshot(&self, context: *mut c_void, out: *mut AnFfxivPresenceStateV1, capacity: u32) -> Result<(), AnStatus> {
    if out.is_null() {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }
    if capacity < size_of::<AnFfxivPresenceStateV1>() as u32 {
      return Err(andromeda_abi::AN_STATUS_BUFFER_TOO_SMALL);
    }
    unsafe { out.write(AnFfxivPresenceStateV1::default()) };
    self.live(context)?;
    let state = self.snapshot.lock().map_err(|_| AN_STATUS_FAULT)?;
    let Some(sampled_at) = state.sampled_at else {
      return Err(AN_STATUS_NOT_READY);
    };
    let mut value = state.value;
    value.sample_age_millis = sampled_at.elapsed().as_millis().min(u64::MAX as u128) as u64;
    unsafe { out.write(value) };
    if matches!(
      value.observation_kind,
      OBSERVATION_KIND_LOCAL_CHARACTER_ABSENT | OBSERVATION_KIND_LOGGED_OUT
    ) {
      Err(AN_STATUS_NOT_READY)
    } else {
      Ok(())
    }
  }
}

impl InterfaceProvider for Service {
  fn resolve(&self, context: *mut c_void) -> Result<InterfaceTable, AnStatus> {
    self.live(context)?;
    unsafe { InterfaceTable::from_raw((&ffi::TABLE as *const AnFfxivPresenceStateV1Table).cast()) }
  }
}

impl AdapterEventDrain for Service {
  fn bind_session(&self, id: u64, context: usize) -> Result<(), AnStatus> {
    if id == 0 || context == 0 {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }
    let mut sessions = self.sessions.lock().map_err(|_| AN_STATUS_FAULT)?;
    if let Some(existing) = sessions.get(&id) {
      return if existing.context == context && !existing.gate.is_closed() {
        Ok(())
      } else {
        Err(AN_STATUS_REVOKED)
      };
    }
    if sessions.values().any(|s| s.context == context) {
      return Err(AN_STATUS_STALE);
    }
    ffi::bind(context, self.owner.upgrade().ok_or(AN_STATUS_REVOKED)?)?;
    sessions.insert(
      id,
      Arc::new(Session {
        id,
        context,
        gate: Admission::new()
      })
    );
    Ok(())
  }
  fn activate_session(&self, id: u64) -> AnStatus {
    if self.sessions.lock().ok().and_then(|s| s.get(&id).cloned()).is_some() {
      AN_OK
    } else {
      AN_STATUS_REVOKED
    }
  }
  fn close_session(&self, id: u64) {
    if let Some(session) = self.sessions.lock().ok().and_then(|s| s.get(&id).cloned()) {
      session.gate.close();
    }
  }
  fn session_quiescent(&self, id: u64) -> bool {
    self
      .sessions
      .lock()
      .is_ok_and(|s| s.get(&id).is_none_or(|session| session.gate.is_quiescent()))
  }
  /// Presence is copied under its own admission/snapshot locks and retains no
  /// render-owner thread; migration only changes host routing.
  fn rebind_session(
    &self,
    _id: u64,
    _previous: std::thread::ThreadId,
    _replacement: std::thread::ThreadId
  ) -> AnStatus {
    AN_OK
  }
  fn begin_pass(&self) -> Result<Box<dyn AdapterEventPass + '_>, AnStatus> {
    Ok(Box::new(Pass))
  }
}

struct Pass;
impl AdapterEventPass for Pass {
  fn step(&mut self) -> Result<Option<andromeda_common::adapters::AdapterEventOutcome>, AnStatus> {
    Ok(None)
  }
}

mod ffi {
  use super::*;
  use std::panic::{AssertUnwindSafe, catch_unwind};
  static ROUTES: std::sync::OnceLock<Mutex<BTreeMap<usize, Arc<Service>>>> = std::sync::OnceLock::new();
  pub(super) fn bind(context: usize, service: Arc<Service>) -> Result<(), AnStatus> {
    let mut routes = ROUTES
      .get_or_init(|| Mutex::new(BTreeMap::new()))
      .lock()
      .map_err(|_| AN_STATUS_FAULT)?;
    if let Some(old) = routes.get(&context) {
      if !Arc::ptr_eq(old, &service) {
        return Err(AN_STATUS_STALE);
      }
    }
    routes.insert(context, service);
    Ok(())
  }
  fn owner(context: *mut c_void) -> Result<Arc<Service>, AnStatus> {
    ROUTES
      .get()
      .and_then(|r| r.lock().ok()?.get(&(context as usize)).cloned())
      .ok_or(AN_STATUS_REVOKED)
  }
  unsafe extern "C" fn snapshot(context: *mut c_void, out: *mut AnFfxivPresenceStateV1, capacity: u32) -> AnStatus {
    match catch_unwind(AssertUnwindSafe(|| owner(context)?.snapshot(context, out, capacity)))
      .unwrap_or(Err(AN_STATUS_FAULT))
    {
      Ok(()) => AN_OK,
      Err(status) => status
    }
  }
  pub(super) static TABLE: AnFfxivPresenceStateV1Table = AnFfxivPresenceStateV1Table {
    header: AnHeader {
      struct_size: size_of::<AnFfxivPresenceStateV1Table>() as u32,
      major: PRESENCE_STATE_ABI_MAJOR,
      minor: PRESENCE_STATE_ABI_MINOR
    },
    snapshot: Some(snapshot)
  };
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

  struct Access {
    context: usize,
    id: u64,
    revoked: AtomicBool
  }

  impl SessionAccess for Access {
    fn validate(&self, context: *mut c_void) -> Result<u64, AnStatus> {
      if self.revoked.load(Ordering::Acquire) || context as usize != self.context {
        Err(AN_STATUS_REVOKED)
      } else {
        Ok(self.id)
      }
    }
  }

  struct Fixture {
    service: Arc<Service>,
    access: Arc<Access>
  }

  impl Fixture {
    fn new() -> Self {
      static NEXT_CONTEXT: AtomicUsize = AtomicUsize::new(0xa1000);
      let context = NEXT_CONTEXT.fetch_add(16, Ordering::Relaxed);
      let access = Arc::new(Access {
        context,
        id: context as u64,
        revoked: AtomicBool::new(false)
      });
      let service = Service::new(access.clone()).unwrap();
      service.bind_session(access.id, context).unwrap();
      Self { service, access }
    }

    fn context(&self) -> *mut c_void {
      self.access.context as *mut c_void
    }

    fn snapshot(&self) -> (AnStatus, AnFfxivPresenceStateV1) {
      let mut value = AnFfxivPresenceStateV1::default();
      let status =
        unsafe { ffi::TABLE.snapshot.unwrap()(self.context(), &mut value, size_of::<AnFfxivPresenceStateV1>() as u32) };
      (status, value)
    }
  }

  fn sample(content_id: Option<u64>, name: &[u8], party_count: Option<u8>) -> PresenceSample {
    let mut character_name = [0; 64];
    character_name[..name.len()].copy_from_slice(name);
    let mut condition_flags = [0; andromeda_ffxiv_api::condition::CONDITION_FLAG_COUNT];
    condition_flags[3] = 1;
    PresenceSample {
      character_name,
      current_world_id: Some(42),
      home_world_id: Some(7),
      content_id,
      free_company_tag: Some(*b"TAG123\0"),
      job_id: Some(19),
      level: Some(90),
      online_status_id: Some(17),
      online: true,
      condition_flags: Some(crate::events::native::PresenceConditions::Complete(condition_flags)),
      territory_id: 1234,
      map_id: 56,
      loading_state: LOADING_LOADING as u32,
      party_count,
      housing_original_territory_id: Some(9876),
      housing_ward: Some(12),
      public_instance_id: Some(3)
    }
  }

  #[test]
  fn publishes_positive_sample_with_known_bits_and_copied_storage() {
    let fixture = Fixture::new();
    let (status, before) = fixture.snapshot();
    assert_eq!(status, AN_STATUS_NOT_READY);
    assert_eq!(before.flags, 0);
    assert_eq!(before.known, 0);
    assert_eq!(before.character_name, [0; 64]);

    fixture.service.sample(0, sample(Some(123), b"Mimi", Some(4)));
    let (status, value) = fixture.snapshot();
    assert_eq!(status, AN_OK);
    assert_eq!(value.sample_sequence, 1);
    assert_eq!(value.continuity_epoch, 1);
    assert_eq!(value.observation_kind, OBSERVATION_KIND_READY);
    assert_eq!(value.observation_provenance, OBSERVATION_PROVENANCE_NATIVE_READY);
    assert_eq!(&value.character_name[..4], b"Mimi");
    assert_eq!(value.content_id, 123);
    assert_eq!(value.current_world_id, 42);
    assert_eq!(value.territory_id, 9876);
    assert_eq!(value.home_world_id, 7);
    assert_eq!(value.party_count, 4);
    assert_eq!(value.party_known, 1);
    assert_eq!(value.online_status_id, 17);
    assert_eq!(value.loading_state, LOADING_LOADING);
    assert_eq!(&value.free_company_tag[..7], b"TAG123\0");
    assert_eq!(value.condition_flags[3], 1);
    assert_eq!(value.public_instance_id, 3);
    assert_eq!(value.housing_ward, 12);
    assert_eq!(value.online_state, ONLINE_ONLINE);
    assert!(value.known & KNOWN_CHARACTER_NAME != 0);
    assert!(value.known & KNOWN_CONTENT_ID != 0);
    assert!(value.known & KNOWN_CURRENT_WORLD != 0);
    assert!(value.known & KNOWN_HOME_WORLD != 0);
    assert!(value.known & KNOWN_JOB != 0);
    assert!(value.known & KNOWN_LEVEL != 0);
    assert!(value.known & KNOWN_ONLINE != 0);
    assert!(value.known & KNOWN_CONDITIONS != 0);
    assert!(value.known & KNOWN_TERRITORY != 0);
    assert!(value.known & KNOWN_LOADING != 0);
    assert!(value.known & KNOWN_PARTY_COUNT != 0);
    assert!(value.known & KNOWN_ONLINE_STATUS_ID != 0);
    assert!(value.known & KNOWN_FREE_COMPANY_TAG != 0);
    assert!(value.known & KNOWN_HOUSING_WARD != 0);
    assert!(value.known & KNOWN_PUBLIC_INSTANCE != 0);
  }

  #[test]
  fn preserves_loading_state_transitions() {
    let fixture = Fixture::new();
    for (sequence, loading_state) in [LOADING_LOADING, LOADING_LOADED, LOADING_UNLOADING]
      .into_iter()
      .enumerate()
    {
      let mut value = sample(None, b"Mimi", None);
      value.loading_state = loading_state as u32;
      fixture.service.sample(0, value);
      let (status, snapshot) = fixture.snapshot();
      assert_eq!(status, AN_OK);
      assert_eq!(snapshot.loading_state, loading_state);
      assert_eq!(snapshot.sample_sequence, sequence as u64 + 1);
    }
  }

  #[test]
  fn partial_conditions_never_claim_the_full_native_condition_set() {
    use crate::events::native::PresenceConditions;
    let fixture = Fixture::new();
    let mut native = sample(Some(123), b"Mimi", Some(4));
    native.condition_flags = Some(PresenceConditions::Presence([true, false, true, false]));
    fixture.service.sample(0, native);
    let (status, value) = fixture.snapshot();
    assert_eq!(status, AN_OK);
    assert_eq!(value.known & KNOWN_CONDITIONS, 0);
    assert_eq!(
      value.known & (KNOWN_DUTY_CONDITION | KNOWN_CUTSCENE_CONDITIONS),
      KNOWN_DUTY_CONDITION | KNOWN_CUTSCENE_CONDITIONS
    );
    assert_eq!(
      (
        value.condition_flags[34],
        value.condition_flags[35],
        value.condition_flags[58],
        value.condition_flags[78]
      ),
      (1, 0, 1, 0)
    );
    let mut missing = sample(Some(123), b"Mimi", Some(4));
    missing.condition_flags = None;
    fixture.service.sample(0, missing);
    let (_, missing) = fixture.snapshot();
    assert_eq!(
      missing.known & (KNOWN_CONDITIONS | KNOWN_DUTY_CONDITION | KNOWN_CUTSCENE_CONDITIONS),
      0
    );
    assert_eq!(missing.condition_flags, [0; 112]);
    println!("PRESENCE_PARTIAL_ABI_BODY_DONE full=not_claimed subsets=copied missing=cleared");
  }

  #[test]
  fn logged_in_local_character_absence_is_a_zero_personal_data_not_ready_envelope() {
    let fixture = Fixture::new();
    fixture.service.sample(0, sample(Some(123), b"Mimi", Some(4)));
    let (_, ready) = fixture.snapshot();

    assert!(fixture.service.local_character_missing(0));
    let (status, absent) = fixture.snapshot();
    assert_eq!(status, AN_STATUS_NOT_READY);
    let expected_header = header::<AnFfxivPresenceStateV1>();
    assert_eq!(absent.header.struct_size, expected_header.struct_size);
    assert_eq!(absent.header.major, expected_header.major);
    assert_eq!(absent.header.minor, expected_header.minor);
    assert_eq!(absent.flags, FLAG_PRODUCER_READY | FLAG_LOCAL_CHARACTER_ABSENT);
    assert_eq!(absent.observation_kind, OBSERVATION_KIND_LOCAL_CHARACTER_ABSENT);
    assert_eq!(
      absent.observation_provenance,
      OBSERVATION_PROVENANCE_LOGGED_IN_LOCAL_CHARACTER_MISSING
    );
    assert_eq!(absent.owner_generation, ready.owner_generation);
    assert_eq!(absent.continuity_epoch, ready.continuity_epoch);
    assert_eq!(absent.sample_sequence, ready.sample_sequence + 1);
    assert_eq!(absent.known, 0);
    assert_eq!(absent.content_id, 0);
    assert_eq!(absent.character_name, [0; 64]);
    assert_eq!(absent.free_company_tag, [0; 64]);
    assert_eq!(absent.condition_flags, [0; 112]);
    assert_eq!(absent.current_world_id, 0);
    assert_eq!(absent.home_world_id, 0);
    assert_eq!(absent.job_id, 0);
    assert_eq!(absent.level, 0);
    assert_eq!(absent.online_state, ONLINE_UNKNOWN);
    assert_eq!(absent.loading_state, LOADING_UNKNOWN);
    assert_eq!(absent.territory_id, 0);
    assert_eq!(absent.map_id, 0);
    assert_eq!(absent.party_count, 0);
    assert_eq!(absent.housing_ward, 0);
    assert_eq!(absent.public_instance_id, 0);

    assert!(fixture.service.local_character_missing(0));
    let (status, repeated) = fixture.snapshot();
    assert_eq!(status, AN_STATUS_NOT_READY);
    assert_eq!(repeated.sample_sequence, absent.sample_sequence + 1);
    assert!(repeated.sample_age_millis < 1_000);

    fixture.service.sample(0, sample(Some(123), b"Mimi", Some(4)));
    let (status, recovered) = fixture.snapshot();
    assert_eq!(status, AN_OK);
    assert_eq!(recovered.sample_sequence, repeated.sample_sequence + 1);
    assert_eq!(recovered.continuity_epoch, ready.continuity_epoch);
    assert_eq!(recovered.observation_kind, OBSERVATION_KIND_READY);
    assert_eq!(&recovered.character_name[..4], b"Mimi");
  }

  #[test]
  fn hard_clear_after_absence_resets_retained_identity_and_epoch_fence() {
    let fixture = Fixture::new();
    fixture.service.sample(0, sample(Some(123), b"Mimi", Some(4)));
    assert!(fixture.service.local_character_missing(0));
    let (_, absent) = fixture.snapshot();
    assert!(fixture.service.clear_sample(0));
    let (status, cleared) = fixture.snapshot();
    assert_eq!(status, AN_STATUS_NOT_READY);
    assert_eq!(cleared.flags, 0);
    assert_eq!(cleared.owner_generation, 0);
    assert_eq!(cleared.sample_sequence, 0);
    assert_eq!(cleared.continuity_epoch, 0);

    fixture.service.sample(0, sample(Some(123), b"Mimi", Some(4)));
    let (status, recovered) = fixture.snapshot();
    assert_eq!(status, AN_OK);
    assert_eq!(recovered.sample_sequence, absent.sample_sequence + 1);
    assert_eq!(recovered.continuity_epoch, absent.continuity_epoch + 1);
  }

  #[test]
  fn preserves_first_housing_ward_zero() {
    let fixture = Fixture::new();
    let mut value = sample(None, b"Mimi", None);
    value.housing_ward = Some(0);
    fixture.service.sample(0, value);
    let (status, snapshot) = fixture.snapshot();
    assert_eq!(status, AN_OK);
    assert_eq!(snapshot.housing_ward, 0);
    assert_ne!(snapshot.known & KNOWN_HOUSING_WARD, 0);
  }

  #[test]
  fn preserves_unknown_zero_values_and_clears_logout_state() {
    let fixture = Fixture::new();
    fixture.service.sample(0, sample(Some(123), b"Mimi", Some(4)));
    fixture.service.sample(
      0,
      PresenceSample {
        character_name: [0; 64],
        current_world_id: None,
        home_world_id: None,
        content_id: None,
        free_company_tag: Some([0; 7]),
        job_id: None,
        level: None,
        online_status_id: Some(0),
        online: false,
        condition_flags: Some(crate::events::native::PresenceConditions::Complete([0; 112])),
        territory_id: 0,
        map_id: 0,
        loading_state: 0,
        party_count: None,
        housing_original_territory_id: None,
        housing_ward: None,
        public_instance_id: None
      }
    );
    let (_, unknown) = fixture.snapshot();
    assert_eq!(unknown.content_id, 0);
    assert_eq!(unknown.job_id, 0);
    assert_eq!(unknown.level, 0);
    assert_eq!(unknown.online_status_id, 0);
    assert_eq!(unknown.online_state, ONLINE_OFFLINE);
    assert_eq!(unknown.party_count, 0);
    assert_eq!(unknown.party_known, 0);
    assert_eq!(unknown.public_instance_id, 0);
    assert_eq!(
      unknown.known &
        (KNOWN_CONTENT_ID |
          KNOWN_CHARACTER_NAME |
          KNOWN_JOB |
          KNOWN_LEVEL |
          KNOWN_PARTY_COUNT |
          KNOWN_HOUSING_WARD |
          KNOWN_PUBLIC_INSTANCE),
      0
    );
    assert!(unknown.known & KNOWN_ONLINE != 0);
    assert!(unknown.known & KNOWN_CONDITIONS != 0);
    assert!(unknown.known & KNOWN_ONLINE_STATUS_ID != 0);
    assert!(unknown.known & KNOWN_FREE_COMPANY_TAG != 0);

    assert!(fixture.service.logout());
    let (status, cleared) = fixture.snapshot();
    assert_eq!(status, AN_STATUS_NOT_READY);
    assert_eq!(cleared.flags, 0);
    assert_eq!(cleared.known, 0);
    assert_eq!(cleared.content_id, 0);
    assert_eq!(cleared.character_name, [0; 64]);

    fixture.service.sample(0, sample(Some(777), b"Stale", Some(1)));
    assert_eq!(fixture.snapshot().0, AN_STATUS_NOT_READY);
    fixture.service.sample(1, sample(Some(777), b"Resumed", Some(1)));
    let (status, resumed) = fixture.snapshot();
    assert_eq!(status, AN_OK);
    assert_eq!(resumed.sample_sequence, 3);
  }

  #[test]
  fn unknown_conditions_clear_previous_values_without_losing_ready_character() {
    let fixture = Fixture::new();
    fixture.service.sample(0, sample(None, b"Mimi", None));
    let (_, before) = fixture.snapshot();
    assert_ne!(before.known & KNOWN_CONDITIONS, 0);
    assert_eq!(before.condition_flags[3], 1);

    let mut incomplete = sample(None, b"Mimi", None);
    incomplete.condition_flags = None;
    incomplete.loading_state = LOADING_LOADED as u32;
    fixture.service.sample(0, incomplete);
    let (status, unknown) = fixture.snapshot();
    assert_eq!(status, AN_OK);
    assert_eq!(unknown.condition_flags, [0; 112]);
    assert_eq!(unknown.known & KNOWN_CONDITIONS, 0);
    assert_ne!(unknown.known & KNOWN_CHARACTER_NAME, 0);
    assert_ne!(unknown.known & KNOWN_TERRITORY, 0);
    assert_ne!(unknown.known & KNOWN_ONLINE, 0);
    assert_ne!(unknown.known & KNOWN_LOADING, 0);
    assert_eq!(unknown.online_state, ONLINE_ONLINE);
    assert_eq!(unknown.loading_state, LOADING_LOADED);
    assert_eq!(unknown.sample_sequence, before.sample_sequence + 1);
    assert_eq!(unknown.continuity_epoch, before.continuity_epoch);

    let mut known_false = sample(None, b"Mimi", None);
    known_false.condition_flags = Some(crate::events::native::PresenceConditions::Complete([0; 112]));
    fixture.service.sample(0, known_false);
    let (_, restored) = fixture.snapshot();
    assert_ne!(restored.known & KNOWN_CONDITIONS, 0);
    assert_eq!(restored.condition_flags, [0; 112]);
    assert_eq!(restored.sample_sequence, unknown.sample_sequence + 1);

    fixture.service.logout();
    let mut stale = sample(None, b"Mimi", None);
    stale.condition_flags = None;
    fixture.service.sample(0, stale);
    assert_eq!(fixture.snapshot().0, AN_STATUS_NOT_READY);
    println!("PRESENCE_KNOWNNESS_BODY_DONE known_unknown_known=true ready_preserved=true stale_rejected=true");
  }

  #[test]
  fn records_only_ready_to_not_ready_transitions_and_rearms_after_recovery() {
    let fixture = Fixture::new();
    fixture.service.sample(0, sample(Some(123), b"Mimi", Some(4)));

    assert_eq!(ClearReason::LocalCharacterMissing.label(), "local-character-missing");
    assert!(fixture.service.clear_sample(0));
    assert!(!fixture.service.clear_sample(0));
    assert_eq!(fixture.snapshot().0, AN_STATUS_NOT_READY);

    fixture.service.sample(0, sample(Some(456), b"Mimi", Some(4)));
    assert_eq!(fixture.snapshot().0, AN_OK);
    assert!(fixture.service.clear_sample(0));
    assert!(!fixture.service.clear_sample(0));
    assert_eq!(fixture.snapshot().0, AN_STATUS_NOT_READY);
  }

  #[test]
  fn logout_only_reports_a_ready_to_not_ready_transition() {
    let fixture = Fixture::new();
    assert!(!fixture.service.logout());
    fixture.service.sample(1, sample(Some(123), b"Mimi", Some(4)));
    assert!(fixture.service.logout());
    assert!(!fixture.service.logout());
    assert_eq!(fixture.snapshot().0, AN_STATUS_NOT_READY);
  }

  #[test]
  fn verified_logout_marker_is_distinct_from_unknown_and_rejects_stale_epochs() {
    let fixture = Fixture::new();
    fixture.service.sample(0, sample(Some(123), b"Mimi", Some(4)));
    assert!(!fixture.service.logged_out(99));
    assert_eq!(fixture.snapshot().0, AN_OK);
    assert!(fixture.service.logged_out(0));
    let (status, value) = fixture.snapshot();
    assert_eq!(status, AN_STATUS_NOT_READY);
    assert_eq!(value.observation_kind, OBSERVATION_KIND_LOGGED_OUT);
    assert_eq!(value.observation_provenance, OBSERVATION_PROVENANCE_LOBBY_LOGGED_OUT);
    assert_eq!(value.header.minor, PRESENCE_STATE_ABI_MINOR);
    assert_eq!(value.flags | value.known | value.content_id, 0);
    assert_eq!(value.character_name, [0; 64]);
    assert!(!fixture.service.logged_out(0));
    assert!(!fixture.service.clear_sample(0));
    assert_eq!(fixture.snapshot().1.observation_kind, OBSERVATION_KIND_LOGGED_OUT);
    fixture.service.sample(0, sample(Some(456), b"Returned", Some(1)));
    assert!(fixture.service.clear_sample(0));
    let (status, unknown) = fixture.snapshot();
    assert_eq!(status, AN_STATUS_NOT_READY);
    assert_eq!(unknown.observation_kind, OBSERVATION_KIND_UNKNOWN);
    assert_eq!(unknown.observation_provenance, OBSERVATION_PROVENANCE_NONE);
  }

  #[test]
  fn continuity_advances_and_session_revocation_fences_snapshot() {
    let fixture = Fixture::new();
    fixture.service.sample(0, sample(Some(123), b"Mimi", Some(4)));
    fixture.service.sample(0, sample(Some(456), b"Other", Some(2)));
    let (_, changed) = fixture.snapshot();
    assert_eq!(changed.sample_sequence, 2);
    assert_eq!(changed.continuity_epoch, 2);

    fixture.access.revoked.store(true, Ordering::Release);
    let (status, revoked) = fixture.snapshot();
    assert_eq!(status, AN_STATUS_REVOKED);
    assert_eq!(revoked.flags, 0);
    assert_eq!(revoked.known, 0);
    assert_eq!(revoked.content_id, 0);
  }
}
