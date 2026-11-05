use super::*;
use andromeda_abi::AnStr;
use std::{
  collections::HashMap,
  ffi::c_void,
  mem::MaybeUninit,
  slice,
  sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering}
  },
  thread
};

struct Access(Mutex<HashMap<usize, u64>>);
static NEXT_CONTEXT: AtomicUsize = AtomicUsize::new(0x41_0000);

impl SessionAccess for Access {
  fn validate(&self, context: *mut c_void) -> Result<u64, AnStatus> {
    self
      .0
      .lock()
      .unwrap()
      .get(&(context as usize))
      .copied()
      .ok_or(AN_STATUS_REVOKED)
  }
}

fn key(name: &str) -> InstallationKey {
  let manifest_path = if cfg!(windows) {
    PathBuf::from(format!("C:/andromeda/manifests/{name}.json"))
  } else {
    PathBuf::from(format!("/andromeda/manifests/{name}.json"))
  };
  let binary_path = if cfg!(windows) {
    PathBuf::from(format!("C:/andromeda/binaries/{name}.dll"))
  } else {
    PathBuf::from(format!("/andromeda/binaries/{name}.dll"))
  };
  InstallationKey {
    manifest_id: name.to_owned(),
    manifest_path,
    binary_path
  }
}

fn identity(id: u64, name: &str, publish: bool, receive: bool, target: Option<ReceiverKey>) -> SessionIdentity {
  SessionIdentity {
    session_id: id,
    plugin_id: name.to_owned(),
    installation_key: key(name),
    route_capabilities: RouteCapabilities {
      publish,
      receive,
      selected_receiver: target
    },
    session_generation: id + 1000
  }
}

fn context(access: &Access, id: u64) -> *mut c_void {
  let context = NEXT_CONTEXT.fetch_add(1, Ordering::Relaxed);
  access.0.lock().unwrap().insert(context, id);
  context as *mut c_void
}

fn setup() -> (Arc<PluginMessagesService>, Arc<Access>, *mut c_void, *mut c_void) {
  let access = Arc::new(Access(Mutex::new(HashMap::new())));
  let service = PluginMessagesService::new(access.clone());
  let receiver_key = ReceiverKey {
    plugin_id: "consumer".to_owned(),
    installation_key: key("consumer")
  };
  let publisher = identity(1, "publisher", true, false, Some(receiver_key));
  let consumer = identity(2, "consumer", false, true, None);
  let publisher_context = context(&access, 1);
  let consumer_context = context(&access, 2);
  service.bind_session(publisher_context, publisher).unwrap();
  service.bind_session(consumer_context, consumer).unwrap();
  // Host lifecycle APIs are keyed by the validated session ID, not context.
  assert_eq!(service.activate_session(2), AN_OK);
  assert_eq!(service.activate_session(1), AN_OK);
  (service, access, publisher_context, consumer_context)
}

#[test]
fn broker_positive_copies_host_owned_unicode_and_assigns_route_metadata() {
  let (service, _access, publisher, consumer) = setup();
  let avatar = String::from("https://example.invalid/é.png");
  let message = String::from("こんにちは 🌙");
  assert_eq!(service.send(publisher, avatar.as_bytes(), message.as_bytes()), AN_OK);
  drop((avatar, message));
  let mut record = AnPluginMessageV1::default();
  let mut bytes = [0; 128];
  assert_eq!(service.pull(consumer, &mut record, &mut bytes), AN_OK);
  assert_ne!(record.publisher_id, 0);
  assert_ne!(record.publisher_generation, 0);
  assert_ne!(record.mailbox_generation, 0);
  assert_eq!(record.inbox_sequence, 1);
  assert_eq!(
    &bytes[record.avatar_offset as usize..][..record.avatar_len as usize],
    "https://example.invalid/é.png".as_bytes()
  );
  assert_eq!(
    &bytes[record.message_offset as usize..][..record.message_len as usize],
    "こんにちは 🌙".as_bytes()
  );
  println!(
    "PLUGIN_MESSAGES_BROKER_BODY_DONE publisher_id={} generation={}",
    record.publisher_id, record.publisher_generation
  );
}

#[test]
fn missing_grant_and_cached_revocation_fail_closed() {
  let access = Arc::new(Access(Mutex::new(HashMap::new())));
  let service = PluginMessagesService::new(access.clone());
  let context = context(&access, 7);
  service
    .bind_session(context, identity(7, "anonymous", false, false, None))
    .unwrap();
  assert!(matches!(
    service.interface_publication().provider.resolve(context),
    Err(AN_STATUS_UNSUPPORTED)
  ));
  assert_eq!(service.send(context, b"a", b"m"), AN_STATUS_UNSUPPORTED);
  service.close_session(7).unwrap();
  assert!(matches!(
    service.interface_publication().provider.resolve(context),
    Err(AN_STATUS_REVOKED)
  ));
}

