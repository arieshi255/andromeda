//! Independent byte-layout fixture for the generated 3.3 sampler.
use super::*;
use andromeda_ffxiv_api::native::recovered33::binding_metadata::*;
use andromeda_native::support::{
  Admission, AdmissionGuard, Binding, BindingProfile, BindingRoute, ModuleIdentity, ProviderError, RelativeFollow,
  Signature, TargetDomain
};
use std::sync::{
  Mutex,
  atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering}
};

const BASE: u64 = 0x1000;
const FRAMEWORK: usize = 0x20000;
const UI: usize = 0x30000;
const LOBBY: usize = 0xc0000;
const PLAYER: usize = 0xd0000;
const GAME: usize = 0xe0000;
const FRAMEWORK_SLOT: usize = 0x4000;
const PLAYER_SLOT: usize = 0x4010;
const STATUS: usize = 0xf0000;
const CONDITIONS: usize = 0xf1000;
const PARTY: usize = 0xe1000;
const INSTANCE: usize = 0xf2000;
const HOUSING_SLOT: usize = 0x4020;
const HOUSING: usize = 0xf3000;
const LAND: usize = 0x70000;
const ENTRIES: usize = 0x10000;
const CONTENT: u64 = 0xfedc_ba98_7654_3210;

unsafe fn sample<P: NativeProvider>(
  context: &NativeExecutionContext<'_, P>,
  receiver: u64
) -> Result<Observation, ContextError> {
  unsafe { super::sample(context, receiver, 0x126b2e0) }
}

struct Provider {
  bytes: Mutex<Vec<u8>>,
  admission: Admission,
  generation: AtomicU64,
  character_reads: AtomicUsize,
  mutate_slot_on_copy: AtomicBool,
  invalidate_on_copy: AtomicBool,
  short_player: AtomicBool,
  modern: AtomicBool
}

