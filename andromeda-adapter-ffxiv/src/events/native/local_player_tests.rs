//! Exercise the generated static accessor, not just a preconstructed Character.
use super::*;
use andromeda_abi::{AN_OK, AN_STATUS_NOT_READY, AN_STATUS_REVOKED, AnStatus};
use andromeda_common::adapters::{AdapterEventDrain, InterfaceProvider, SessionAccess};
use andromeda_ffxiv_api::{
  native::binding_metadata::{
    Binding_3c8ff48a9d28 as GameMainBinding, Binding_840d00bde4be as LocalPlayerBinding, PINNED_MODULE_ID,
    PINNED_PROFILE_ID
  },
  presence_state::*
};
use andromeda_native::support::{
  Admission, AdmissionGuard, BindingProfile, BindingRoute, ModuleIdentity, ProviderError, RelativeFollow, Signature,
  StaticIndirection, StaticRoute, TargetDomain
};
use std::{
  ffi::c_void,
  mem::{offset_of, size_of},
  sync::{
    Arc,
    atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering}
  }
};

const LOCAL_PLAYER_INSTRUCTION: usize = 0x2000;
const GAME_MAIN_INSTRUCTION: usize = 0x2100;
const LOCAL_PLAYER_SLOT: usize = 0x4000;
const CHARACTER: usize = 0x20000;
const GAME_MAIN: usize = 0x30000;

fn static_route<B: Binding>() -> StaticRoute {
  match crate::events::binding_profile().entry(B::SPEC.id).unwrap().route {
    BindingRoute::Static(route) => route,
    _ => panic!("expected the existing static-data route")
  }
}

fn put_static_instruction<B: Binding>(image: &mut [u8], instruction: usize, target: usize) {
  let route = static_route::<B>();
  assert!(matches!(
    route.signature.follow(),
    RelativeFollow::Explicit { offsets: &[3] }
  ));
  let bytes = route.signature.bytes();
  image[instruction..instruction + bytes.len()].copy_from_slice(bytes);
  let displacement = i32::try_from(target as i64 - instruction as i64 - 7).unwrap();
  image[instruction + 3..instruction + 7].copy_from_slice(&displacement.to_le_bytes());
}

struct Provider {
  image: Vec<u8>,
  slot: AtomicU64,
  generation: AtomicU64,
  admission: Admission,
  slot_reads: AtomicUsize,
  character_reads: AtomicUsize,
  fail_copy: AtomicBool,
  fail_at: AtomicU64,
  missing_game_main: AtomicBool,
  unreadable_character: AtomicBool,
  invalidate_during_copy: AtomicBool
}

impl Provider {
  fn new() -> Self {
    let mut image = vec![0; 0x50000];
    assert_eq!(
      static_route::<LocalPlayerBinding>().indirection,
      StaticIndirection::Pointer
    );
    assert_eq!(
      static_route::<GameMainBinding>().indirection,
      StaticIndirection::Address
    );
    put_static_instruction::<LocalPlayerBinding>(&mut image, LOCAL_PLAYER_INSTRUCTION, LOCAL_PLAYER_SLOT);
    put_static_instruction::<GameMainBinding>(&mut image, GAME_MAIN_INSTRUCTION, GAME_MAIN);
    let mut character = Character {
      __storage: [0; size_of::<Character>()]
    };
    character.__storage[Character::BASE_GAME_OBJECT__NAME_OFFSET..Character::BASE_GAME_OBJECT__NAME_OFFSET + 5]
      .copy_from_slice(b"Mimi\0");
    unsafe {
      character.set_content_id(123);
      character.set_current_world(42);
      character.set_home_world(7);
      character.set__free_company_tag(*b"TAG123\0");
    }
    character.__storage[Character::BASE_CHARACTER_DATA_CLASS_JOB_OFFSET] = 19;
    character.__storage[Character::BASE_CHARACTER_DATA_LEVEL_OFFSET] = 90;
    image[CHARACTER..CHARACTER + size_of::<Character>()].copy_from_slice(&character.__storage);
    for (offset, value) in [
      (offset_of!(GameMain, current_territory_type_id), 1234u32),
      (offset_of!(GameMain, current_map_id), 56),
      (offset_of!(GameMain, territory_load_state), LOADING_LOADING as u32)
    ] {
      image[GAME_MAIN + offset..GAME_MAIN + offset + 4].copy_from_slice(&value.to_le_bytes());
    }
    Self {
      image,
      slot: AtomicU64::new(0),
      generation: AtomicU64::new(1),
      admission: Admission::new(),
      slot_reads: AtomicUsize::new(0),
      character_reads: AtomicUsize::new(0),
      fail_copy: AtomicBool::new(false),
      fail_at: AtomicU64::new(0),
      missing_game_main: AtomicBool::new(false),
      unreadable_character: AtomicBool::new(false),
      invalidate_during_copy: AtomicBool::new(false)
    }
  }