#[test]
fn wrong_thread_short_retry_and_exact_overwrite_are_enforced() {
  let (service, _access, publisher, consumer) = setup();
  service.send(publisher, b"a", b"first");
  let consumer_address = consumer as usize;
  let worker = {
    let service = service.clone();
    thread::spawn(move || {
      let mut record = AnPluginMessageV1::default();
      let mut bytes = [0; 32];
      service.pull(consumer_address as *mut c_void, &mut record, &mut bytes)
    })
  };
  assert_eq!(worker.join().unwrap(), AN_STATUS_REVOKED);
  let mut short = AnPluginMessageV1::default();
  let mut tiny = [0; 1];
  assert_eq!(
    service.pull(consumer, &mut short, &mut tiny),
    AN_STATUS_BUFFER_TOO_SMALL
  );
  for index in 0..PLUGIN_MESSAGES_MAX_RECORDS {
    service.send(publisher, b"a", index.to_string().as_bytes());
  }
  let mut record = AnPluginMessageV1::default();
  let mut bytes = [0; 32];
  assert_eq!(service.pull(consumer, &mut record, &mut bytes), AN_OK);
  assert_eq!(record.inbox_sequence, 2);
  assert_eq!(record.skipped, 1);
}

#[test]
fn explicit_rebind_moves_cached_message_pull_to_b_without_resetting_cursor() {
  let (service, _access, publisher, consumer) = setup();
  service.send(publisher, b"a", b"first");
  let mut first = AnPluginMessageV1::default();
  let mut bytes = [0; 32];
  assert_eq!(service.pull(consumer, &mut first, &mut bytes), AN_OK);
  service.send(publisher, b"a", b"second");

  let previous = thread::current().id();
  let (ready_tx, ready_rx) = std::sync::mpsc::channel();
  let (go_tx, go_rx) = std::sync::mpsc::channel();
  let service_on_b = service.clone();
  let consumer_address = consumer as usize;
  let worker = thread::spawn(move || {
    ready_tx.send(thread::current().id()).unwrap();
    go_rx.recv().unwrap();
    let mut record = AnPluginMessageV1::default();
    let mut bytes = [0; 32];
    let status = service_on_b.pull(consumer_address as *mut c_void, &mut record, &mut bytes);
    (status, record.inbox_sequence)
  });
  let replacement = ready_rx.recv().unwrap();
  assert_eq!(service.rebind_session(2, previous, replacement), AN_OK);
  go_tx.send(()).unwrap();
  assert_eq!(worker.join().unwrap(), (AN_OK, 2));

  let mut record = AnPluginMessageV1::default();
  assert_eq!(service.pull(consumer, &mut record, &mut bytes), AN_STATUS_REVOKED);
}

#[test]
fn ffi_rejects_overlap_and_short_output_without_advancing() {
  let (service, _access, publisher, consumer) = setup();
  let publication = service.interface_publication();
  let table = unsafe { &*(publication.provider.resolve(consumer).unwrap().as_ptr() as *const AnPluginMessagesV1) };
  let mut record = MaybeUninit::<AnPluginMessageV1>::uninit();
  let mut bytes = [0u8; 16];
  assert_eq!(
    unsafe {
      (table.send.unwrap())(
        publisher,
        AnStr {
          ptr: bytes.as_ptr(),
          len: 1
        },
        AnStr {
          ptr: bytes.as_ptr(),
          len: 1
        }
      )
    },
    AN_STATUS_INVALID_ARGUMENT
  );
  assert_eq!(
    unsafe { (table.pull.unwrap())(consumer, record.as_mut_ptr(), 1, bytes.as_mut_ptr(), bytes.len() as u32) },
    AN_STATUS_BUFFER_TOO_SMALL
  );
  assert_eq!(
    unsafe {
      (table.pull.unwrap())(
        consumer,
        record.as_mut_ptr(),
        std::mem::size_of::<AnPluginMessageV1>() as u32,
        std::ptr::null_mut(),
        (PLUGIN_MESSAGES_MAX_PAYLOAD_BYTES as u32).saturating_add(1)
      )
    },
    AN_STATUS_INVALID_ARGUMENT
  );
}