impl Provider {
  fn new() -> Self {
    let mut bytes = vec![0; 0x100000];
    for (id, instruction, target) in [
      (Binding_e1ee960843c3::SPEC.id, 0x2000, FRAMEWORK_SLOT),
      (Binding_3cab855d1479::SPEC.id, 0x2100, PLAYER_SLOT),
      (Binding_bcbe98c13595::SPEC.id, 0x2200, GAME),
      (Binding_a757f79e8a4e::SPEC.id, 0x2300, STATUS),
      (Binding_e9f1e868d068::SPEC.id, 0x2400, CONDITIONS),
      (Binding_4098d7e8f12f::SPEC.id, 0x2500, PARTY),
      (Binding_98f55843adb9::SPEC.id, 0x2600, INSTANCE),
      (Binding_b6f31e1a2248::SPEC.id, 0x2700, HOUSING_SLOT)
    ] {
      let BindingRoute::Static(route) = crate::recovered33::BINDINGS.entry(id).unwrap().route else {
        panic!("static fixture route");
      };
      let RelativeFollow::Explicit { offsets } = route.signature.follow() else {
        panic!("explicit relative fixture route");
      };
      assert_eq!(offsets.len(), 1);
      let offset = usize::from(offsets[0]);
      let pattern = route.signature.bytes();
      bytes[instruction..instruction + pattern.len()].copy_from_slice(pattern);
      let relative = i32::try_from(target as i64 - (instruction + offset + 4) as i64).unwrap();
      bytes[instruction + offset..instruction + offset + 4].copy_from_slice(&relative.to_le_bytes());
    }
    // Literal offsets and values are independent of generated Rust constants.
    for (address, pointer) in [
      (FRAMEWORK_SLOT, FRAMEWORK as u64),
      (PLAYER_SLOT, PLAYER as u64),
      (FRAMEWORK + 0x2c00, UI as u64),
      (UI + 0x88fb0, LOBBY as u64),
      (LOBBY, BASE + 0x126b2e0),
      (LOBBY + 8, UI as u64)
    ] {
      bytes[address..address + 8].copy_from_slice(&pointer.to_le_bytes());
    }
    bytes[LOBBY + 0x9ee9] = 1;
    bytes[PLAYER + 0x30..PLAYER + 0x30 + 12].copy_from_slice(b"Mimiku Miku\0");
    bytes[PLAYER + 0x8a] = 1;
    bytes[PLAYER + 0x1b0] = 10;
    bytes[PLAYER + 0x14d8] = 21;
    bytes[PLAYER + 0x14d9] = 60;
    bytes[GAME + 0xa64..GAME + 0xa68].copy_from_slice(&2u32.to_le_bytes());
    bytes[GAME + 0xa6c..GAME + 0xa70].copy_from_slice(&132u32.to_le_bytes());
    bytes[GAME + 0xa88..GAME + 0xa8c].copy_from_slice(&2u32.to_le_bytes());
    bytes[PLAYER + 0x74..PLAYER + 0x78].copy_from_slice(&0x12345678u32.to_le_bytes());
    bytes[PLAYER + 0x14b8..PLAYER + 0x14be].copy_from_slice(b"ABCDEF");
    bytes[STATUS] = 1;
    bytes[STATUS + 0x54..STATUS + 0x58].copy_from_slice(&0x12345678u32.to_le_bytes());
    bytes[STATUS + 0x58..STATUS + 0x60].copy_from_slice(&CONTENT.to_le_bytes());
    bytes[FRAMEWORK + 0x24..FRAMEWORK + 0x28].copy_from_slice(&12u32.to_le_bytes());
    bytes[FRAMEWORK + 0x28..FRAMEWORK + 0x30].copy_from_slice(&(ENTRIES as u64).to_le_bytes());
    for (index, value) in [(9, CONTENT as u32), (10, (CONTENT >> 32) as u32), (11, 21)] {
      let entry = ENTRIES + index * 56;
      bytes[entry + 0x18..entry + 0x1c].copy_from_slice(&2u32.to_le_bytes());
      bytes[entry + 0x20..entry + 0x24].copy_from_slice(&value.to_le_bytes());
    }
    bytes[PARTY + 0x331c] = 4;
    bytes[INSTANCE + 0x18..INSTANCE + 0x1c].copy_from_slice(&2u32.to_le_bytes());
    bytes[HOUSING_SLOT..HOUSING_SLOT + 8].copy_from_slice(&(HOUSING as u64).to_le_bytes());
    Self {
      bytes: Mutex::new(bytes),
      admission: Admission::new(),
      generation: AtomicU64::new(1),
      character_reads: AtomicUsize::new(0),
      mutate_slot_on_copy: AtomicBool::new(false),
      invalidate_on_copy: AtomicBool::new(false),
      short_player: AtomicBool::new(false),
      modern: AtomicBool::new(false)
    }
  }

  fn put(&self, address: usize, value: &[u8]) {
    self.bytes.lock().unwrap()[address..address + value.len()].copy_from_slice(value);
  }
}

