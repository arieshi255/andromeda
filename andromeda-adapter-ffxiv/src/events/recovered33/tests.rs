//! Actual recovered ingress from independently compiled Windows C code.
use super::*;
use crate::events::integration_tests::export;
use crate::{native_runtime::FfxivNativeRuntime, profiles};
use andromeda_abi::{AN_OK, AN_STATUS_NOT_READY, AnStatus};
use andromeda_common::{
  adapters::{AdapterEventDrain, InterfaceProvider, SessionAccess},
  services::CommonServices
};
use andromeda_ffxiv_api::{native::recovered33::binding_metadata::*, presence_state::*};
use andromeda_native::support::{
  BindingEntry, BindingRoute, RelativeFollow, Signature, StaticIndirection, StaticRoute
};
use std::ffi::c_void;
use windows::{Win32::System::LibraryLoader::LoadLibraryW, core::PCWSTR};

struct Sessions;
impl SessionAccess for Sessions {
  fn validate(&self, _: *mut c_void) -> Result<u64, AnStatus> {
    Ok(1)
  }
}
static CANCEL: OnceLock<HookGroup> = OnceLock::new();
unsafe extern "C" fn cancel_in_original() {
  CANCEL.get().unwrap().cancel();
}

fn route(mut entry: BindingEntry, marker: &'static [u8; 12]) -> BindingEntry {
  let BindingRoute::Static(original) = entry.route else {
    panic!("static")
  };
  entry.route = BindingRoute::Static(StaticRoute {
    signature: Signature::new(marker, &[255, 255, 255, 255, 255, 255, 255, 255, 0, 0, 0, 0])
      .with_follow(RelativeFollow::Explicit { offsets: &[8] }),
    ..original
  });
  entry
}

