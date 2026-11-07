//! Actual candidate PrintMessage detour execution with the test-owned C callee.
#![allow(dead_code)]

use crate::{
  FFXIV_SOURCE_PROFILE,
  game_api::{GAME_API_SESSION_ID, factory_with_test_catalog},
  incoming_chat,
  native_runtime::FfxivNativeRuntime,
  profiles,
  registry::GameRegistry
};
use andromeda_abi::{
  AN_OK, AnStatus,
  chat::{AnEnrichedChatEventV1, AnEnrichedChatV1},
  notifications::{AnNotificationV1, AnNotificationsV1, NOTIFICATIONS_NAMESPACE}
};
use andromeda_common::{
  adapters::{
    ActiveAdapter, AdapterFactory, AdapterServices, InterfaceProvider, ProbeResult, ProcessObservation, SessionAccess
  },
  chat::EnrichedChatService,
  services::{CommonServices, HookGroup}
};
use andromeda_ffxiv_api::native::{
  binding_metadata::entries_011::ENTRY_f619f72999f5,
  bindings::{PINNED_PROFILE_ID, SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_ENTRY},
  chat_candidate::{self, Binding_bbac454dc957Fn},
  hook_bindings::Binding_f619f72999f5Fn
};
use andromeda_native::{GenericBuildProfile, support::BindingProfile};
use std::{
  collections::HashMap,
  ffi::c_void,
  sync::{
    Arc,
    atomic::{AtomicUsize, Ordering}
  },
  thread::ThreadId
};
use windows::{
  Win32::{
    Foundation::HMODULE,
    System::{
      Diagnostics::Debug::ReadProcessMemory,
      LibraryLoader::{GetProcAddress, LoadLibraryW},
      Threading::GetCurrentProcess
    }
  },
  core::{PCSTR, PCWSTR}
};

unsafe fn export<F: Copy>(module: u64, name: &'static [u8]) -> F {
  let address = unsafe { GetProcAddress(HMODULE(module as *mut _), PCSTR(name.as_ptr())) }.expect("fixture export");
  unsafe { std::mem::transmute_copy(&address) }
}

struct FixtureSessions;
impl SessionAccess for FixtureSessions {
  fn validate(&self, context: *mut c_void) -> Result<u64, AnStatus> {
    (!context.is_null())
      .then_some(1)
      .ok_or(andromeda_abi::AN_STATUS_REVOKED)
  }
}

struct FixtureUi;
impl andromeda_common::adapters::UiRequestSink for FixtureUi {
  fn request(&self, _: andromeda_common::adapters::UiRequest) {}
}

struct RecordingSessions {
  validations: AtomicUsize,
  last_thread: std::sync::Mutex<Option<ThreadId>>,
  contexts: std::sync::Mutex<HashMap<usize, u64>>
}
impl RecordingSessions {
  fn new() -> Self {
    Self {
      validations: AtomicUsize::new(0),
      last_thread: std::sync::Mutex::new(None),
      contexts: std::sync::Mutex::new(HashMap::new())
    }
  }

  fn register_context(&self, context: usize, session: u64) {
    self.contexts.lock().unwrap().insert(context, session);
  }
}
impl SessionAccess for RecordingSessions {
  fn validate(&self, context: *mut c_void) -> Result<u64, AnStatus> {
    if context.is_null() {
      return Err(andromeda_abi::AN_STATUS_REVOKED);
    }
    self.validations.fetch_add(1, Ordering::AcqRel);
    *self.last_thread.lock().unwrap() = Some(std::thread::current().id());
    Ok(
      self
        .contexts
        .lock()
        .unwrap()
        .get(&(context as usize))
        .copied()
        .unwrap_or(1)
    )
  }
}

fn fixture(
  include_candidate: bool
) -> (
  CommonServices,
  andromeda_abi::AnModuleV1,
  Arc<FfxivNativeRuntime<'static>>,
  GameRegistry
) {
  let path = std::env::var("ANDROMEDA_FFXIV_CHAT_PRODUCER_DLL").expect("fixture DLL path");
  let wide = path.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
  let _module = unsafe { LoadLibraryW(PCWSTR(wide.as_ptr())) }.expect("load fixture");
  let services = CommonServices::new();
  let (metadata, retained) = services.open_module_retained(0xe733, "chat-producer.dll").unwrap();
  let reset = unsafe { export::<unsafe extern "system" fn() -> i32>(metadata.handle, b"fixture_chat_reset\0") };
  unsafe { reset() };
  let entries: &'static [andromeda_native::support::BindingEntry] = if include_candidate {
    Box::leak(Box::new([
      *SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_ENTRY,
      chat_candidate::ENTRY_bbac454dc957
    ]))
  } else {
    Box::leak(Box::new([*SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_ENTRY]))
  };
  let bindings = Box::leak(Box::new(BindingProfile::new(PINNED_PROFILE_ID, entries)));
  let fingerprint = profiles::ffxiv_identity(metadata.sha256);
  let generic = Box::leak(Box::new(GenericBuildProfile {
    fingerprint: fingerprint.clone(),
    opaque_version: None,
    bindings
  }));
  let mut profile = profiles::PINNED_METADATA_PROFILE.clone();
  profile.generic = Some(generic);
  profile.fingerprint = fingerprint.clone();
  profile.chat = Some(profiles::canonical_chat_projection());
  profile.test_only = true;
  profile.selectable = true;
  let catalog = Box::leak(Box::new([profile]));
  let authorization = FfxivNativeRuntime::select_test_catalog(catalog, &fingerprint).unwrap();
  let runtime =
    Arc::new(FfxivNativeRuntime::new(services.clone(), 0xe733, retained.clone(), &fingerprint, authorization).unwrap());
  let locator = move |_: &CommonServices, _: u64| Ok((metadata, retained.clone()));
  let registry = GameRegistry::from_services_with_locator(
    services.clone(),
    0xe733,
    FFXIV_SOURCE_PROFILE.version,
    catalog,
    Some(&locator)
  )
  .unwrap();
  (services, metadata, runtime, registry)
}