  fn set_player(&self, present: bool) {
    self
      .slot
      .store(if present { CHARACTER as u64 } else { 0 }, Ordering::Release);
  }
}

impl NativeProvider for Provider {
  fn identity(&self) -> ModuleIdentity {
    ModuleIdentity {
      profile_id: PINNED_PROFILE_ID,
      module_id: PINNED_MODULE_ID,
      image_base: 0x1000,
      image_size: (self.image.len() - 0x1000) as u64
    }
  }

  fn generation(&self) -> u64 {
    self.generation.load(Ordering::Acquire)
  }

  fn read_exact(&self, address: u64, output: &mut [u8]) -> Result<(), ProviderError> {
    assert!(
      self.admission.active() > 0,
      "admission must span pointer and Character reads"
    );
    if address == self.fail_at.load(Ordering::Acquire) {
      return Err(ProviderError::ReadFailed);
    }
    if address == LOCAL_PLAYER_SLOT as u64 && output.len() == 8 {
      self.slot_reads.fetch_add(1, Ordering::Relaxed);
      output.copy_from_slice(&self.slot.load(Ordering::Acquire).to_le_bytes());
      return Ok(());
    }
    if address == CHARACTER as u64 && output.len() == size_of::<Character>() {
      self.character_reads.fetch_add(1, Ordering::Relaxed);
      if self.fail_copy.load(Ordering::Acquire) {
        return Err(ProviderError::ReadFailed);
      }
      if self.invalidate_during_copy.swap(false, Ordering::AcqRel) {
        self.generation.fetch_add(1, Ordering::AcqRel);
      }
    }
    let start = usize::try_from(address).map_err(|_| ProviderError::ReadFailed)?;
    let end = start.checked_add(output.len()).ok_or(ProviderError::ReadFailed)?;
    output.copy_from_slice(self.image.get(start..end).ok_or(ProviderError::ReadFailed)?);
    Ok(())
  }

  fn find_signature(&self, signature: &Signature<'_>) -> Result<Vec<u64>, ProviderError> {
    assert!(self.admission.active() > 0);
    if self.missing_game_main.load(Ordering::Acquire) &&
      signature.bytes() == static_route::<GameMainBinding>().signature.bytes()
    {
      return Ok(Vec::new());
    }
    // Only the two real, pinned instruction patterns exist in this image.
    // Optional native-function routes must not resolve or execute in this test.
    Ok(
      self.image[0x2000..0x2200]
        .windows(signature.bytes().len())
        .enumerate()
        .filter_map(|(offset, bytes)| signature.matches(bytes).then_some((0x2000 + offset) as u64))
        .collect()
    )
  }

  fn is_readable(&self, address: u64, length: u64) -> bool {
    if address == CHARACTER as u64 && self.unreadable_character.load(Ordering::Acquire) {
      return false;
    }
    address >= 0x1000 &&
      length > 0 &&
      address
        .checked_add(length)
        .is_some_and(|end| end <= self.image.len() as u64)
  }