#[test]
fn ffi_pull_copies_owned_utf8_into_uninitialized_c_storage_and_retries_short() {
  let (service, _access, publisher, consumer) = setup();
  let publication = service.interface_publication();
  let table = unsafe { &*(publication.provider.resolve(consumer).unwrap().as_ptr() as *const AnPluginMessagesV1) };
  assert_eq!(
    service.send(publisher, "头像".as_bytes(), "こんにちは 🌙".as_bytes()),
    AN_OK
  );

  let mut short_record = MaybeUninit::<AnPluginMessageV1>::uninit();
  let short_status = unsafe {
    (table.pull.unwrap())(
      consumer,
      short_record.as_mut_ptr(),
      std::mem::size_of::<AnPluginMessageV1>() as u32,
      std::ptr::null_mut(),
      0
    )
  };
  assert_eq!(short_status, AN_STATUS_BUFFER_TOO_SMALL);
  let short_record = unsafe { short_record.assume_init() };
  assert_eq!(short_record.inbox_sequence, 1);
  assert_eq!(short_record.buffer_len as usize, "头像こんにちは 🌙".len());

  let mut record = MaybeUninit::<AnPluginMessageV1>::uninit();
  let mut bytes = [MaybeUninit::<u8>::uninit(); 64];
  let status = unsafe {
    (table.pull.unwrap())(
      consumer,
      record.as_mut_ptr(),
      std::mem::size_of::<AnPluginMessageV1>() as u32,
      bytes.as_mut_ptr().cast::<u8>(),
      bytes.len() as u32
    )
  };
  assert_eq!(status, AN_OK);
  let record = unsafe { record.assume_init() };
  let copied = unsafe { slice::from_raw_parts(bytes.as_ptr().cast::<u8>(), record.buffer_len as usize) };
  assert_eq!(copied, "头像こんにちは 🌙".as_bytes());
}

#[test]
fn global_cap_rejects_before_sequence_assignment() {
  let access = Arc::new(Access(Mutex::new(HashMap::new())));
  let service = PluginMessagesService::new(access.clone());
  let receiver_a = ReceiverKey {
    plugin_id: "receiver-a".to_owned(),
    installation_key: key("receiver-a")
  };
  let receiver_b = ReceiverKey {
    plugin_id: "receiver-b".to_owned(),
    installation_key: key("receiver-b")
  };
  let identities = [
    identity(1, "publisher-a", true, false, Some(receiver_a.clone())),
    identity(2, "receiver-a", false, true, None),
    identity(3, "publisher-b", true, false, Some(receiver_b.clone())),
    identity(4, "receiver-b", false, true, None)
  ];
  let contexts = identities
    .iter()
    .map(|identity| context(&access, identity.session_id))
    .collect::<Vec<_>>();
  for (context, identity) in contexts.iter().copied().zip(identities) {
    service.bind_session(context, identity).unwrap();
  }
  for id in 1..=4 {
    assert_eq!(service.activate_session(id), AN_OK);
  }
  let payload = vec![b'x'; PLUGIN_MESSAGES_MAX_PAYLOAD_BYTES];
  for _ in 0..PLUGIN_MESSAGES_MAX_RECORDS {
    assert_eq!(service.send(contexts[0], &[], &payload), AN_OK);
  }
  assert_eq!(service.send(contexts[2], &[], &payload), AN_STATUS_NOT_READY);
  let mut record = AnPluginMessageV1::default();
  let mut bytes = vec![0; PLUGIN_MESSAGES_MAX_PAYLOAD_BYTES];
  assert_eq!(service.pull(contexts[3], &mut record, &mut bytes), AN_STATUS_NOT_FOUND);
}

#[test]
fn identity_labels_must_match_manifest_ids() {
  let access = Arc::new(Access(Mutex::new(HashMap::new())));
  let service = PluginMessagesService::new(access.clone());
  let context_a = context(&access, 91);
  let mut invalid = identity(91, "plugin", false, true, None);
  invalid.installation_key.manifest_id = "different-manifest".to_owned();
  assert_eq!(
    service.bind_session(context_a, invalid),
    Err(AN_STATUS_INVALID_ARGUMENT)
  );

  let context_b = context(&access, 92);
  let mut invalid = identity(
    92,
    "plugin",
    true,
    false,
    Some(ReceiverKey {
      plugin_id: "receiver".to_owned(),
      installation_key: key("receiver")
    })
  );
  invalid
    .route_capabilities
    .selected_receiver
    .as_mut()
    .unwrap()
    .installation_key
    .manifest_id = "other".to_owned();
  assert_eq!(
    service.bind_session(context_b, invalid),
    Err(AN_STATUS_INVALID_ARGUMENT)
  );
}