fn composed_fixture(include_candidate: bool) -> (Arc<dyn ActiveAdapter>, Arc<RecordingSessions>, usize, u64) {
  composed_fixture_routes(include_candidate, false)
}

fn composed_fixture_routes(
  include_candidate: bool,
  include_duty: bool
) -> (Arc<dyn ActiveAdapter>, Arc<RecordingSessions>, usize, u64) {
  let path = std::env::var("ANDROMEDA_FFXIV_CHAT_PRODUCER_DLL").expect("fixture DLL path");
  let wide = path.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
  let _module = unsafe { LoadLibraryW(PCWSTR(wide.as_ptr())) }.expect("load combined fixture");
  let services = CommonServices::new();
  let (metadata, retained) = services
    .open_module_retained(GAME_API_SESSION_ID, "chat-producer.dll")
    .unwrap();
  let mut entry_values = vec![*SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_ENTRY];
  if include_candidate {
    entry_values.push(chat_candidate::ENTRY_bbac454dc957);
  }
  if include_duty {
    entry_values.push(ENTRY_f619f72999f5);
  }
  let entries: &'static [andromeda_native::support::BindingEntry] = Box::leak(entry_values.into_boxed_slice());
  let bindings = Box::leak(Box::new(BindingProfile::new(PINNED_PROFILE_ID, entries)));
  let fingerprint = profiles::ffxiv_identity(metadata.sha256);
  let generic = Box::leak(Box::new(GenericBuildProfile {
    fingerprint: fingerprint.clone(),
    opaque_version: None,
    bindings
  }));
  let mut profile = profiles::PINNED_METADATA_PROFILE.clone();
  profile.generic = Some(generic);
  profile.fingerprint = fingerprint;
  profile.chat = Some(profiles::canonical_chat_projection());
  profile.test_only = true;
  profile.selectable = true;
  let catalog = Box::leak(Box::new([profile]));
  let locator = Arc::new(move |_: &CommonServices, _: u64| Ok((metadata, retained.clone())));
  let factory = factory_with_test_catalog(catalog, Some(locator));
  let sessions = Arc::new(RecordingSessions::new());
  let adapter_services = AdapterServices::new(services, sessions.clone(), Arc::new(FixtureUi));
  let observation = ProcessObservation {
    executable_name: String::from("ffxiv_dx11.exe"),
    architecture: String::from("amd64"),
    fingerprint: None,
    version_hint: None
  };
  let result = factory.prepare_with_version_reader(&observation, &adapter_services, || {
    Some(FFXIV_SOURCE_PROFILE.version.to_owned())
  });
  let ProbeResult::Verified(adapter) = result else {
    panic!("real FFXIV factory must verify the accepted fixture catalog")
  };
  let context = Box::into_raw(Box::new(1u8)) as usize;
  (adapter, sessions, context, metadata.handle)
}

fn native_string(bytes: &[u8]) -> (*mut andromeda_ffxiv_api::native::chat_candidate::Utf8String, Box<[u8]>) {
  let mut storage = bytes.to_vec();
  storage.push(0);
  let storage = storage.into_boxed_slice();
  let string = Box::new(andromeda_ffxiv_api::native::chat_candidate::Utf8String {
    string_ptr: storage.as_ptr().cast(),
    buf_size: storage.len() as i64,
    buf_used: storage.len() as i64,
    string_length: bytes.len() as i64,
    is_empty: u8::from(storage.is_empty()),
    is_using_inline_buffer: 0,
    _inline_buffer: [0; 64],
    __tail: [0; 6]
  });
  (Box::into_raw(string), storage)
}

