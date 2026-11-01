//! Actual MinHook producer execution in a retained independently compiled C DLL.
use super::*;
use crate::profiles;
use andromeda_common::services::CommonServices;
use andromeda_ffxiv_api::native::{binding_metadata::*, event_bindings::metadata::*};
use andromeda_native::{
  GenericBuildProfile,
  support::{BindingEntry, BindingRoute, RelativeFollow, Signature, StaticIndirection, StaticRoute}
};
use windows::{
  Win32::{
    Foundation::HMODULE,
    System::LibraryLoader::{GetProcAddress, LoadLibraryW}
  },
  core::{PCSTR, PCWSTR}
};

pub(super) unsafe fn export<F: Copy>(module: u64, name: &'static [u8]) -> F {
  let address = unsafe { GetProcAddress(HMODULE(module as *mut _), PCSTR(name.as_ptr())) }.expect("fixture export");
  unsafe { std::mem::transmute_copy(&address) }
}

fn static_entry<B: Binding>(marker: &'static [u8; 12], length: u64) -> BindingEntry {
  BindingEntry::new(
    B::SPEC.id,
    B::SPEC.abi,
    B::SPEC.layout,
    BindingRoute::Static(StaticRoute {
      module_id: PINNED_MODULE_ID,
      signature: Signature::new(marker, &[255, 255, 255, 255, 255, 255, 255, 255, 0, 0, 0, 0])
        .with_follow(RelativeFollow::Explicit { offsets: &[8] }),
      indirection: StaticIndirection::Pointer,
      length
    })
  )
}

pub(super) fn native_fixture() -> (
  CommonServices,
  andromeda_abi::AnModuleV1,
  Arc<FfxivNativeRuntime<'static>>
) {
  let path = std::env::var("ANDROMEDA_EVENT_PRODUCER_DLL").expect("fixture DLL path");
  let wide = path.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
  let module = unsafe { LoadLibraryW(PCWSTR(wide.as_ptr())) }.expect("load fixture");
  let services = CommonServices::new();
  let (metadata, retained) = services.open_module_retained(0xe731, "event-producer.dll").unwrap();
  assert_eq!(metadata.handle, module.0 as u64);
  let reset = unsafe { export::<unsafe extern "system" fn() -> i32>(metadata.handle, b"producer_reset\0") };
  assert_eq!(unsafe { reset() }, 1);
  let mut entries = EVENT_ENTRIES.to_vec();
  entries.extend_from_slice(andromeda_ffxiv_api::native::lifecycle_bindings::metadata::LIFECYCLE_ENTRIES);
  entries.extend_from_slice(andromeda_ffxiv_api::native::addon_initialization::ADDON_INITIALIZATION_ENTRIES);
  entries.push(entries_026::ENTRY_b1b8f47102d5);
  entries.extend(
    binding_metadata::PINNED_PROFILE_ENTRIES
      .iter()
      .filter(|entry| super::addon_routes::FROZEN_IDS.contains(&entry.id))
      .copied()
  );
  entries[0] =
    static_entry::<FrameworkInstanceBinding>(&[0xd1, 0x71, 0xa9, 0x31, 0x22, 0xe7, 0x14, 0x91, 0, 0, 0, 0], 13784);
  entries.push(entries_000::ENTRY_aaf5ef350894);
  entries.push(entries_020::ENTRY_84451f1ff796);
  entries.push(entries_021::ENTRY_1f8ee159737b);
  entries.extend([
    entries_024::ENTRY_ddb6b8b77bf0,
    entries_024::ENTRY_f4558cc479a0,
    entries_015::ENTRY_0c9a9c1605f0,
    entries_015::ENTRY_8efd28160c46,
    entries_015::ENTRY_374cf77926ba,
    entries_015::ENTRY_47971156325d
  ]);
  entries.extend([
    entries_020::ENTRY_319d284805d3,
    entries_026::ENTRY_9050f3def796,
    entries_015::ENTRY_483bc17aed59
  ]);
  entries.push(static_entry::<Binding_c55cdb79d3f0>(
    &[0xd2, 0x72, 0xa9, 0x31, 0x22, 0xe7, 0x14, 0x92, 0, 0, 0, 0],
    116
  ));
  entries.push(static_entry::<Binding_d5f3462815a7>(
    &[0xd3, 0x73, 0xa9, 0x31, 0x22, 0xe7, 0x14, 0x93, 0, 0, 0, 0],
    19744
  ));
  let bindings = Box::leak(Box::new(BindingProfile::new(
    0xe731,
    Box::leak(entries.into_boxed_slice())
  )));
  let fingerprint = profiles::ffxiv_identity(metadata.sha256);
  let generic = Box::leak(Box::new(GenericBuildProfile {
    fingerprint: fingerprint.clone(),
    opaque_version: None,
    bindings
  }));
  let mut profile = profiles::PINNED_METADATA_PROFILE.clone();
  profile.generic = Some(generic);
  profile.fingerprint = fingerprint.clone();
  profile.test_only = true;
  profile.selectable = true;
  profile.chat = None;
  let catalog = Box::leak(Box::new([profile]));
  let authorization = FfxivNativeRuntime::select_test_catalog(catalog, &fingerprint).unwrap();
  let runtime =
    Arc::new(FfxivNativeRuntime::new(services.clone(), 0xe731, retained, &fingerprint, authorization).unwrap());
  (services, metadata, runtime)
}