  fn is_executable(&self, _: u64, _: TargetDomain) -> bool {
    false
  }

  fn binding_profile(&self) -> Result<&BindingProfile, ProviderError> {
    Ok(crate::events::binding_profile())
  }

  fn acquire_admission(&self) -> Result<AdmissionGuard, ProviderError> {
    self.admission.admit().map_err(|_| ProviderError::Unavailable)
  }
}

#[test]
fn generated_local_player_lookup_rereads_null_player_null_and_recovers() {
  let provider = Provider::new();
  let context = unsafe { NativeExecutionContext::new(&provider) };
  assert_eq!(unsafe { local_player_sample(&context) }.unwrap(), None);
  assert!(unsafe { local_character(&context) }.unwrap().is_none());
  assert_eq!(provider.character_reads.load(Ordering::Acquire), 0);

  provider.set_player(true);
  assert_eq!(unsafe { local_player_sample(&context) }.unwrap(), Some(true));
  let copied = unsafe { local_character(&context) }
    .unwrap()
    .expect("newly logged-in character");
  assert_eq!(unsafe { copied.content_id() }, 123);
  assert_eq!(unsafe { copied.current_world() }, 42);

  provider.set_player(false);
  assert_eq!(unsafe { local_player_sample(&context) }.unwrap(), None);
  assert!(unsafe { local_character(&context) }.unwrap().is_none());
  assert_eq!(
    provider.character_reads.load(Ordering::Acquire),
    1,
    "absence must not read a cached player"
  );
  assert_eq!(unsafe { copied.content_id() }, 123, "the snapshot owns its copy");

  provider.set_player(true);
  assert!(unsafe { local_character(&context) }.unwrap().is_some());
  assert_eq!(provider.character_reads.load(Ordering::Acquire), 2);
  assert!(
    provider.slot_reads.load(Ordering::Acquire) >= 7,
    "each lookup must reread the actual pointer slot"
  );
  assert!(provider.admission.is_quiescent());
}

#[test]
fn local_player_read_errors_are_not_absence_or_cached_character() {
  let provider = Provider::new();
  let context = unsafe { NativeExecutionContext::new(&provider) };
  provider.set_player(true);
  provider.unreadable_character.store(true, Ordering::Release);
  assert!(matches!(
    unsafe { local_character(&context) },
    Err(SampleError {
      stage: "local-player",
      error: ContextError::NotReadable
    })
  ));
  assert_eq!(provider.character_reads.load(Ordering::Acquire), 0);
  provider.unreadable_character.store(false, Ordering::Release);
  provider.fail_copy.store(true, Ordering::Release);
  assert!(matches!(
    unsafe { local_character(&context) },
    Err(SampleError {
      stage: "character-copy",
      error: ContextError::Provider(ProviderError::ReadFailed)
    })
  ));
  provider.fail_copy.store(false, Ordering::Release);
  assert!(unsafe { local_character(&context) }.unwrap().is_some());
  assert!(provider.admission.is_quiescent());
}

#[test]
fn local_player_acquisition_rejects_stale_generation_and_closed_admission() {
  let provider = Provider::new();
  let old = unsafe { NativeExecutionContext::new(&provider) };
  provider.set_player(true);
  provider.generation.store(2, Ordering::Release);
  assert!(matches!(
    unsafe { local_character(&old) },
    Err(SampleError {
      stage: "local-player",
      error: ContextError::StaleGeneration
    })
  ));
  assert_eq!(unsafe { local_player_sample(&old) }, Err(ContextError::StaleGeneration));
  assert_eq!(provider.slot_reads.load(Ordering::Acquire), 0);

  let context = unsafe { NativeExecutionContext::new(&provider) };
  provider.invalidate_during_copy.store(true, Ordering::Release);
  assert!(matches!(
    unsafe { local_character(&context) },
    Err(SampleError {
      stage: "character-liveness",
      error: ContextError::StaleGeneration
    })
  ));
  assert_eq!(provider.character_reads.load(Ordering::Acquire), 1);
  assert!(provider.admission.is_quiescent());

  let current = unsafe { NativeExecutionContext::new(&provider) };
  provider.admission.close();
  let reads = provider.slot_reads.load(Ordering::Acquire);
  assert_eq!(
    unsafe { local_player_sample(&current) },
    Err(ContextError::Provider(ProviderError::Unavailable))
  );
  assert!(matches!(
    unsafe { local_character(&current) },
    Err(SampleError {
      stage: "character-admission",
      error: ContextError::Provider(ProviderError::Unavailable)
    })
  ));
  assert_eq!(provider.slot_reads.load(Ordering::Acquire), reads);
  assert!(provider.admission.is_quiescent());
}