#[test]
#[ignore = "requires one independently compiled chat-producer.dll containing both fixture lanes"]
fn real_composed_notifications_use_render_pass_and_independent_duty_hook() {
  let (adapter, _sessions, context, module) = composed_fixture_routes(true, true);
  let context = context as *mut c_void;
  let publications = adapter.interfaces();
  let enriched = publications
    .iter()
    .find(|publication| publication.namespace == andromeda_abi::chat::ENRICHED_CHAT_NAMESPACE)
    .expect("enriched publication")
    .provider
    .clone();
  let notifications = publications
    .iter()
    .find(|publication| publication.namespace == NOTIFICATIONS_NAMESPACE)
    .expect("notification publication")
    .provider
    .clone();
  let drain = adapter.event_drain().expect("composed event drain");
  drain.bind_session(1, context as usize).unwrap();
  assert_eq!(drain.activate_session(1), AN_OK);
  let _ = min_hook_rs::initialize();
  let runtime = crate::game_api::test_runtime().expect("factory-owned runtime witness");
  let native_context = runtime.context().unwrap();
  // Resolve targets before MinHook replaces their leading bytes.  The
  // retained addresses are then invoked through the installed detours.
  let print_target = native_context
    .prepare_hook::<chat_candidate::Binding_bbac454dc957>(None)
    .unwrap()
    .revalidate(&native_context)
    .unwrap();
  let duty_target = native_context
    .prepare_hook::<andromeda_ffxiv_api::native::binding_metadata::Binding_f619f72999f5>(None)
    .unwrap()
    .revalidate(&native_context)
    .unwrap();
  let duty_signature_fn =
    unsafe { export::<unsafe extern "system" fn() -> usize>(module, b"fixture_duty_signature_address\0") };
  let duty_signature = unsafe { duty_signature_fn() };
  let mut duty_bytes = [0u8; 13];
  let mut duty_read = 0usize;
  let duty_readable = unsafe {
    ReadProcessMemory(
      GetCurrentProcess(),
      duty_signature as *const c_void,
      duty_bytes.as_mut_ptr().cast(),
      duty_bytes.len(),
      Some(&mut duty_read)
    )
    .is_ok()
  };
  assert!(duty_readable && duty_read == duty_bytes.len());
  assert_eq!(
    &duty_bytes[..],
    &[
      0x40, 0x53, 0x57, 0x48, 0x83, 0xec, 0x78, 0x48, 0x8b, 0xd9, 0x48, 0x8d, 0x0d
    ]
  );
  adapter.install_hooks().expect("both independent hooks install");
  let print_message: Binding_bbac454dc957Fn = unsafe { std::mem::transmute(print_target as usize) };
  const SALE: &[u8] = &[0x02, 0x27, 0x07, 0x03, 0xf2, 0x30, 0xf9, 0x02, 0x01, 0x03];
  let worker_result = std::thread::spawn(move || {
    let receiver = Box::into_raw(Box::new([0u8; 8])).cast();
    let (sender, sender_storage) = native_string(b"seller");
    let (message, message_storage) = native_string(SALE);
    let result = unsafe { print_message(receiver, 71, sender.cast(), message.cast(), 11, 0) };
    drop(sender_storage);
    drop(message_storage);
    unsafe {
      drop(Box::from_raw(receiver.cast::<[u8; 8]>()));
    }
    result
  })
  .join()
  .expect("worker PrintMessage call");
  assert_eq!(worker_result, 0xc0de_1234);

  let enriched_table = enriched.resolve(context).unwrap();
  let enriched_table = unsafe { &*(enriched_table.as_ptr() as *const AnEnrichedChatV1) };
  let mut chat_event = AnEnrichedChatEventV1::default();
  let mut bytes = [0u8; 128];
  assert_eq!(
    unsafe {
      enriched_table.pull.unwrap()(
        context,
        &mut chat_event,
        std::mem::size_of::<AnEnrichedChatEventV1>() as u32,
        bytes.as_mut_ptr(),
        bytes.len() as u32
      )
    },
    AN_OK
  );
  let notification_table = notifications.resolve(context).unwrap();
  let notification_table = unsafe { &*(notification_table.as_ptr() as *const AnNotificationsV1) };
  let mut notification = AnNotificationV1::default();
  assert_eq!(
    unsafe {
      notification_table.pull.unwrap()(
        context,
        &mut notification,
        std::mem::size_of::<AnNotificationV1>() as u32
      )
    },
    andromeda_abi::AN_STATUS_NOT_FOUND
  );

  let mut pass = drain.begin_pass().unwrap();
  while pass.step().unwrap().is_some() {}
  assert_eq!(
    unsafe {
      notification_table.pull.unwrap()(
        context,
        &mut notification,
        std::mem::size_of::<AnNotificationV1>() as u32
      )
    },
    AN_OK
  );
  assert_eq!(notification.subject_id, 12_537);
  assert_eq!(notification.source_chat_generation, chat_event.service_generation);
  assert_eq!(notification.source_chat_sequence, chat_event.sequence);

  let reset = unsafe { export::<unsafe extern "system" fn() -> i32>(module, b"fixture_duty_reset\0") };
  unsafe { reset() };
  let packet = Box::into_raw(Box::new([0u8; 0x28]));
  unsafe {
    (*packet)[0] = 3;
    (&mut *packet)[0x1c..0x1e].copy_from_slice(&0x1234u16.to_le_bytes());
  }
  let duty: Binding_f619f72999f5Fn = unsafe { std::mem::transmute(duty_target as usize) };
  unsafe { duty(packet.cast()) };
  let probe = unsafe { export::<unsafe extern "system" fn(*mut u64)>(module, b"fixture_duty_probe\0") };
  let mut observed = [0u64; 4];
  unsafe { probe(observed.as_mut_ptr()) };
  assert_eq!(observed, [1, packet as usize as u64, 0x1234, 0xbeef]);
  assert_eq!(
    unsafe { u16::from_le_bytes([(&*packet)[0x1c], (&*packet)[0x1d]]) },
    0xbeef
  );
  assert_eq!(
    unsafe {
      notification_table.pull.unwrap()(
        context,
        &mut notification,
        std::mem::size_of::<AnNotificationV1>() as u32
      )
    },
    AN_OK
  );
  assert_eq!(notification.kind.value, 2);
  assert_eq!(notification.subject_id, 0x1234);

  // The original still runs for filtered packets, but no notification is
  // published for non-ready, zero-id, or null inputs.
  let reset = unsafe { export::<unsafe extern "system" fn() -> i32>(module, b"fixture_duty_reset\0") };
  unsafe { reset() };
  unsafe {
    (&mut *packet)[0] = 2;
    duty(packet.cast());
    (&mut *packet)[0] = 3;
    (&mut *packet)[0x1c..0x1e].fill(0);
    duty(packet.cast());
    duty(std::ptr::null_mut());
  }
  let mut negative_probe = [0u64; 4];
  unsafe { probe(negative_probe.as_mut_ptr()) };
  assert_eq!(
    negative_probe[0], 3,
    "filtered and null packets still reach the original once each"
  );
  assert_eq!(
    unsafe {
      notification_table.pull.unwrap()(
        context,
        &mut notification,
        std::mem::size_of::<AnNotificationV1>() as u32
      )
    },
    andromeda_abi::AN_STATUS_NOT_FOUND
  );

  // Leave one valid C-produced notification cached, then prove deactivation
  // revokes the pull rather than exposing the cached record.
  unsafe {
    (&mut *packet)[0] = 3;
    (&mut *packet)[0x1c..0x1e].copy_from_slice(&0x4321u16.to_le_bytes());
    duty(packet.cast());
  }
  adapter.deactivate();
  assert_eq!(
    unsafe {
      notification_table.pull.unwrap()(
        context,
        &mut notification,
        std::mem::size_of::<AnNotificationV1>() as u32
      )
    },
    andromeda_abi::AN_STATUS_REVOKED
  );
  unsafe {
    drop(Box::from_raw(packet));
    drop(Box::from_raw(context.cast::<u8>()));
  }
  println!(
    "NOTIFICATIONS_COMPOSED_BODY_DONE sale_worker=true sale_render_pass=true duty_original_once=true negatives=true cached_pull_revoked=true source_pair_exact=true"
  );
}