impl NativeProvider for Provider {
  fn identity(&self) -> ModuleIdentity {
    ModuleIdentity {
      profile_id: crate::recovered33::BINDINGS.profile_id,
      module_id: 0x4646_585f_4d41_494e,
      image_base: BASE,
      image_size: 0xff000
    }
  }
  fn generation(&self) -> u64 {
    self.generation.load(Ordering::Acquire)
  }
  fn read_exact(&self, address: u64, output: &mut [u8]) -> Result<(), ProviderError> {
    assert!(self.admission.active() > 0, "admission spans every native read");
    let mut bytes = self.bytes.lock().unwrap();
    let start = usize::try_from(address).map_err(|_| ProviderError::ReadFailed)?;
    let end = start.checked_add(output.len()).ok_or(ProviderError::ReadFailed)?;
    output.copy_from_slice(bytes.get(start..end).ok_or(ProviderError::ReadFailed)?);
    if start == PLAYER && output.len() == 0x27b0 {
      self.character_reads.fetch_add(1, Ordering::Relaxed);
      if self.mutate_slot_on_copy.swap(false, Ordering::AcqRel) {
        bytes[PLAYER_SLOT..PLAYER_SLOT + 8].fill(0);
      }
      if self.invalidate_on_copy.swap(false, Ordering::AcqRel) {
        self.generation.fetch_add(1, Ordering::AcqRel);
      }
    }
    Ok(())
  }
  fn find_signature(&self, signature: &Signature<'_>) -> Result<Vec<u64>, ProviderError> {
    assert!(self.admission.active() > 0);
    Ok(
      self.bytes.lock().unwrap()[0x2000..0x2800]
        .windows(signature.bytes().len())
        .enumerate()
        .filter_map(|(i, bytes)| signature.matches(bytes).then_some((0x2000 + i) as u64))
        .collect()
    )
  }
  fn is_readable(&self, address: u64, length: u64) -> bool {
    if self.short_player.load(Ordering::Acquire) && address == PLAYER as u64 && length >= 0x27b0 {
      return false;
    }
    address >= BASE && length > 0 && address.checked_add(length).is_some_and(|end| end <= 0x100000)
  }
  fn is_executable(&self, _: u64, _: TargetDomain) -> bool {
    false
  }
  fn binding_profile(&self) -> Result<&BindingProfile, ProviderError> {
    Ok(if self.modern.load(Ordering::Acquire) {
      &andromeda_ffxiv_api::native::binding_metadata::PINNED_BINDING_PROFILE
    } else {
      &crate::recovered33::BINDINGS
    })
  }
  fn acquire_admission(&self) -> Result<AdmissionGuard, ProviderError> {
    self.admission.admit().map_err(|_| ProviderError::Unavailable)
  }
}

#[test]
fn recovered_sampler_uses_lobby_state_and_copied_fields_across_player_edges() {
  let provider = Provider::new();
  let context = unsafe { NativeExecutionContext::new(&provider) };
  let Observation::Ready(ready) = (unsafe { sample(&context, FRAMEWORK as u64) }).unwrap() else {
    panic!("positive generated sample");
  };
  assert_eq!(&ready.character_name[..11], b"Mimiku Miku");
  assert_eq!(
    (ready.job_id, ready.level, ready.online_status_id),
    (Some(21), Some(60), Some(10))
  );
  assert_eq!((ready.territory_id, ready.loading_state, ready.online), (132, 2, true));
  assert!(ready.condition_flags.is_some());
  assert_eq!(
    (ready.current_world_id, ready.home_world_id, ready.content_id),
    (Some(21), Some(21), Some(CONTENT))
  );
  assert_eq!(ready.free_company_tag, Some(*b"ABCDEF\0"));
  assert_eq!((ready.party_count, ready.map_id), (Some(4), 2));
  provider.put(PLAYER_SLOT, &0u64.to_le_bytes());
  assert!(matches!(
    unsafe { sample(&context, FRAMEWORK as u64) }.unwrap(),
    Observation::PlayerMissing
  ));
  provider.put(LOBBY + 0x9ee9, &[0]);
  assert!(matches!(
    unsafe { sample(&context, FRAMEWORK as u64) }.unwrap(),
    Observation::LoggedOut
  ));
  provider.put(PLAYER_SLOT, &(PLAYER as u64).to_le_bytes());
  assert!(matches!(
    unsafe { sample(&context, FRAMEWORK as u64) }.unwrap(),
    Observation::LoggedOut
  ));
  assert_eq!(
    provider.character_reads.load(Ordering::Acquire),
    1,
    "logout must not infer login from player presence"
  );
  provider.put(LOBBY + 0x9ee9, &[1]);
  provider.put(PLAYER + 0x14d8, &[19]);
  let Observation::Ready(next) = (unsafe { sample(&context, FRAMEWORK as u64) }).unwrap() else {
    panic!()
  };
  assert_eq!(next.job_id, Some(19));
  assert_eq!(ready.job_id, Some(21), "previous sample owns its values");
  assert!(provider.admission.is_quiescent());
  println!("RECOVERED_33_SAMPLER_BODY_DONE ready=2 absence=1 logout=2");
}

