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

unsafe fn export<F: Copy>(module: u64, name: &'static [u8]) -> F {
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

#[test]
#[ignore = "requires independently compiled event_producer.c DLL; run the producer fixture driver"]
fn real_hooks_acquire_receivers_on_tick_and_queue_copied_events() {
  let path = std::env::var("ANDROMEDA_EVENT_PRODUCER_DLL").expect("fixture DLL path");
  let wide = path.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
  let module = unsafe { LoadLibraryW(PCWSTR(wide.as_ptr())) }.expect("load fixture");
  let services = CommonServices::new();
  let (metadata, retained) = services.open_module_retained(0xe731, "event-producer.dll").unwrap();
  assert_eq!(metadata.handle, module.0 as u64);
  let reset = unsafe { export::<unsafe extern "system" fn() -> i32>(metadata.handle, b"producer_reset\0") };
  assert_eq!(unsafe { reset() }, 1);
  let mut entries = EVENT_ENTRIES.to_vec();
  entries[0] =
    static_entry::<FrameworkInstanceBinding>(&[0xd1, 0x71, 0xa9, 0x31, 0x22, 0xe7, 0x14, 0x91, 0, 0, 0, 0], 13784);
  entries.push(entries_000::ENTRY_aaf5ef350894);
  entries.push(entries_020::ENTRY_84451f1ff796);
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
  let producer = Producer::new(Arc::clone(&runtime)).unwrap();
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
  assert!(
    producer.logout_hook.get().is_some(),
    "Logout hook installed from the actual framework callback"
  );
  assert!(producer.stream.snapshot().ready);
  assert_eq!(producer.stream.snapshot().state, stream::ClientState::LoggedIn);
  assert_eq!(producer.stream.snapshot().sequence, 0, "late baseline is not Login");
  assert_eq!(unsafe { counter(2) }, 1, "UI getter runs only from the native tick");
  assert_eq!(unsafe { counter(3) }, 1, "agent getter runs only from the native tick");
  println!(
    "EVENT_STARTUP_WARM_BODY_DONE cold_scan=blocked first_tick=ready bootstrap_ms={:.3} first_tick_ms={:.3}",
    bootstrap_elapsed.as_secs_f64() * 1000.0,
    first_tick_elapsed.as_secs_f64() * 1000.0
  );
  drop(restore);
  let example = std::env::var("ANDROMEDA_FFXIV_EVENTS_PLUGIN")
    .ok()
    .map(|path| super::example_fixture::Example::new(&producer, &path));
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
  assert_eq!(unsafe { tick() }, 1);
  assert_eq!(producer.stream.snapshot().sequence, 2);
  if let Some(example) = &example {
    assert_eq!(example.drain(), 2);
    assert_eq!(example.counts()[..3], [1, 1, 0]);
  }
  unsafe {
    flags(-1, 0);
    tick();
    flags(111, 1);
    tick();
    switch_ui();
  }
  assert_eq!(
    producer.stream.snapshot().sequence,
    2,
    "condition-none alone never rearms"
  );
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
    println!("FFXIV_DELIVERY_EXAMPLE_BODY_DONE real_c_plugin=verified stop_then_publish=verified healthy=progressed");
  }
  assert_eq!(
    unsafe { counter(4) },
    0,
    "native callees saw only original receiver addresses"
  );
  let sequence = producer.stream.snapshot().sequence;
  let originals = unsafe { counter(0) };
  runtime.deactivate();
  assert_eq!(unsafe { tick() }, 1);
  unsafe { logout(2, 10000) };
  assert_eq!(unsafe { counter(0) }, originals + 1);
  assert_eq!(producer.stream.snapshot().sequence, sequence);
  assert!(!producer.stream.snapshot().ready);
  producer.deactivate();
  println!(
    "EVENT_PRODUCER_NATIVE_BODY_DONE hooks=2 originals=chained receivers=original flags=112 fifo=resync late_login=none"
  );
}