#[test]
#[ignore = "requires one independently compiled chat-producer.dll containing both fixture lanes"]
fn real_composed_sale_remains_available_without_duty_route() {
  let (adapter, _sessions, context, _module) = composed_fixture_routes(true, false);
  let context = context as *mut c_void;
  let publications = adapter.interfaces();
  let enriched = publications
    .iter()
    .find(|publication| publication.namespace == andromeda_abi::chat::ENRICHED_CHAT_NAMESPACE)
    .expect("enriched publication")
    .provider
    .clone();
  let notifications = publications
    .iter()
    .find(|publication| publication.namespace == NOTIFICATIONS_NAMESPACE)
    .expect("notification publication")
    .provider
    .clone();
  let drain = adapter.event_drain().expect("composed event drain");
  drain.bind_session(1, context as usize).unwrap();
  assert_eq!(drain.activate_session(1), AN_OK);
  let _ = min_hook_rs::initialize();
  adapter.install_hooks().expect("candidate-only composition installs");
  let runtime = crate::game_api::test_runtime().expect("factory-owned runtime witness");
  let native_context = runtime.context().unwrap();
  assert!(
    native_context
      .prepare_hook::<andromeda_ffxiv_api::native::binding_metadata::Binding_f619f72999f5>(None)
      .is_err()
  );
  let print_target = native_context
    .prepare_hook::<chat_candidate::Binding_bbac454dc957>(None)
    .unwrap()
    .revalidate(&native_context)
    .unwrap();
  let print_message: Binding_bbac454dc957Fn = unsafe { std::mem::transmute(print_target as usize) };
  const SALE: &[u8] = &[0x02, 0x27, 0x07, 0x03, 0xf2, 0x30, 0xf9, 0x02, 0x01, 0x03];
  std::thread::spawn(move || {
    let receiver = Box::into_raw(Box::new([0u8; 8])).cast();
    let (sender, sender_storage) = native_string(b"seller");
    let (message, message_storage) = native_string(SALE);
    assert_eq!(
      unsafe { print_message(receiver, 71, sender.cast(), message.cast(), 11, 0) },
      0xc0de_1234
    );
    drop(sender_storage);
    drop(message_storage);
    unsafe {
      drop(Box::from_raw(receiver.cast::<[u8; 8]>()));
    }
  })
  .join()
  .expect("worker PrintMessage call");
  let notification_table = notifications.resolve(context).unwrap();
  let notification_table = unsafe { &*(notification_table.as_ptr() as *const AnNotificationsV1) };
  let mut notification = AnNotificationV1::default();
  assert_eq!(
    unsafe {
      notification_table.pull.unwrap()(
        context,
        &mut notification,
        std::mem::size_of::<AnNotificationV1>() as u32
      )
    },
    andromeda_abi::AN_STATUS_NOT_FOUND
  );
  let mut pass = drain.begin_pass().unwrap();
  while pass.step().unwrap().is_some() {}
  assert_eq!(
    unsafe {
      notification_table.pull.unwrap()(
        context,
        &mut notification,
        std::mem::size_of::<AnNotificationV1>() as u32
      )
    },
    AN_OK
  );
  assert_eq!(notification.kind.value, 1);
  assert_eq!(notification.subject_id, 12_537);
  assert!(enriched.resolve(context).is_ok());
  adapter.deactivate();
  unsafe {
    drop(Box::from_raw(context.cast::<u8>()));
  }
  println!("NOTIFICATIONS_SALE_ONLY_BODY_DONE worker=true sale=true duty=absent render_pass=true");
}