#[test]
fn distinct_approved_installations_receive_distinct_publisher_ids() {
  let access = Arc::new(Access(Mutex::new(HashMap::new())));
  let service = PluginMessagesService::new(access.clone());
  let receiver_key = ReceiverKey {
    plugin_id: "receiver".to_owned(),
    installation_key: key("receiver")
  };
  let first = identity(101, "publisher", true, false, Some(receiver_key.clone()));
  let mut second = first.clone();
  second.session_id = 102;
  second.session_generation = 1102;
  second.installation_key.binary_path = if cfg!(windows) {
    PathBuf::from("C:/andromeda/binaries/other-publisher.dll")
  } else {
    PathBuf::from("/andromeda/binaries/other-publisher.dll")
  };
  let receiver = identity(103, "receiver", false, true, None);
  let first_context = context(&access, first.session_id);
  let second_context = context(&access, second.session_id);
  let receiver_context = context(&access, receiver.session_id);
  service.bind_session(first_context, first).unwrap();
  service.bind_session(second_context, second).unwrap();
  service.bind_session(receiver_context, receiver).unwrap();
  for id in [101, 102, 103] {
    assert_eq!(service.activate_session(id), AN_OK);
  }
  assert_eq!(service.send(first_context, b"", b"one"), AN_OK);
  assert_eq!(service.send(second_context, b"", b"two"), AN_OK);
  let mut bytes = [0; 8];
  let mut first_record = AnPluginMessageV1::default();
  let mut second_record = AnPluginMessageV1::default();
  assert_eq!(service.pull(receiver_context, &mut first_record, &mut bytes), AN_OK);
  assert_eq!(service.pull(receiver_context, &mut second_record, &mut bytes), AN_OK);
  assert_ne!(first_record.publisher_id, second_record.publisher_id);
}

#[test]
fn publisher_revoke_preserves_old_records_but_receiver_revoke_drops_inbox() {
  let (service, _access, publisher, consumer) = setup();
  assert_eq!(service.send(publisher, b"", b"old-generation"), AN_OK);
  service.close_session(1).unwrap();
  let mut publisher_quiet = false;
  for _ in 0..100 {
    publisher_quiet = service.session_quiescent(1);
    if publisher_quiet {
      break;
    }
    thread::yield_now();
  }
  assert!(publisher_quiet);
  let mut record = AnPluginMessageV1::default();
  let mut bytes = [0; 32];
  assert_eq!(service.pull(consumer, &mut record, &mut bytes), AN_OK);
  assert_eq!(record.message_len, "old-generation".len() as u32);

  service.close_session(2).unwrap();
  let mut consumer_quiet = false;
  for _ in 0..100 {
    consumer_quiet = service.session_quiescent(2);
    if consumer_quiet {
      break;
    }
    thread::yield_now();
  }
  assert!(consumer_quiet);
  assert_eq!(service.pull(consumer, &mut record, &mut bytes), AN_STATUS_REVOKED);
}

#[test]
fn contended_close_is_nonblocking_and_quiescence_retries_cleanup() {
  let (service, _access, _publisher, _consumer) = setup();
  let held_state = service.state.lock().unwrap();
  assert_eq!(service.close_session(1), Err(AN_STATUS_NOT_READY));
  assert!(!service.session_quiescent(1));
  drop(held_state);
  service.close_session(1).unwrap();
  assert!(service.session_quiescent(1));
}

#[test]
fn ffi_route_contention_defers_detachment_without_dropping_binding() {
  let (service, _access, _publisher, consumer) = setup();
  service.close_session(1).unwrap();
  let quiet = ffi::with_routes_lock_for_test(|| service.session_quiescent(1));
  assert!(!quiet);
  assert!(service.interface_publication().provider.resolve(consumer).is_ok());
  assert!(service.session_quiescent(1));
}

#[test]
fn revoked_cached_ffi_call_does_not_touch_output_storage() {
  let (service, _access, _publisher, consumer) = setup();
  let table = unsafe {
    &*(service
      .interface_publication()
      .provider
      .resolve(consumer)
      .unwrap()
      .as_ptr() as *const AnPluginMessagesV1)
  };
  service.close_session(2).unwrap();
  let mut record = AnPluginMessageV1 {
    publisher_id: 0xfeed,
    ..Default::default()
  };
  let mut bytes = [0xa5u8; 32];
  let status = unsafe {
    (table.pull.unwrap())(
      consumer,
      &mut record,
      std::mem::size_of::<AnPluginMessageV1>() as u32,
      bytes.as_mut_ptr(),
      bytes.len() as u32
    )
  };
  assert_eq!(status, AN_STATUS_REVOKED);
  assert_eq!(record.publisher_id, 0xfeed);
  assert_eq!(bytes, [0xa5u8; 32]);
}

#[test]
fn endpoint_routes_do_not_cross_services() {
  let access = Arc::new(Access(Mutex::new(HashMap::new())));
  let first = PluginMessagesService::new(access.clone());
  let second = PluginMessagesService::new(access.clone());
  let context = context(&access, 201);
  first
    .bind_session(context, identity(201, "endpoint", false, true, None))
    .unwrap();
  assert_eq!(
    second.bind_session(context, identity(201, "endpoint", false, true, None)),
    Err(AN_STATUS_STALE)
  );
  assert!(matches!(
    second.interface_publication().provider.resolve(context),
    Err(AN_STATUS_REVOKED)
  ));
}