#[test]
#[ignore = "requires independently compiled recovered adapter fixture; fresh process"]
fn installed_recovered_tick_preserves_byte_result_and_presence_epochs() {
  let path = std::env::var("ANDROMEDA_FFXIV_CHAT_PRODUCER_DLL").expect("fixture DLL path");
  let wide = path.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
  unsafe { LoadLibraryW(PCWSTR(wide.as_ptr())) }.unwrap();
  let services = CommonServices::new();
  let (metadata, module) = services.open_module_retained(0x33, "chat-producer.dll").unwrap();
  let reset = unsafe { export::<unsafe extern "C" fn() -> i32>(metadata.handle, b"recovered_reset\0") };
  assert_eq!(unsafe { reset() }, 1);
  let vtable = unsafe { export::<unsafe extern "C" fn() -> u64>(metadata.handle, b"recovered_lobby_vtable\0") };
  let rva = u32::try_from(unsafe { vtable() } - metadata.base).unwrap();
  let entries = Box::leak(Box::new([
    route(
      ENTRY_e1ee960843c3,
      &[0x33, 0xf1, 0xa9, 0x71, 0xb4, 0x15, 0x28, 0x91, 0, 0, 0, 0]
    ),
    route(
      ENTRY_3cab855d1479,
      &[0x33, 0xf2, 0xa9, 0x71, 0xb4, 0x15, 0x28, 0x92, 0, 0, 0, 0]
    ),
    route(
      ENTRY_bcbe98c13595,
      &[0x33, 0xf3, 0xa9, 0x71, 0xb4, 0x15, 0x28, 0x93, 0, 0, 0, 0]
    ),
    ENTRY_d3e5ecf18e2f
  ]));
  assert!(matches!(
    entries[2].route,
    BindingRoute::Static(StaticRoute {
      indirection: StaticIndirection::Address,
      ..
    })
  ));
  let bindings = Box::leak(Box::new(BindingProfile::new(0x33, entries)));
  let fingerprint = profiles::ffxiv_identity(metadata.sha256);
  let catalog = Box::leak(Box::new([crate::recovered33::fixture::profile(
    fingerprint.clone(),
    bindings,
    rva
  )]));
  let authorization = FfxivNativeRuntime::select_test_catalog(catalog, &fingerprint).unwrap();
  let runtime = Arc::new(FfxivNativeRuntime::new(services, 0x33, module, &fingerprint, authorization).unwrap());
  assert!(
    crate::c_api::new_endpoint(runtime.clone()).is_none(),
    "no modern C schema for recovered runtime"
  );
  assert!(
    runtime
      .context()
      .unwrap()
      .prepare_data::<FrameworkInstanceBinding>()
      .is_err()
  );
  let producer = Producer::new(runtime).unwrap();
  let presence = crate::presence_state::Service::new(Arc::new(Sessions)).unwrap();
  let context = 0x3333usize as *mut c_void;
  presence.bind_session(1, context as usize).unwrap();
  assert_eq!(presence.activate_session(1), AN_OK);
  producer.attach_presence_state(presence.clone()).unwrap();
  let table = presence.resolve(context).unwrap();
  let table = unsafe { &*(table.as_ptr() as *const AnFfxivPresenceStateV1Table) };
  let snapshot = || {
    let mut value = AnFfxivPresenceStateV1::default();
    let status = unsafe { (table.snapshot.unwrap())(context, &mut value, std::mem::size_of_val(&value) as u32) };
    (status, value)
  };
  let _ = min_hook_rs::initialize();
  producer.warm_recovered33().unwrap();
  assert!(producer.install_recovered33_tick().unwrap());
  let tick = unsafe { export::<unsafe extern "C" fn() -> u8>(metadata.handle, b"recovered_run_tick\0") };
  let state = unsafe { export::<unsafe extern "C" fn(u8, u8, u8, u8)>(metadata.handle, b"recovered_state\0") };
  let probe = unsafe { export::<unsafe extern "C" fn(*mut u64)>(metadata.handle, b"recovered_probe\0") };
  let on_original =
    unsafe { export::<unsafe extern "C" fn(unsafe extern "C" fn())>(metadata.handle, b"recovered_on_original\0") };

  assert_eq!(unsafe { tick() }, 0xa5);
  let (status, ready) = snapshot();
  assert_eq!(status, AN_OK);
  assert_eq!(&ready.character_name[..14], b"Fixture Player");
  assert_eq!((ready.territory_id, ready.job_id, ready.level), (132, 21, 60));
  assert_eq!(
    ready.known & (KNOWN_CONDITIONS | KNOWN_CONTENT_ID | KNOWN_HOME_WORLD),
    0
  );
  assert_ne!(ready.known & KNOWN_FREE_COMPANY_TAG, 0);
  assert_eq!(producer.stream.snapshot().sequence, 0, "late baseline is not login");
  unsafe { state(1, 0, 0, 0x7f) };
  assert_eq!(unsafe { tick() }, 0x7f);
  let (status, absent) = snapshot();
  assert_eq!(status, AN_STATUS_NOT_READY);
  assert_eq!(absent.observation_kind, OBSERVATION_KIND_LOCAL_CHARACTER_ABSENT);
  assert_eq!(absent.continuity_epoch, ready.continuity_epoch);
  unsafe { state(0, 1, 0, 0xff) };
  assert_eq!(unsafe { tick() }, 0xff);
  let (status, logout) = snapshot();
  assert_eq!(status, AN_STATUS_NOT_READY);
  assert_eq!(logout.observation_kind, OBSERVATION_KIND_LOGGED_OUT);
  assert_eq!(producer.stream.epoch(), Some(1));
  assert!(logout.continuity_epoch > ready.continuity_epoch);
  assert!(
    !presence.local_character_missing(0),
    "previous epoch cannot resurrect character"
  );
  unsafe { state(1, 1, 1, 0x81) };
  assert_eq!(unsafe { tick() }, 0x81);
  let (status, returned) = snapshot();
  assert_eq!(status, AN_OK);
  assert_eq!(
    returned.sample_sequence,
    absent.sample_sequence + 1,
    "nested original does not sample twice"
  );
  assert_eq!(producer.stream.snapshot().sequence, 2);
  let mut observed = [0; 3];
  unsafe { probe(observed.as_mut_ptr()) };
  assert_eq!(observed, [5, 0, 0x81]);
  assert!(CANCEL.set(producer.tick_group.clone()).is_ok());
  unsafe {
    on_original(cancel_in_original);
    state(0, 0, 0, 0x42)
  };
  assert_eq!(unsafe { tick() }, 0x42);
  assert_eq!(
    snapshot().1.sample_sequence,
    returned.sample_sequence,
    "policy reread after original cancellation"
  );
  producer.deactivate();
  assert_eq!(unsafe { tick() }, 0x42, "retained late hook chains original");
  unsafe { probe(observed.as_mut_ptr()) };
  assert_eq!(observed[0], 7);
  println!(
    "RECOVERED_33_TICK_BODY_DONE installed=actual_minhook originals=7 nested=1 epochs=2 cancellation=original_only"
  );
}