#[test]
#[ignore = "requires one independently compiled chat-producer.dll containing both fixture lanes"]
fn real_composed_retainer_reader_survives_other_session_close() {
  let (adapter, sessions, context, _module) = composed_fixture_routes(true, false);
  let context = context as *mut c_void;
  let context2 = Box::into_raw(Box::new(2u8)) as *mut c_void;
  sessions.register_context(context2 as usize, 2);
  let drain = adapter.event_drain().expect("composed event drain");
  drain.bind_session(1, context as usize).unwrap();
  drain.bind_session(2, context2 as usize).unwrap();
  assert_eq!(drain.activate_session(1), AN_OK);
  assert_eq!(drain.activate_session(2), AN_OK);
  let _ = min_hook_rs::initialize();
  let runtime = crate::game_api::test_runtime().expect("factory-owned runtime witness");
  let native_context = runtime.context().unwrap();
  let print_target = native_context
    .prepare_hook::<chat_candidate::Binding_bbac454dc957>(None)
    .unwrap()
    .revalidate(&native_context)
    .unwrap();
  adapter.install_hooks().expect("candidate route installs");
  let print_message: Binding_bbac454dc957Fn = unsafe { std::mem::transmute(print_target as usize) };
  const SALE: &[u8] = &[0x02, 0x27, 0x07, 0x03, 0xf2, 0x30, 0xf9, 0x02, 0x01, 0x03];
  std::thread::spawn(move || {
    let receiver = Box::into_raw(Box::new([0u8; 8])).cast();
    let (sender, sender_storage) = native_string(b"seller");
    let (message, message_storage) = native_string(SALE);
    assert_eq!(
      unsafe { print_message(receiver, 71, sender.cast(), message.cast(), 11, 0) },
      0xc0de_1234
    );
    drop(sender_storage);
    drop(message_storage);
    unsafe {
      drop(Box::from_raw(receiver.cast::<[u8; 8]>()));
    }
  })
  .join()
  .expect("worker PrintMessage call");

  // Closing one plugin session must not deactivate the adapter-owned reader
  // while session 2 remains active.
  drain.close_session(1);
  let notifications = adapter
    .interfaces()
    .into_iter()
    .find(|publication| publication.namespace == NOTIFICATIONS_NAMESPACE)
    .expect("notification publication")
    .provider;
  let table = notifications.resolve(context2).unwrap();
  let table = unsafe { &*(table.as_ptr() as *const AnNotificationsV1) };
  let mut notification = AnNotificationV1::default();
  assert_eq!(
    unsafe {
      table.pull.unwrap()(
        context2,
        &mut notification,
        std::mem::size_of::<AnNotificationV1>() as u32
      )
    },
    andromeda_abi::AN_STATUS_NOT_FOUND
  );
  let mut pass = drain.begin_pass().unwrap();
  while pass.step().unwrap().is_some() {}
  assert_eq!(
    unsafe {
      table.pull.unwrap()(
        context2,
        &mut notification,
        std::mem::size_of::<AnNotificationV1>() as u32
      )
    },
    AN_OK
  );
  assert_eq!(notification.kind.value, 1);
  assert_eq!(notification.subject_id, 12_537);
  adapter.deactivate();
  unsafe {
    drop(Box::from_raw(context.cast::<u8>()));
    drop(Box::from_raw(context2.cast::<u8>()));
  }
  println!("NOTIFICATIONS_MULTI_SESSION_BODY_DONE session1_closed=true session2_sale=true reader_retained=true");
}