#[test]
fn actual_native_read_failures_report_the_stage_after_the_player_appears() {
  let provider = Provider::new();
  provider.set_player(true);
  let context = unsafe { NativeExecutionContext::new(&provider) };
  let lobby = Lobby {
    ui: core::ptr::null_mut(),
    agents: core::ptr::null_mut(),
    logout: core::ptr::null_mut(),
    logged_in: true
  };
  let read_error = ContextError::Provider(ProviderError::ReadFailed);
  for (address, stage, error) in [
    (LOCAL_PLAYER_SLOT, "local-player", read_error),
    (CHARACTER, "character-copy", read_error),
    (
      GAME_MAIN_INSTRUCTION + 3,
      "game-main",
      ContextError::Relative(andromeda_native::support::RelativeError::ReadFailed)
    ),
    (
      GAME_MAIN + offset_of!(GameMain, current_territory_type_id),
      "territory-read",
      read_error
    ),
    (GAME_MAIN + offset_of!(GameMain, current_map_id), "map-read", read_error),
    (
      GAME_MAIN + offset_of!(GameMain, territory_load_state),
      "loading-read",
      read_error
    )
  ] {
    provider.fail_at.store(address as u64, Ordering::Release);
    let observed = unsafe { presence_sample(&context, &lobby, [0; CONDITION_FLAG_COUNT]) }
      .err()
      .expect("injected read failure");
    assert_eq!(observed, SampleError { stage, error });
    assert!(provider.admission.is_quiescent());
  }
  provider.fail_at.store(0, Ordering::Release);
  provider.missing_game_main.store(true, Ordering::Release);
  let observed = unsafe { presence_sample(&context, &lobby, [0; CONDITION_FLAG_COUNT]) }
    .err()
    .expect("missing GameMain signature");
  assert_eq!(
    observed,
    SampleError {
      stage: "game-main",
      error: ContextError::SignatureNotFound
    }
  );
  provider.missing_game_main.store(false, Ordering::Release);
  assert!(matches!(
    unsafe { presence_sample(&context, &lobby, [0; CONDITION_FLAG_COUNT]) }.unwrap(),
    PresenceSampleResult::Ready(_)
  ));
  eprintln!(
    "SAMPLER_ERROR_STAGES_BODY_DONE local-player character-copy game-main territory-read map-read loading-read; recovery=ready"
  );
}

struct Access(usize);
impl SessionAccess for Access {
  fn validate(&self, context: *mut c_void) -> Result<u64, AnStatus> {
    if context as usize == self.0 {
      Ok(self.0 as u64)
    } else {
      Err(AN_STATUS_REVOKED)
    }
  }
}