#[test]
#[ignore = "requires independently compiled event_producer.c DLL; run the producer fixture driver"]
fn real_hooks_acquire_receivers_on_tick_and_queue_copied_events() {
  let (services, metadata, runtime) = native_fixture();
  let producer = Producer::new(Arc::clone(&runtime)).unwrap();
  let interception = super::interception_fixture::NativeInterception::new(&producer, metadata.handle);
  let lifecycle = super::lifecycle_fixture::NativeLifecycle::new(&producer, metadata.handle);
  let first_setup =
    super::addon_fixture::FirstSetup::new(&lifecycle.service, lifecycle.first_setup_context, metadata.handle);
  // The callback implementation/ABI is generic; only this native Tick source
  // and its verified receiver acquisition are specific to this game adapter.
  use andromeda_abi::{AN_OK, AN_STATUS_REVOKED, AnStatus, framework::AnFrameworkV1};
  use andromeda_common::{
    adapters::{AdapterEventDrain, InterfaceProvider, SessionAccess},
    framework::FrameworkService
  };
  struct Access(std::sync::Mutex<Vec<usize>>);
  impl SessionAccess for Access {
    fn validate(&self, context: *mut core::ffi::c_void) -> Result<u64, AnStatus> {
      self
        .0
        .lock()
        .unwrap()
        .iter()
        .position(|c| *c == context as usize)
        .map(|i| i as u64 + 1)
        .ok_or(AN_STATUS_REVOKED)
    }
  }
  let framework_context = Box::leak(Box::new(0u8)) as *mut u8 as usize;
  let framework_access = Arc::new(Access(std::sync::Mutex::new(vec![framework_context])));
  let framework = FrameworkService::new(producer.callbacks.clone(), framework_access.clone()).unwrap();
  framework.bind_session(1, framework_context).unwrap();
  producer.attach_framework(framework.clone()).unwrap();
  let condition = super::condition_delivery::Service::new(
    Arc::clone(&producer.condition_stream),
    producer.callbacks.clone(),
    framework_access.clone()
  )
  .unwrap();
  condition.bind_session(1, framework_context).unwrap();
  let condition_table = condition.resolve(framework_context as *mut _).unwrap();
  let condition_client_begin = unsafe {
    export::<
      unsafe extern "C" fn(
        *const andromeda_ffxiv_api::condition::AnFfxivConditionV1,
        *mut core::ffi::c_void
      ) -> AnStatus
    >(metadata.handle, b"condition_client_begin\0")
  };
  let condition_client_probe =
    unsafe { export::<unsafe extern "C" fn(*mut u64)>(metadata.handle, b"condition_client_probe\0") };
  let condition_client_snapshot = unsafe {
    export::<unsafe extern "C" fn(*mut u64, *mut u8) -> AnStatus>(metadata.handle, b"condition_client_snapshot\0")
  };
  let condition_client_probe_packet = unsafe {
    export::<unsafe extern "C" fn(u32, *mut u64, *mut u8) -> AnStatus>(
      metadata.handle,
      b"condition_client_probe_packet\0"
    )
  };
  let condition_client_end =
    unsafe { export::<unsafe extern "C" fn() -> AnStatus>(metadata.handle, b"condition_client_end\0") };
  assert_eq!(
    unsafe { condition_client_begin(condition_table.as_ptr().cast(), framework_context as *mut _) },
    AN_OK
  );
  assert_eq!(condition.activate_session(1), AN_OK);
  use andromeda_ffxiv_api::condition::{
    EVENT_PRODUCER_READY, EVENT_RESYNC_REPLACEMENT, EVENT_STATE_KNOWN, KIND_CHANGED, KIND_RESYNC,
    RESYNC_REASON_MISSING_SAMPLE, RESYNC_REASON_NONE, SNAPSHOT_PRODUCER_READY, SNAPSHOT_STATE_KNOWN
  };
  let condition_snapshot = || {
    let mut metadata = [0; 5];
    let mut flags = [0; andromeda_ffxiv_api::condition::CONDITION_FLAG_COUNT];
    assert_eq!(
      unsafe { condition_client_snapshot(metadata.as_mut_ptr(), flags.as_mut_ptr()) },
      AN_OK
    );
    (metadata, flags)
  };
  let condition_packet = |index| {
    let mut metadata = [0; 10];
    let mut flags = [0; andromeda_ffxiv_api::condition::CONDITION_FLAG_COUNT];
    assert_eq!(
      unsafe { condition_client_probe_packet(index, metadata.as_mut_ptr(), flags.as_mut_ptr()) },
      AN_OK
    );
    (metadata, flags)
  };
  let table = framework.resolve(framework_context as *mut _).unwrap().as_ptr() as usize;
  let client_begin = unsafe {
    export::<unsafe extern "C" fn(*const AnFrameworkV1, *mut core::ffi::c_void) -> AnStatus>(
      metadata.handle,
      b"framework_client_begin\0"
    )
  };
  let client_probe = unsafe { export::<unsafe extern "C" fn(*mut u64)>(metadata.handle, b"framework_client_probe\0") };
  let client_end = unsafe { export::<unsafe extern "C" fn() -> AnStatus>(metadata.handle, b"framework_client_end\0") };
  assert_eq!(
    std::thread::spawn(move || unsafe { client_begin(table as *const _, framework_context as *mut _) })
      .join()
      .unwrap(),
    AN_OK
  );
  let framework_probe = || {
    let mut result = [0; 8];
    unsafe { client_probe(result.as_mut_ptr()) };
    result
  };
  assert_eq!(framework_probe()[..3], [0, 0, 0]);
  assert_eq!(framework.activate_session(1), AN_OK);
  let _ = min_hook_rs::initialize();
  let bootstrap_started = std::time::Instant::now();
  producer.start().unwrap();
  std::thread::sleep(std::time::Duration::from_millis(75));
  assert!(
    producer.tick_hook.get().is_none(),
    "no fabricated receiver while Framework is absent"
  );
  unsafe { export::<unsafe extern "system" fn()>(metadata.handle, b"producer_publish_framework\0")() };
  let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
  while producer.tick_hook.get().is_none() && std::time::Instant::now() < deadline {
    std::thread::sleep(std::time::Duration::from_millis(10));
  }
  assert!(
    producer.tick_hook.get().is_some(),
    "actual tick hook installed after data-only bootstrap"
  );
  let bootstrap_elapsed = bootstrap_started.elapsed();
  let tick = unsafe { export::<unsafe extern "system" fn() -> u8>(metadata.handle, b"producer_run_tick\0") };
  first_setup.before_first_tick();
  let logout = unsafe { export::<unsafe extern "system" fn(i32, i32)>(metadata.handle, b"producer_run_logout\0") };
  let flags = unsafe { export::<unsafe extern "system" fn(i32, u32)>(metadata.handle, b"producer_flags\0") };
  let counter = unsafe { export::<unsafe extern "system" fn(u32) -> u32>(metadata.handle, b"producer_counter\0") };
  let switch_ui = unsafe { export::<unsafe extern "system" fn()>(metadata.handle, b"producer_switch_ui\0") };
  unsafe { flags(111, 1) };
  assert_eq!(unsafe { counter(2) }, 0, "UI getter never runs on the bootstrap worker");
  // An actual cold scan is now impossible. Prove that negative control, then
  // require the *first* real native tick to finish setup and sample successfully.
  use windows::Win32::System::Memory::{PAGE_NOACCESS, PAGE_READWRITE, VirtualProtect};
  let scan_page = unsafe {
    export::<unsafe extern "system" fn() -> *mut core::ffi::c_void>(metadata.handle, b"producer_scan_only_page\0")()
  };
  assert_eq!(scan_page as usize % 4096, 0);
  let mut previous = PAGE_READWRITE;
  unsafe { VirtualProtect(scan_page, 4096, PAGE_NOACCESS, &mut previous) }.unwrap();
  struct RestorePage(
    *mut core::ffi::c_void,
    windows::Win32::System::Memory::PAGE_PROTECTION_FLAGS
  );
  impl Drop for RestorePage {
    fn drop(&mut self) {
      let mut ignored = PAGE_NOACCESS;
      unsafe { VirtualProtect(self.0, 4096, self.1, &mut ignored) }.unwrap();
    }
  }
  let restore = RestorePage(scan_page, previous);
  let cold = services
    .scan(
      0xe731,
      metadata.handle,
      metadata.generation,
      0,
      metadata.size,
      &[0xd1, 0x71, 0xa9, 0x31, 0x22, 0xe7, 0x14, 0x91, 0, 0, 0, 0],
      &[1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0],
      1
    )
    .unwrap_err();
  assert!(matches!(
    cold.status,
    andromeda_abi::AN_STATUS_FAULT | andromeda_abi::AN_STATUS_PARTIAL
  ));
  let first_tick_started = std::time::Instant::now();
  assert_eq!(unsafe { tick() }, 1);
  let first_tick_elapsed = first_tick_started.elapsed();
  first_setup.after_first_tick();
  assert!(
    producer.logout_hook.get().is_some(),
    "Logout hook installed from the actual framework callback"
  );
  assert!(producer.stream.snapshot().ready);
  assert_eq!(producer.stream.snapshot().state, stream::ClientState::LoggedIn);
  assert_eq!(producer.stream.snapshot().sequence, 0, "late baseline is not Login");
  assert_eq!(unsafe { counter(2) }, 1, "UI getter runs only from the native tick");
  assert_eq!(unsafe { counter(3) }, 1, "agent getter runs only from the native tick");
  let mut condition_probe = [0; 9];
  unsafe { condition_client_probe(condition_probe.as_mut_ptr()) };
  assert_eq!(
    condition_probe[0], 0,
    "first complete native condition sample seeds quietly"
  );
  assert_eq!(condition_probe[1], 0);
  let (first_condition_snapshot, first_condition_flags) = condition_snapshot();
  assert_eq!(
    first_condition_snapshot[..4],
    [u64::from(SNAPSHOT_PRODUCER_READY | SNAPSHOT_STATE_KNOWN), 0, 0, 0]
  );
  assert_eq!(first_condition_flags[111], 1);
  assert_eq!(first_condition_flags.iter().filter(|value| **value != 0).count(), 1);
  println!(
    "EVENT_STARTUP_WARM_BODY_DONE cold_scan=blocked first_tick=ready bootstrap_ms={:.3} first_tick_ms={:.3}",
    bootstrap_elapsed.as_secs_f64() * 1000.0,
    first_tick_elapsed.as_secs_f64() * 1000.0
  );
  drop(restore);
  interception.verify();
  lifecycle.verify();
  let agents = super::agent_fixture::Agents::new(&lifecycle.service, lifecycle.context, metadata.handle);
  let addons = super::addon_fixture::Addons::new(&lifecycle.service, lifecycle.context, metadata.handle);
  let first_framework = framework_probe();
  assert_eq!(first_framework[..3], [1, 1, 0]);
  assert_ne!(
    first_framework[3], first_framework[4],
    "callbacks run on native Tick, not the subscription worker"
  );
  assert_eq!(first_framework[5..], [1, 1, 0]);
  let example = std::env::var("ANDROMEDA_FFXIV_EVENTS_PLUGIN").ok().map(|path| {
    super::example_fixture::Example::new(&producer, &path, &framework, |context| {
      let mut contexts = framework_access.0.lock().unwrap();
      contexts.push(context);
      contexts.len() as u64
    })
  });
  if let Some(example) = &example {
    assert_eq!(example.counts()[..3], [0, 0, 0]);
  }
  unsafe { logout(2, 90002) };
  if let Some(example) = &example {
    assert_eq!(example.counts()[1], 0, "native hook must not invoke a plugin callback");
    assert_eq!(example.drain(), 2);
    assert_eq!(example.counts()[..3], [0, 1, 0]);
    example.draw();
  }
  assert!(matches!(
    producer.stream.pending(1),
    stream::Pending::Event(stream::Event {
      logout: true,
      parameters: Some((2, 90002)),
      ..
    })
  ));
  assert_eq!(unsafe { counter(1) }, 1, "original Logout chained once");
  if let Some(example) = &example {
    example.tick_during_render(tick);
  } else {
    assert_eq!(unsafe { tick() }, 1);
  }
  assert_eq!(producer.stream.snapshot().sequence, 2);
  let second_framework = framework_probe();
  assert_eq!(second_framework[..3], [2, 2, 0]);
  assert_eq!(
    second_framework[6..],
    [1, 2],
    "task submitted inside Update waits until the next native tick"
  );
  if let Some(example) = &example {
    example.verify_framework(tick);
  }
  agents.verify(&runtime, tick);
  addons.verify(tick);
  first_setup.between_ticks();
  first_setup.discovery_does_not_replay(tick);
  if let Some(example) = &example {
    assert_eq!(example.drain(), 2);
    assert_eq!(example.counts()[..3], [1, 1, 0]);
  }
  let logout_count_before_condition = unsafe { counter(1) };
  let tick_before_condition = unsafe { counter(0) };
  unsafe {
    flags(-1, 1);
    tick();
  }
  assert_eq!(
    unsafe { counter(0) },
    tick_before_condition + 1,
    "original Tick chained for changed sample"
  );
  let native_tick_after_change = unsafe { counter(0) };
  unsafe { condition_client_probe(condition_probe.as_mut_ptr()) };
  assert_eq!(
    condition_probe[0], 0,
    "condition callback is not executed in the native detour"
  );
  let mut condition_pass = condition.begin_pass().unwrap();
  assert!(condition_pass.step().unwrap().is_some());
  assert!(condition_pass.step().unwrap().is_none());
  drop(condition_pass);
  unsafe { condition_client_probe(condition_probe.as_mut_ptr()) };
  assert_eq!(condition_probe[0], 1);
  assert_eq!(condition_probe[1], 0);
  assert_eq!(
    condition_probe[2], condition_probe[3],
    "condition callback uses its selected render owner"
  );
  assert_eq!(
    condition_probe[4],
    u64::from(native_tick_after_change),
    "condition callback runs after original Tick"
  );
  assert_eq!(condition_probe[5..], [1, 1, 111, 0]);
  let (first_packet, first_packet_flags) = condition_packet(0);
  assert_eq!(
    first_packet[0..8],
    [
      1,
      0,
      0,
      0,
      u64::from(KIND_CHANGED),
      3,
      u64::from(RESYNC_REASON_NONE),
      111
    ]
  );
  assert_eq!(first_packet[8], 0);
  assert_eq!(first_packet[9], u64::from(native_tick_after_change));
  assert_eq!(first_packet_flags[111], 0);

  let missing_tick_before = unsafe { counter(0) };
  unsafe {
    export::<unsafe extern "system" fn(u32)>(metadata.handle, b"producer_condition_singleton\0")(0);
    tick();
  }
  assert_eq!(
    unsafe { counter(0) },
    missing_tick_before + 1,
    "original Tick chained for missing sample"
  );
  unsafe { condition_client_probe(condition_probe.as_mut_ptr()) };
  assert_eq!(
    condition_probe[0], 1,
    "missing sample does not callback in the native detour"
  );
  let (missing_snapshot, missing_flags) = condition_snapshot();
  assert_eq!(missing_snapshot[..4], [u64::from(SNAPSHOT_PRODUCER_READY), 2, 1, 0]);
  assert!(missing_flags.iter().all(|value| *value == 0));
  let mut missing_pass = condition.begin_pass().unwrap();
  assert!(missing_pass.step().unwrap().is_some());
  assert!(missing_pass.step().unwrap().is_none());
  drop(missing_pass);
  unsafe { condition_client_probe(condition_probe.as_mut_ptr()) };
  assert_eq!(condition_probe[0], 2);
  let (missing_packet, missing_packet_flags) = condition_packet(1);
  assert_eq!(
    missing_packet[0..8],
    [
      2,
      1,
      0,
      0,
      u64::from(KIND_RESYNC),
      u64::from(EVENT_PRODUCER_READY | EVENT_RESYNC_REPLACEMENT),
      u64::from(RESYNC_REASON_MISSING_SAMPLE),
      0
    ]
  );
  assert_eq!(missing_packet[8], 0);
  assert_eq!(missing_packet[9], u64::from(missing_tick_before + 1));
  assert!(missing_packet_flags.iter().all(|value| *value == 0));

  let repeated_missing_before = unsafe { counter(0) };
  unsafe { tick() };
  assert_eq!(
    unsafe { counter(0) },
    repeated_missing_before + 1,
    "original Tick chained for repeated missing sample"
  );
  unsafe { condition_client_probe(condition_probe.as_mut_ptr()) };
  assert_eq!(condition_probe[0], 2, "repeated missing samples remain callback-quiet");
  let (repeated_missing_snapshot, repeated_missing_flags) = condition_snapshot();
  assert_eq!(
    repeated_missing_snapshot[..4],
    [u64::from(SNAPSHOT_PRODUCER_READY), 2, 1, 0]
  );
  assert!(repeated_missing_flags.iter().all(|value| *value == 0));
  let mut repeated_missing_pass = condition.begin_pass().unwrap();
  assert!(repeated_missing_pass.step().unwrap().is_none());
  drop(repeated_missing_pass);

  let replacement_tick_before = unsafe { counter(0) };
  unsafe {
    flags(-1, 1);
    export::<unsafe extern "system" fn(u32)>(metadata.handle, b"producer_condition_singleton\0")(1);
    tick();
  }
  assert_eq!(
    unsafe { counter(0) },
    replacement_tick_before + 1,
    "original Tick chained for replacement sample"
  );
  unsafe { condition_client_probe(condition_probe.as_mut_ptr()) };
  assert_eq!(
    condition_probe[0], 2,
    "replacement does not callback in the native detour"
  );
  let (replacement_snapshot, replacement_flags) = condition_snapshot();
  assert_eq!(
    replacement_snapshot[..4],
    [u64::from(SNAPSHOT_PRODUCER_READY | SNAPSHOT_STATE_KNOWN), 3, 1, 0]
  );
  assert!(replacement_flags.iter().all(|value| *value == 0));
  let mut replacement_pass = condition.begin_pass().unwrap();
  assert!(replacement_pass.step().unwrap().is_some());
  assert!(replacement_pass.step().unwrap().is_none());
  drop(replacement_pass);
  unsafe { condition_client_probe(condition_probe.as_mut_ptr()) };
  assert_eq!(condition_probe[0], 3);
  let (replacement_packet, replacement_packet_flags) = condition_packet(2);
  assert_eq!(
    replacement_packet[0..8],
    [
      3,
      1,
      0,
      0,
      u64::from(KIND_RESYNC),
      u64::from(EVENT_PRODUCER_READY | EVENT_STATE_KNOWN | EVENT_RESYNC_REPLACEMENT),
      u64::from(RESYNC_REASON_MISSING_SAMPLE),
      0
    ]
  );
  assert_eq!(replacement_packet[8], 0);
  assert_eq!(replacement_packet[9], u64::from(replacement_tick_before + 1));
  assert!(replacement_packet_flags.iter().all(|value| *value == 0));

  let stable_tick_before = unsafe { counter(0) };
  unsafe { tick() };
  assert_eq!(
    unsafe { counter(0) },
    stable_tick_before + 1,
    "original Tick chained for stable sample"
  );
  unsafe { condition_client_probe(condition_probe.as_mut_ptr()) };
  assert_eq!(condition_probe[0], 3);
  let (stable_snapshot, stable_flags) = condition_snapshot();
  assert_eq!(
    stable_snapshot[..4],
    [u64::from(SNAPSHOT_PRODUCER_READY | SNAPSHOT_STATE_KNOWN), 3, 1, 0]
  );
  assert!(stable_flags.iter().all(|value| *value == 0));
  let mut stable_pass = condition.begin_pass().unwrap();
  assert!(stable_pass.step().unwrap().is_none());
  drop(stable_pass);

  let flip_tick_before = unsafe { counter(0) };
  unsafe {
    flags(111, 1);
    tick();
  }
  assert_eq!(
    unsafe { counter(0) },
    flip_tick_before + 1,
    "original Tick chained for resumed change"
  );
  unsafe { condition_client_probe(condition_probe.as_mut_ptr()) };
  assert_eq!(condition_probe[0], 3);
  let (flip_snapshot, flip_flags) = condition_snapshot();
  assert_eq!(
    flip_snapshot[..4],
    [u64::from(SNAPSHOT_PRODUCER_READY | SNAPSHOT_STATE_KNOWN), 4, 1, 0]
  );
  assert_eq!(flip_flags[111], 1);
  let mut flip_pass = condition.begin_pass().unwrap();
  assert!(flip_pass.step().unwrap().is_some());
  assert!(flip_pass.step().unwrap().is_none());
  drop(flip_pass);
  unsafe { condition_client_probe(condition_probe.as_mut_ptr()) };
  assert_eq!(condition_probe[0], 4);
  assert_eq!(condition_probe[1], 0);
  let (flip_packet, flip_packet_flags) = condition_packet(3);
  assert_eq!(
    flip_packet[0..8],
    [
      4,
      1,
      0,
      0,
      u64::from(KIND_CHANGED),
      u64::from(EVENT_PRODUCER_READY | EVENT_STATE_KNOWN),
      u64::from(RESYNC_REASON_NONE),
      111
    ]
  );
  assert_eq!(flip_packet[8], 1);
  assert_eq!(flip_packet[9], u64::from(flip_tick_before + 1));
  assert_eq!(flip_packet_flags[111], 1);
  assert_eq!(
    unsafe { counter(1) },
    logout_count_before_condition,
    "condition gap does not synthesize Logout"
  );
  assert_eq!(unsafe { condition_client_end() }, AN_OK);
  println!(
    "CONDITION_MISSING_SINGLETON_NATIVE_BODY_DONE source=installed_framework_tick singleton_reread=verified snapshot_unknown=verified resync_missing=verified replacement=verified resumed_changed=verified logout_quiet=verified"
  );
  unsafe {
    flags(111, 1);
    tick();
    switch_ui();
  }
  let mut stopped_condition_pass = condition.begin_pass().unwrap();
  assert!(stopped_condition_pass.step().unwrap().is_none());
  drop(stopped_condition_pass);
  let mut stopped_condition_probe = [0; 9];
  unsafe { condition_client_probe(stopped_condition_probe.as_mut_ptr()) };
  assert_eq!(
    stopped_condition_probe, condition_probe,
    "stopped condition consumer receives no fresh callbacks"
  );
  println!(
    "CONDITION_NATIVE_C_BODY_DONE source=installed_framework_tick c_consumer=verified changed=callback selected_owner=verified native_detour=quiet teardown=quiet missing_singleton=verified"
  );
  assert_eq!(
    producer.stream.snapshot().sequence,
    2,
    "condition-none alone never rearms"
  );
  lifecycle.verify_current_ui_and_fault_cleanup();
  // Already installed Logout target needs no stale cached UI/agent receiver.
  for flag in 0..112 {
    unsafe {
      logout(2, flag);
      flags(flag, 1);
      tick();
    }
  }
  assert_eq!(
    producer.stream.snapshot().sequence,
    226,
    "every one of the112 condition flags participates"
  );
  for code in 0..300 {
    unsafe { logout(3, code) };
  }
  assert!(matches!(
    producer.stream.pending(1),
    stream::Pending::Resync { lost: 526, .. }
  ));
  if let Some(example) = &example {
    assert_eq!(example.drain(), 2);
    assert_eq!(example.counts()[..3], [1, 1, 1]);
    example.stop();
    let stopped = example.counts();
    let stopped_updates = example.framework_counts();
    let healthy = example.healthy();
    unsafe {
      logout(4, 10000);
    }
    assert_eq!(example.drain(), 1);
    assert_eq!(
      example.counts(),
      stopped,
      "fresh publication after completed stop cannot invoke stopped example"
    );
    assert_eq!(example.healthy(), healthy + 1);
    assert_eq!(unsafe { tick() }, 1);
    assert_eq!(
      example.framework_counts(),
      stopped_updates,
      "fresh native ticks cannot reach stopped example"
    );
    println!("FFXIV_DELIVERY_EXAMPLE_BODY_DONE real_c_plugin=verified stop_then_publish=verified healthy=progressed");
  }
  if let Ok(path) = std::env::var("ANDROMEDA_FFXIV_EVENTS_PLUGIN") {
    let register = |context| {
      let mut contexts = framework_access.0.lock().unwrap();
      contexts.push(context);
      contexts.len() as u64
    };
    let pending = super::example_fixture::Example::new(&producer, &path, &framework, register);
    pending.verify_pending_stop(tick);
    drop(pending);
    super::example_fixture::Example::failed_start(&producer, &path, &framework, register);
  }
  assert_eq!(
    unsafe { counter(4) },
    0,
    "native callees saw only original receiver addresses"
  );
  framework.close_session(1);
  assert!(framework.session_quiescent(1));
  assert_eq!(unsafe { client_end() }, AN_OK);
  let stopped_framework = framework_probe();
  assert_eq!(stopped_framework[2], 0);
  assert_eq!(unsafe { tick() }, 1);
  assert_eq!(
    framework_probe(),
    stopped_framework,
    "completed framework cleanup prevents fresh native delivery"
  );
  println!(
    "FRAMEWORK_NATIVE_BODY_DONE consumer=C affinity=native_tick original=after_callbacks next_tick=verified stopped=quiet"
  );
  let sequence = producer.stream.snapshot().sequence;
  let originals = unsafe { counter(0) };
  runtime.provider().admission().close();
  assert!(
    runtime.is_active(),
    "provider revocation control must exercise admission independently of runtime activity"
  );
  interception.verify_revoked_provider();
  lifecycle.verify_revoked(false);
  agents.revoked(false);
  addons.revoked(false);
  first_setup.revoked(false);
  runtime.deactivate();
  interception.verify_revoked_runtime_and_cleanup();
  lifecycle.verify_revoked(true);
  agents.revoked(true);
  addons.revoked(true);
  first_setup.revoked(true);
  assert_eq!(unsafe { tick() }, 1);
  unsafe { logout(2, 10000) };
  assert_eq!(unsafe { counter(0) }, originals + 1);
  assert_eq!(producer.stream.snapshot().sequence, sequence);
  assert!(!producer.stream.snapshot().ready);
  producer.deactivate();
  println!(
    "EVENT_PRODUCER_NATIVE_BODY_DONE producer_hooks=2 presentation_hooks=1 addon_operations=16 agent_operations=8 originals=chained receivers=original flags=112 fifo=resync late_login=none"
  );
}