#[test]
#[ignore = "requires one independently compiled chat-producer.dll containing both fixture lanes"]
fn real_composed_adapter_publishes_and_revokes_initial_enriched_interface() {
  let (adapter, sessions, context, module) = composed_fixture(true);
  let context = context as *mut c_void;
  let publications = adapter.interfaces();
  let enriched = publications
    .iter()
    .find(|publication| publication.namespace == andromeda_abi::chat::ENRICHED_CHAT_NAMESPACE)
    .expect("initial adapter snapshot must retain enriched provider")
    .provider
    .clone();
  assert!(matches!(
    enriched.resolve(context),
    Err(status) if status == andromeda_abi::AN_STATUS_NOT_FOUND
  ));
  let native = publications
    .iter()
    .find(|publication| publication.namespace == "game.ffxiv.native")
    .expect("unrelated native publication");
  assert_eq!(native.provider.resolve(context).unwrap().header().major, 1);

  let drain = adapter.event_drain().expect("actual adapter event drain");
  drain.bind_session(1, context as usize).unwrap();
  let render_thread = std::thread::current().id();
  let validations_before_activation = sessions.validations.load(Ordering::Acquire);
  assert_eq!(drain.activate_session(1), AN_OK);
  assert_eq!(std::thread::current().id(), render_thread);
  assert_eq!(
    sessions.validations.load(Ordering::Acquire),
    validations_before_activation,
    "activation must not replay or validate on an installer worker"
  );

  let reset_chat = unsafe { export::<unsafe extern "system" fn() -> i32>(module, b"fixture_chat_reset\0") };
  let reset_commands = unsafe { export::<unsafe extern "system" fn()>(module, b"producer_chat_reset\0") };
  unsafe {
    reset_chat();
    reset_commands();
  }
  let _ = min_hook_rs::initialize();
  adapter
    .install_hooks()
    .expect("real composed adapter hook installation");
  assert!(
    enriched.resolve(context).is_ok(),
    "provider must gate open only after real install"
  );

  let runtime = crate::game_api::test_runtime().expect("factory-owned runtime witness");
  let native_context = runtime.context().unwrap();
  let prepared = native_context
    .prepare_hook::<chat_candidate::Binding_bbac454dc957>(None)
    .unwrap();
  let address = prepared.revalidate(&native_context).unwrap();
  let print_message: Binding_bbac454dc957Fn = unsafe { std::mem::transmute(address as usize) };
  let receiver = Box::into_raw(Box::new([0u8; 8])).cast();
  let sender_bytes = [0xff, 0x00, 0x7f, 0x00];
  let message_bytes = [0x02, 0x27, 0xff, 0x00];
  let (sender, sender_storage) = native_string(&sender_bytes);
  let (message, message_storage) = native_string(&message_bytes);
  let result = unsafe {
    print_message(
      receiver,
      0xf3a5,
      sender.cast(),
      message.cast(),
      (-0x12345_i32) as u32,
      1
    )
  };
  assert_eq!(result, 0xc0de_1234);
  let probe = unsafe { export::<unsafe extern "system" fn(*mut u64)>(module, b"fixture_chat_probe\0") };
  let mut observed = [0u64; 14];
  unsafe { probe(observed.as_mut_ptr()) };
  assert_eq!(observed[0], 1, "PrintMessage original called once");
  assert_eq!(observed[4], 0xf3a5);
  assert_eq!(observed[5], (-0x12345_i32 as i64) as u64);
  assert_eq!(observed[6], 1);
  assert_eq!(observed[12], 0xc0de_1234);
  drop(sender_storage);
  drop(message_storage);

  let table = enriched.resolve(context).unwrap();
  let table = unsafe { &*(table.as_ptr() as *const AnEnrichedChatV1) };
  let pull = table.pull.expect("enriched pull table");
  let mut event = AnEnrichedChatEventV1::default();
  let mut buffer = [0u8; 64];
  assert_eq!(
    unsafe {
      pull(
        context,
        &mut event,
        std::mem::size_of::<AnEnrichedChatEventV1>() as u32,
        buffer.as_mut_ptr(),
        buffer.len() as u32
      )
    },
    AN_OK
  );
  assert_eq!(event.kind.namespace, incoming_chat::FFXIV_CHAT_KIND_NAMESPACE);
  assert_eq!(&buffer[..event.sender_len as usize], &sender_bytes);
  let message_start = event.message_offset as usize;
  assert_eq!(
    &buffer[message_start..message_start + event.message_len as usize],
    &message_bytes
  );

  let sender2_bytes = [0x01, 0x00, 0x02, 0x00];
  let message2_bytes = [0x03, 0x00, 0x04, 0x00];
  let (sender2, sender2_storage) = native_string(&sender2_bytes);
  let (message2, message2_storage) = native_string(&message2_bytes);
  assert_eq!(
    unsafe { print_message(receiver, 0x0081, sender2.cast(), message2.cast(), 7, 0) },
    0xc0de_1234
  );
  drop(sender2_storage);
  drop(message2_storage);
  unsafe {
    drop(Box::from_raw(sender2));
    drop(Box::from_raw(message2));
  }
  unsafe { probe(observed.as_mut_ptr()) };
  assert_eq!(observed[0], 2, "second record remains queued before revoke");

  adapter.deactivate();
  assert!(matches!(
    enriched.resolve(context),
    Err(status) if status == andromeda_abi::AN_STATUS_NOT_FOUND
  ));
  let mut revoked = AnEnrichedChatEventV1::default();
  assert_eq!(
    unsafe {
      pull(
        context,
        &mut revoked,
        std::mem::size_of::<AnEnrichedChatEventV1>() as u32,
        buffer.as_mut_ptr(),
        buffer.len() as u32
      )
    },
    andromeda_abi::AN_STATUS_REVOKED
  );
  println!(
    "INCOMING_CHAT_COMPOSED_BODY_DONE factory=verified initial_publication=true shell_target=installed candidate_target=prepared original_calls=2 raw_owned=true revoke=true"
  );
  unsafe {
    drop(Box::from_raw(sender));
    drop(Box::from_raw(message));
    drop(Box::from_raw(receiver));
    drop(Box::from_raw(context.cast::<u8>()));
  }
}