#[test]
fn acquired_player_recovers_copied_presence_after_menu_absence_and_zone_absence() {
  static NEXT_CONTEXT: AtomicUsize = AtomicUsize::new(0xa8000);
  let id = NEXT_CONTEXT.fetch_add(16, Ordering::Relaxed);
  let session = id as *mut c_void;
  let service = crate::presence_state::Service::new(Arc::new(Access(id))).unwrap();
  service.bind_session(id as u64, id).unwrap();
  let table = service.resolve(session).unwrap();
  let table = unsafe { &*table.as_ptr().cast::<AnFfxivPresenceStateV1Table>() };
  let snapshot = || {
    let mut value = AnFfxivPresenceStateV1::default();
    let status = unsafe { table.snapshot.unwrap()(session, &mut value, size_of::<AnFfxivPresenceStateV1>() as u32) };
    (status, value)
  };
  let provider = Provider::new();
  let context = unsafe { NativeExecutionContext::new(&provider) };
  let lobby = Lobby {
    ui: core::ptr::null_mut(),
    agents: core::ptr::null_mut(),
    logout: core::ptr::null_mut(),
    logged_in: true
  };
  let mut conditions = [0; CONDITION_FLAG_COUNT];
  conditions[3] = 1;
  let tick = |epoch| {
    assert!(service.begin_sample(epoch));
    match unsafe { presence_sample(&context, &lobby, conditions) }.unwrap() {
      PresenceSampleResult::Ready(native) => service.sample(epoch, native),
      PresenceSampleResult::Missing(PresenceMissingStage::LocalCharacter) => {
        assert!(service.local_character_missing(epoch));
      }
      PresenceSampleResult::Missing(other) => panic!("unexpected missing stage: {other:?}")
    }
  };

  assert!(service.logged_out(0));
  assert_eq!(snapshot().1.observation_kind, OBSERVATION_KIND_LOGGED_OUT);
  tick(0);
  assert_eq!(snapshot().0, AN_STATUS_NOT_READY);
  assert_eq!(snapshot().1.observation_kind, OBSERVATION_KIND_LOCAL_CHARACTER_ABSENT);

  provider.set_player(true);
  tick(0);
  let (status, ready) = snapshot();
  assert_eq!(
    status, AN_OK,
    "native acquisition must replace the prior missing-player observation"
  );
  assert_eq!(ready.sample_sequence, 2);
  assert_eq!(ready.observation_kind, OBSERVATION_KIND_READY);
  assert_eq!(&ready.character_name[..4], b"Mimi");
  assert_eq!(ready.content_id, 123);
  assert_eq!(
    (ready.current_world_id, ready.home_world_id, ready.job_id, ready.level),
    (42, 7, 19, 90)
  );
  assert_eq!(ready.territory_id, 1234);
  assert_eq!(ready.loading_state, LOADING_LOADING);
  assert!(ready.known & KNOWN_CHARACTER_NAME != 0);

  provider.set_player(false);
  tick(0);
  let (status, absent) = snapshot();
  assert_eq!(status, AN_STATUS_NOT_READY);
  assert_eq!(absent.sample_sequence, 3);
  assert_eq!(absent.observation_kind, OBSERVATION_KIND_LOCAL_CHARACTER_ABSENT);
  assert_eq!(absent.character_name, [0; 64]);
  assert_eq!(absent.content_id, 0);

  provider.set_player(true);
  tick(0);
  let (status, recovered) = snapshot();
  assert_eq!(status, AN_OK);
  assert_eq!(recovered.sample_sequence, 4);
  assert_eq!(recovered.continuity_epoch, ready.continuity_epoch);
  assert_eq!(recovered.character_name, ready.character_name);

  // Native success must still obey the service's concurrent-logout epoch fence.
  let PresenceSampleResult::Ready(in_flight) = (unsafe { presence_sample(&context, &lobby, conditions) }).unwrap()
  else {
    panic!("live acquired player")
  };
  assert!(service.logout());
  service.sample(0, in_flight);
  assert_eq!(snapshot().1.observation_kind, OBSERVATION_KIND_LOGGED_OUT);
  tick(1);
  assert_eq!(snapshot().0, AN_OK);
  assert!(provider.admission.is_quiescent());
  eprintln!(
    "Control slot -> presence ABI: logged-out -> absent(1) -> ready(2) -> absent(3) -> ready(4); stale logout epoch rejected"
  );
}