#[test]
fn recovered_sampler_rejects_cross_family_stale_short_and_changed_objects() {
  for case in 0..7 {
    let provider = Provider::new();
    let context = unsafe { NativeExecutionContext::new(&provider) };
    match case {
      0 => provider.modern.store(true, Ordering::Release),
      1 => provider.short_player.store(true, Ordering::Release),
      2 => provider.mutate_slot_on_copy.store(true, Ordering::Release),
      3 => provider.invalidate_on_copy.store(true, Ordering::Release),
      4 => provider.put(LOBBY + 8, &0u64.to_le_bytes()),
      5 => provider.put(LOBBY + 0x9ee9, &[2]),
      6 => {
        provider.admission.close();
      }
      _ => unreachable!()
    }
    assert!(unsafe { sample(&context, FRAMEWORK as u64) }.is_err(), "case {case}");
    assert!(provider.admission.is_quiescent());
  }
  let provider = Provider::new();
  let context = unsafe { NativeExecutionContext::new(&provider) };
  assert!(unsafe { sample(&context, FRAMEWORK as u64 + 8) }.is_err());
  println!("RECOVERED_33_SAMPLER_REJECTION_BODY_DONE cases=8");
}

fn ready(provider: &Provider) -> PresenceSample {
  let context = unsafe { NativeExecutionContext::new(provider) };
  let Observation::Ready(value) = (unsafe { sample(&context, FRAMEWORK as u64) }).unwrap() else {
    panic!("ready")
  };
  value
}

#[test]
fn recovered_identity_requires_received_local_and_config_agreement() {
  for (address, value) in [
    (STATUS, vec![0]),
    (STATUS + 0x54, 42u32.to_le_bytes().to_vec()),
    (ENTRIES + 9 * 56 + 0x20, 42u32.to_le_bytes().to_vec()),
    (ENTRIES + 11 * 56 + 0x18, 1u32.to_le_bytes().to_vec()),
    (ENTRIES + 11 * 56 + 0x20, 65536u32.to_le_bytes().to_vec()),
    (FRAMEWORK + 0x24, 11u32.to_le_bytes().to_vec())
  ] {
    let provider = Provider::new();
    assert_eq!(ready(&provider).current_world_id, Some(21));
    provider.put(address, &value);
    assert_eq!(ready(&provider).current_world_id, None, "address {address:x}");
  }
  let provider = Provider::new();
  for (address, value) in [(FRAMEWORK + 0xd8, 0x12000u64), (0x12018, 0x14000)] {
    provider.put(address, &value.to_le_bytes());
  }
  provider.put(0x12014, &12u32.to_le_bytes());
  provider.put(0x14000 + 11 * 56 + 0x18, &2u32.to_le_bytes());
  provider.put(0x14000 + 11 * 56 + 0x20, &99u32.to_le_bytes());
  assert_eq!(
    ready(&provider).current_world_id,
    Some(99),
    "override precedes local entries"
  );
  provider.put(0x14000 + 11 * 56 + 0x18, &1u32.to_le_bytes());
  assert_eq!(
    ready(&provider).current_world_id,
    None,
    "wrong nonzero type must not fall through"
  );
  provider.put(0x120c8, &(FRAMEWORK as u64 + 0x10).to_le_bytes());
  assert_eq!(ready(&provider).current_world_id, None, "cycles terminate");
  provider.put(FRAMEWORK + 0xd8, &0xffff_ffff_ffff_f000u64.to_le_bytes());
  assert_eq!(
    ready(&provider).current_world_id,
    None,
    "unreadable override cannot be skipped"
  );
  provider.put(FRAMEWORK + 0xd8, &0x12000u64.to_le_bytes());
  for index in 0..9 {
    provider.put(
      0x12000 + index * 0x200 + 0xc8,
      &(0x12200u64 + index as u64 * 0x200).to_le_bytes()
    );
  }
  assert_eq!(ready(&provider).current_world_id, None, "depth is bounded");
  println!(
    "RECOVERED_IDENTITY_BODY_DONE received_local_config=matched override=precedence wrong_type_cycle_unreadable=rejected"
  );
}