#[test]
#[ignore = "requires one independently compiled chat-producer.dll containing both fixture lanes"]
fn real_composed_adapter_without_candidate_keeps_enriched_unavailable() {
  let (adapter, _sessions, context, module) = composed_fixture_routes(false, true);
  let context = context as *mut c_void;
  let publications = adapter.interfaces();
  let enriched = publications
    .iter()
    .find(|publication| publication.namespace == andromeda_abi::chat::ENRICHED_CHAT_NAMESPACE)
    .expect("initial adapter snapshot must retain gated enriched provider")
    .provider
    .clone();
  let native = publications
    .iter()
    .find(|publication| publication.namespace == "game.ffxiv.native")
    .expect("unrelated native publication");
  assert!(native.provider.resolve(context).is_ok());
  assert!(matches!(
    enriched.resolve(context),
    Err(status) if status == andromeda_abi::AN_STATUS_NOT_FOUND
  ));
  let drain = adapter.event_drain().expect("actual adapter event drain");
  drain.bind_session(1, context as usize).unwrap();
  assert_eq!(drain.activate_session(1), AN_OK);
  let _ = min_hook_rs::initialize();
  let runtime = crate::game_api::test_runtime().expect("factory-owned runtime witness");
  let native_context = runtime.context().unwrap();
  let duty_target = native_context
    .prepare_hook::<andromeda_ffxiv_api::native::binding_metadata::Binding_f619f72999f5>(None)
    .unwrap()
    .revalidate(&native_context)
    .unwrap();
  adapter
    .install_hooks()
    .expect("canonical-only composition installs existing hook");
  let notifications = publications
    .iter()
    .find(|publication| publication.namespace == NOTIFICATIONS_NAMESPACE)
    .expect("notification publication remains available without candidate")
    .provider
    .clone();
  let notification_table = notifications.resolve(context).unwrap();
  let notification_table = unsafe { &*(notification_table.as_ptr() as *const AnNotificationsV1) };
  let duty: Binding_f619f72999f5Fn = unsafe { std::mem::transmute(duty_target as usize) };
  let packet = Box::into_raw(Box::new([0u8; 0x28]));
  unsafe {
    (*packet)[0] = 3;
    (&mut *packet)[0x1c..0x1e].copy_from_slice(&0x2468u16.to_le_bytes());
    duty(packet.cast());
  }
  let duty_probe = unsafe { export::<unsafe extern "system" fn(*mut u64)>(module, b"fixture_duty_probe\0") };
  let mut duty_observed = [0u64; 4];
  unsafe { duty_probe(duty_observed.as_mut_ptr()) };
  assert_eq!(duty_observed, [1, packet as usize as u64, 0x2468, 0xbeef]);
  let mut notification = AnNotificationV1::default();
  assert_eq!(
    unsafe {
      notification_table.pull.unwrap()(
        context,
        &mut notification,
        std::mem::size_of::<AnNotificationV1>() as u32
      )
    },
    AN_OK
  );
  assert_eq!(notification.kind.value, 2);
  assert_eq!(notification.subject_id, 0x2468);
  unsafe {
    drop(Box::from_raw(packet));
  }
  let reset_commands = unsafe { export::<unsafe extern "system" fn()>(module, b"producer_chat_reset\0") };
  let set_result = unsafe { export::<unsafe extern "system" fn(i32)>(module, b"producer_chat_result\0") };
  let run_chat = unsafe {
    export::<unsafe extern "system" fn(*const u8, u64, u64, usize, usize) -> i32>(module, b"producer_run_chat\0")
  };
  let probe = unsafe { export::<unsafe extern "system" fn(*mut u64)>(module, b"producer_chat_probe\0") };
  let payload = b"/unrelated\0";
  unsafe {
    reset_commands();
    set_result(-1);
    assert_eq!(
      run_chat(
        payload.as_ptr(),
        payload.len() as u64,
        payload.len() as u64,
        0x1111,
        0x2222
      ),
      -1
    );
  }
  let mut command_probe = [0u64; 8];
  unsafe { probe(command_probe.as_mut_ptr()) };
  assert_eq!(command_probe[0], 1, "canonical ShellCommands hook still installed");
  assert!(matches!(
    enriched.resolve(context),
    Err(status) if status == andromeda_abi::AN_STATUS_NOT_FOUND
  ));
  assert!(
    native.provider.resolve(context).is_ok(),
    "unrelated native interface remains usable"
  );
  adapter.deactivate();
  println!(
    "INCOMING_CHAT_COMPOSED_ABSENT_BODY_DONE factory=verified shell_target=installed candidate=unavailable enriched=not_found native=available"
  );
  unsafe { drop(Box::from_raw(context.cast::<u8>())) };
}

#[test]
#[ignore = "requires independently compiled chat_native.c fixture DLL; run the Phase2 fixture driver"]
fn real_candidate_print_message_detour_publishes_owned_raw_event() {
  let (_services, _metadata, runtime, registry) = fixture(true);
  let target = registry.verified_incoming_chat_target(runtime.clone()).unwrap();
  assert_eq!(target.revalidate(), Ok(()));
  let service =
    EnrichedChatService::new(andromeda_native::support::Admission::new(), Arc::new(FixtureSessions)).unwrap();
  let context = Box::into_raw(Box::new(1u8)) as *mut c_void;
  service.bind_session(1, context as usize).unwrap();
  assert_eq!(service.activate_session(1), AN_OK);
  let interface = incoming_chat::EnrichedChatInterface::new(service.clone());
  assert!(matches!(
    interface.resolve(context),
    Err(status) if status == andromeda_abi::AN_STATUS_NOT_FOUND
  ));
  let group = HookGroup::new().unwrap();
  let address = target.address();
  let sender_bytes = [0xff, 0x00, 0x7f, 0x00];
  let message_bytes = [0x02, 0x27, 0xff, 0x00];
  let (sender, sender_storage) = native_string(&sender_bytes);
  let (message, message_storage) = native_string(&message_bytes);
  let receiver = Box::into_raw(Box::new([0u8; 8])).cast();
  let original: Binding_bbac454dc957Fn = unsafe { std::mem::transmute(address as usize) };
  let _ = min_hook_rs::initialize();
  // The hook must be installed before invoking the generated candidate target.
  assert_eq!(
    incoming_chat::try_install(crate::registry::TargetResolution::Ready(target), service.clone(), group),
    incoming_chat::InstallOutcome::Installed
  );
  interface.mark_installed();
  let result = unsafe {
    original(
      receiver,
      0xf3a5,
      sender.cast(),
      message.cast(),
      (-0x12345_i32) as u32,
      1
    )
  };
  assert_eq!(result, 0xc0de_1234);
  let probe = unsafe {
    export::<unsafe extern "system" fn(*mut u64)>(runtime.module().metadata().handle, b"fixture_chat_probe\0")
  };
  let mut observed = [0u64; 14];
  unsafe { probe(observed.as_mut_ptr()) };
  assert_eq!(observed[0], 1, "the native original is called exactly once");
  assert_eq!(observed[1], receiver as usize as u64);
  assert_eq!(observed[2], sender as usize as u64);
  assert_eq!(observed[3], message as usize as u64);
  assert_eq!(observed[4], 0xf3a5);
  assert_eq!(observed[5], (-0x12345_i32 as i64) as u64);
  assert_eq!(observed[6], 1);
  assert_eq!(observed[12], 0xc0de_1234);
  drop(sender_storage);
  drop(message_storage);
  let table = interface.resolve(context).unwrap();
  let table = unsafe { &*(table.as_ptr() as *const andromeda_abi::chat::AnEnrichedChatV1) };
  let mut event = AnEnrichedChatEventV1::default();
  let mut buffer = [0u8; 64];
  let pull = table.pull.expect("enriched pull table");
  assert_eq!(
    unsafe {
      pull(
        context,
        &mut event,
        std::mem::size_of::<AnEnrichedChatEventV1>() as u32,
        buffer.as_mut_ptr(),
        buffer.len() as u32
      )
    },
    AN_OK
  );
  assert_eq!(event.kind.value, 0xf3a5 & 0x7f);
  assert_eq!(event.kind.namespace, incoming_chat::FFXIV_CHAT_KIND_NAMESPACE);
  assert_eq!(
    event.kind.provenance,
    andromeda_abi::chat::AN_CHAT_KIND_PROVENANCE_ADAPTER
  );
  assert_eq!(&buffer[..event.sender_len as usize], &sender_bytes);
  let message_start = event.message_offset as usize;
  assert_eq!(
    &buffer[message_start..message_start + event.message_len as usize],
    &message_bytes
  );
  println!(
    "INCOMING_CHAT_NATIVE_BODY_DONE log_info=0xf3a5 masked_kind=0x25 timestamp=-74565 silent=1 raw_owned=true original_once=true"
  );
  service.close_session(1);
  let mut revoked = AnEnrichedChatEventV1::default();
  assert_eq!(
    unsafe {
      pull(
        context,
        &mut revoked,
        std::mem::size_of::<AnEnrichedChatEventV1>() as u32,
        buffer.as_mut_ptr(),
        buffer.len() as u32
      )
    },
    andromeda_abi::AN_STATUS_REVOKED
  );
  incoming_chat::deactivate();
  unsafe {
    drop(Box::from_raw(sender));
    drop(Box::from_raw(message));
    drop(Box::from_raw(receiver));
    drop(Box::from_raw(context.cast::<u8>()));
  }
}

#[test]
#[ignore = "requires independently compiled chat_native.c fixture DLL; run the Phase2 fixture driver"]
fn absent_candidate_entry_is_unavailable_without_installing() {
  let (_services, _metadata, runtime, registry) = fixture(false);
  assert!(matches!(
    registry.verified_incoming_chat_target(runtime),
    Err(andromeda_abi::AN_STATUS_NOT_READY)
  ));
}