#[test]
fn recovered_partial_conditions_housing_and_party_keep_truthful_knownness() {
  use andromeda_ffxiv_api::presence_state::*;
  let provider = Provider::new();
  // Historical 35 is fishing, not the modern cutscene-occupation meaning.
  provider.put(CONDITIONS + 35, &[1]);
  let (flags, known) = ready(&provider).condition_flags.unwrap().copied();
  assert!(flags.iter().all(|v| *v == 0));
  assert_eq!(known, KNOWN_DUTY_CONDITION | KNOWN_CUTSCENE_CONDITIONS);
  for (native, public) in [(26, 34), (27, 35), (50, 58), (70, 78)] {
    provider.put(CONDITIONS + native, &[1]);
    let (flags, _) = ready(&provider).condition_flags.unwrap().copied();
    assert_eq!(flags[public], 1);
    provider.put(CONDITIONS + native, &[0]);
  }
  provider.put(CONDITIONS + 26, &[2]);
  assert!(ready(&provider).condition_flags.is_none());
  provider.put(PARTY + 0x331c, &[9]);
  assert_eq!(ready(&provider).party_count, None);
  provider.put(PARTY + 0x331c, &[0]);
  assert_eq!(ready(&provider).party_count, Some(0));
  provider.put(HOUSING + 0x10, &(LAND as u64).to_le_bytes());
  provider.put(LAND + 0x8fd0, &((339u64 << 32) | (5 << 16)).to_le_bytes());
  let value = ready(&provider);
  assert_eq!(
    (value.housing_ward, value.housing_original_territory_id),
    (Some(5), Some(339))
  );
  provider.put(LAND + 0x8fd0, &u64::MAX.to_le_bytes());
  assert_eq!(ready(&provider).housing_ward, None);
  provider.put(LAND + 0x8fd0, &(339u64 << 32).to_le_bytes());
  assert_eq!(ready(&provider).housing_ward, Some(0), "first ward is valid");
  provider.put(HOUSING + 8, &u64::MAX.to_le_bytes());
  assert_eq!(ready(&provider).housing_ward, None, "unreadable outdoor precedence");
  provider.put(HOUSING + 8, &0u64.to_le_bytes());
  provider.put(GAME + 0xa64, &1u32.to_le_bytes());
  assert_eq!(
    ready(&provider).housing_ward,
    None,
    "transition is not a fresh housing observation"
  );
  println!(
    "RECOVERED_PARTIAL_BODY_DONE conditions=4 fishing=excluded party_bounds=checked housing=sentinel_precedence_transition"
  );
}

#[test]
fn recovered_instance_needs_witnessed_change_and_resets_at_boundaries() {
  use crate::recovered33::instance::InstanceFreshness;
  let provider = Provider::new();
  let mut tracker = InstanceFreshness::default();
  let mut sample = ready(&provider);
  tracker.apply(0, &mut sample);
  assert_eq!(sample.public_instance_id, None, "persisted initial value");
  provider.put(INSTANCE + 0x18, &3u32.to_le_bytes());
  let mut sample = ready(&provider);
  tracker.apply(0, &mut sample);
  assert_eq!(sample.public_instance_id, Some(3));
  for boundary in 0..6 {
    let mut sample = ready(&provider);
    match boundary {
      0 => sample.loading_state = 1,
      1 => sample.territory_id = 418,
      2 => sample.content_id = Some(123),
      3 => sample.public_instance_id = None,
      4 => tracker.reset(),
      5 => {}
      _ => unreachable!()
    }
    tracker.apply(if boundary == 5 { 1 } else { 0 }, &mut sample);
    assert_eq!(sample.public_instance_id, None, "boundary {boundary}");
    let mut baseline = ready(&provider);
    tracker.apply(0, &mut baseline);
    provider.put(INSTANCE + 0x18, &(boundary + 4u32).to_le_bytes());
    let mut fresh = ready(&provider);
    tracker.apply(0, &mut fresh);
    assert!(fresh.public_instance_id.is_some());
  }
  println!("RECOVERED_INSTANCE_BODY_DONE initial=unknown witnessed_change=known reset_boundaries=6");
}
