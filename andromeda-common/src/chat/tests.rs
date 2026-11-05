use super::*;
use std::{
  collections::HashMap,
  ffi::c_void,
  mem::MaybeUninit,
  ptr,
  sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering}
  },
  thread
};

struct Access(Mutex<HashMap<usize, u64>>);
static NEXT_CONTEXT: AtomicUsize = AtomicUsize::new(0x1000);

fn context() -> usize {
  NEXT_CONTEXT.fetch_add(1, Ordering::Relaxed)
}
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

fn fixture() -> (Arc<ChatService>, Arc<Access>) {
  let access = Arc::new(Access(Mutex::new(HashMap::new())));
  let service = ChatService::new(Admission::new(), access.clone()).unwrap();
  (service, access)
}
fn bind(service: &ChatService, access: &Access, id: u64, context: usize) -> *mut c_void {
  access.0.lock().unwrap().insert(context, id);
  service.bind_session(id, context).unwrap();
  service.activate_session(id);
  context as *mut c_void
}
fn pull(service: &ChatService, context: *mut c_void, buffer: &mut [u8]) -> (AnStatus, AnChatEventV1) {
  let mut event = AnChatEventV1::default();
  let status = service.pull(context, &mut event, buffer);
  (status, event)
}

#[test]
fn positive_pull_owns_unicode_after_inputs_drop() {
  let (service, access) = fixture();
  let context = bind(&service, &access, 1, context());
  let source = String::from("源");
  let channel = String::from("一般");
  let sender = String::from("Élodie");
  let text = String::from("こんにちは 🌙");
  service
    .publish(
      source.as_bytes(),
      channel.as_bytes(),
      sender.as_bytes(),
      text.as_bytes()
    )
    .unwrap();
  drop((source, channel, sender, text));
  let mut buffer = [0; 128];
  let (status, event) = pull(&service, context, &mut buffer);
  assert_eq!(status, AN_OK);
  assert_eq!(
    &buffer[event.source_offset as usize..][..event.source_len as usize],
    "源".as_bytes()
  );
  assert_eq!(
    &buffer[event.channel_offset as usize..][..event.channel_len as usize],
    "一般".as_bytes()
  );
  assert_eq!(
    &buffer[event.sender_offset as usize..][..event.sender_len as usize],
    "Élodie".as_bytes()
  );
  assert_eq!(
    &buffer[event.text_offset as usize..][..event.text_len as usize],
    "こんにちは 🌙".as_bytes()
  );
  assert_eq!(event.skipped, 0);
  println!(
    "CHAT_ABI_BODY_DONE service_generation={} sequence={} skipped={} bytes={}",
    event.service_generation, event.sequence, event.skipped, event.buffer_len
  );
}

#[test]
fn sessions_have_independent_cursors_and_activation_starts_at_tail() {
  let (service, access) = fixture();
  let first = bind(&service, &access, 1, context());
  service.publish(b"s", b"c", b"a", b"one").unwrap();
  let second = bind(&service, &access, 2, context());
  service.publish(b"s", b"c", b"b", b"two").unwrap();
  let mut buffer = [0; 32];
  let (status, event) = pull(&service, first, &mut buffer);
  assert_eq!(status, AN_OK);
  assert_eq!(event.sequence, 1);
  let (status, event) = pull(&service, first, &mut buffer);
  assert_eq!(status, AN_OK);
  assert_eq!(event.sequence, 2);
  let (status, _) = pull(&service, second, &mut buffer);
  assert_eq!(status, AN_OK);
  let (status, _) = pull(&service, second, &mut buffer);
  assert_eq!(status, AN_STATUS_NOT_FOUND);
}

#[test]
fn activation_assigns_render_thread_after_worker_bind() {
  let access = Arc::new(Access(Mutex::new(HashMap::new())));
  let service = ChatService::new(Admission::new(), access.clone()).unwrap();
  let context = context();
  access.0.lock().unwrap().insert(context, 7);
  let binder = {
    let service = service.clone();
    thread::spawn(move || service.bind_session(7, context))
  };
  binder.join().unwrap().unwrap();

  assert_eq!(service.activate_session(7), AN_OK);
  assert_eq!(service.activate_session(7), AN_OK);
  service.publish(b"s", b"c", b"a", b"render").unwrap();
  let mut buffer = [0; 32];
  let (status, event) = pull(&service, context as *mut c_void, &mut buffer);
  assert_eq!(status, AN_OK);
  assert_eq!(event.sequence, 1);

  let wrong_thread = {
    let service = service.clone();
    thread::spawn(move || {
      assert_eq!(service.activate_session(7), AN_STATUS_REVOKED);
      let mut event = AnChatEventV1::default();
      let mut buffer = [0; 32];
      service.pull(context as *mut c_void, &mut event, &mut buffer)
    })
  };
  assert_eq!(wrong_thread.join().unwrap(), AN_STATUS_REVOKED);
  service.close_session(7);
  assert!(service.session_quiescent(7));
  let mut event = AnChatEventV1::default();
  assert_eq!(
    service.pull(context as *mut c_void, &mut event, &mut buffer),
    AN_STATUS_REVOKED
  );
}

#[test]
fn explicit_rebind_moves_cached_pull_to_b_without_resetting_cursor() {
  let (service, access) = fixture();
  let context = bind(&service, &access, 7, context());
  service.publish(b"s", b"c", b"a", b"one").unwrap();
  let mut buffer = [0; 32];
  assert_eq!(pull(&service, context, &mut buffer).1.sequence, 1);
  service.publish(b"s", b"c", b"a", b"two").unwrap();

  let previous = thread::current().id();
  let (ready_tx, ready_rx) = std::sync::mpsc::channel();
  let (go_tx, go_rx) = std::sync::mpsc::channel();
  let service_on_b = service.clone();
  let context_address = context as usize;
  let worker = thread::spawn(move || {
    ready_tx.send(thread::current().id()).unwrap();
    go_rx.recv().unwrap();
    let mut event = AnChatEventV1::default();
    let mut buffer = [0; 32];
    let status = service_on_b.pull(context_address as *mut c_void, &mut event, &mut buffer);
    (status, event.sequence)
  });
  let replacement = ready_rx.recv().unwrap();
  assert_eq!(service.rebind_session(7, previous, replacement), AN_OK);
  go_tx.send(()).unwrap();
  assert_eq!(worker.join().unwrap(), (AN_OK, 2));

  let (status, _) = pull(&service, context, &mut buffer);
  assert_eq!(status, AN_STATUS_REVOKED, "old owner remains denied after handoff");
}

#[test]
fn bind_is_host_reservation_until_authoritative_mapping_exists() {
  let (service, access) = fixture();
  let context = context();
  let binder = {
    let service = service.clone();
    thread::spawn(move || service.bind_session(41, context))
  };
  binder.join().unwrap().unwrap();

  assert!(matches!(
    service.interface_publication().provider.resolve(context as *mut c_void),
    Err(AN_STATUS_REVOKED)
  ));
  let mut event = AnChatEventV1::default();
  let mut buffer = [0; 1];
  assert_eq!(
    service.pull(context as *mut c_void, &mut event, &mut buffer),
    AN_STATUS_REVOKED
  );
  let status = unsafe {
    (ffi::TABLE.pull.unwrap())(
      context as *mut c_void,
      &mut event,
      std::mem::size_of::<AnChatEventV1>() as u32,
      std::ptr::null_mut(),
      0
    )
  };
  assert_eq!(status, AN_STATUS_REVOKED);

  access.0.lock().unwrap().insert(context, 41);
  service
    .interface_publication()
    .provider
    .resolve(context as *mut c_void)
    .unwrap();
  assert_eq!(
    service.pull(context as *mut c_void, &mut event, &mut buffer),
    AN_STATUS_NOT_READY
  );
}

#[test]
fn reservation_conflicts_and_mismatches_do_not_move_cursor() {
  let (service, access) = fixture();
  let first_context = context();
  let second_context = context();
  assert_eq!(service.bind_session(0, first_context), Err(AN_STATUS_INVALID_ARGUMENT));
  assert_eq!(service.bind_session(1, 0), Err(AN_STATUS_INVALID_ARGUMENT));
  service.bind_session(1, first_context).unwrap();
  assert_eq!(service.bind_session(2, first_context), Err(AN_STATUS_STALE));
  assert_eq!(service.bind_session(1, second_context), Err(AN_STATUS_REVOKED));

  access.0.lock().unwrap().insert(first_context, 1);
  assert_eq!(service.activate_session(1), AN_OK);
  service.publish(b"s", b"c", b"a", b"one").unwrap();
  access.0.lock().unwrap().insert(first_context, 99);
  let mut event = AnChatEventV1::default();
  let mut buffer = [0; 32];
  assert_eq!(
    service.pull(first_context as *mut c_void, &mut event, &mut buffer),
    AN_STATUS_REVOKED
  );
  access.0.lock().unwrap().insert(first_context, 1);
  assert_eq!(
    service.pull(first_context as *mut c_void, &mut event, &mut buffer),
    AN_OK
  );
  assert_eq!(event.sequence, 1);
}

#[test]
fn overflow_reports_exact_skipped_count() {
  let (service, access) = fixture();
  let context = bind(&service, &access, 1, context());
  for index in 0..(CHAT_MAX_RECORDS + 3) {
    let text = index.to_string();
    service.publish(b"s", b"c", b"a", text.as_bytes()).unwrap();
  }
  let mut buffer = [0; 32];
  let (status, event) = pull(&service, context, &mut buffer);
  assert_eq!(status, AN_OK);
  assert_eq!(event.skipped, 3);
  assert_eq!(event.sequence, 4);
}

#[test]
fn short_buffer_retries_without_advancing() {
  let (service, access) = fixture();
  let context = bind(&service, &access, 1, context());
  service.publish(b"source", b"channel", b"sender", b"long text").unwrap();
  let mut short = [0; 1];
  let (status, first) = pull(&service, context, &mut short);
  assert_eq!(status, andromeda_abi::AN_STATUS_BUFFER_TOO_SMALL);
  assert_eq!(first.buffer_len as usize, "sourcechannelsenderlong text".len());
  let mut buffer = [0; 64];
  let (status, second) = pull(&service, context, &mut buffer);
  assert_eq!(status, AN_OK);
  assert_eq!(second.sequence, first.sequence);
}

#[test]
fn malformed_utf8_and_oversize_are_rejected() {
  let (service, access) = fixture();
  bind(&service, &access, 1, context());
  assert_eq!(
    service.publish(&[0xff], b"c", b"s", b"t"),
    Err(AN_STATUS_INVALID_ARGUMENT)
  );
  let huge = vec![b'x'; CHAT_MAX_STRING_BYTES + 1];
  assert_eq!(
    service.publish(&huge, b"c", b"s", b"t"),
    Err(AN_STATUS_INVALID_ARGUMENT)
  );
  let oversized_invalid = [0xff; CHAT_MAX_STRING_BYTES + 1];
  assert_eq!(
    service.publish(&oversized_invalid, b"c", b"s", b"t"),
    Err(AN_STATUS_INVALID_ARGUMENT)
  );
}

#[test]
fn busy_publication_is_counted_without_partial_enqueue_or_sequence_advance() {
  let (service, _access) = fixture();
  let records = service.records.lock().unwrap();
  assert_eq!(service.publish(b"s", b"c", b"a", b"blocked"), Err(AN_STATUS_NOT_READY));
  assert_eq!(service.busy_publications(), 1);
  drop(records);

  assert_eq!(service.publish(b"s", b"c", b"a", b"first"), Ok(1));
  assert_eq!(service.busy_publications(), 1);
  assert_eq!(service.records.lock().unwrap().len(), 1);
}

#[test]
fn lifecycle_distinguishes_inactive_empty_and_revoked() {
  let (service, access) = fixture();
  let context = context();
  access.0.lock().unwrap().insert(context, 1);
  service.bind_session(1, context).unwrap();
  let mut event = AnChatEventV1::default();
  let mut buffer = [0; 16];
  let context = context as *mut c_void;
  assert_eq!(service.pull(context, &mut event, &mut buffer), AN_STATUS_NOT_READY);
  assert_eq!(service.activate_session(1), AN_OK);
  assert_eq!(service.pull(context, &mut event, &mut buffer), AN_STATUS_NOT_FOUND);
  service.close_session(1);
  assert_eq!(service.pull(context, &mut event, &mut buffer), AN_STATUS_REVOKED);
}

#[test]
fn route_revocation_allows_safe_context_reuse_after_quiescence() {
  let context = context();
  let access = Arc::new(Access(Mutex::new(HashMap::new())));
  access.0.lock().unwrap().insert(context, 1);
  let first = ChatService::new(Admission::new(), access.clone()).unwrap();
  first.bind_session(1, context).unwrap();
  first.activate_session(1);
  first.close_session(1);
  assert!(first.session_quiescent(1));

  access.0.lock().unwrap().insert(context, 2);
  let second = ChatService::new(Admission::new(), access.clone()).unwrap();
  second.bind_session(2, context).unwrap();
  assert_eq!(second.activate_session(2), AN_OK);
  let mut event = AnChatEventV1::default();
  let mut buffer = [0; 1];
  assert_eq!(
    second.pull(context as *mut c_void, &mut event, &mut buffer),
    AN_STATUS_NOT_FOUND
  );
}

#[test]
fn close_rejects_cached_access_and_unbinds_after_admission_quiescence() {
  let (service, access) = fixture();
  let context = context();
  access.0.lock().unwrap().insert(context, 1);
  service.bind_session(1, context).unwrap();
  service
    .interface_publication()
    .provider
    .resolve(context as *mut c_void)
    .unwrap();

  let session = service.sessions.lock().unwrap().get(&1).cloned().unwrap();
  let held = session.gate.admit().unwrap();
  service.close_session(1);
  assert!(!service.session_quiescent(1));
  assert!(matches!(
    service.interface_publication().provider.resolve(context as *mut c_void),
    Err(AN_STATUS_REVOKED)
  ));
  drop(held);
  assert!(service.session_quiescent(1));

  access.0.lock().unwrap().insert(context, 2);
  let replacement = ChatService::new(Admission::new(), access.clone()).unwrap();
  replacement.bind_session(2, context).unwrap();
}

#[test]
fn wrong_thread_and_version_negatives_are_rejected() {
  let (service, access) = fixture();
  let context = bind(&service, &access, 1, context());
  service.publish(b"s", b"c", b"a", b"t").unwrap();
  let worker = {
    let service = service.clone();
    let context = context as usize;
    thread::spawn(move || {
      let mut event = AnChatEventV1::default();
      let mut buffer = [0; 16];
      service.pull(context as *mut c_void, &mut event, &mut buffer)
    })
  };
  assert_eq!(worker.join().unwrap(), AN_STATUS_REVOKED);
  let publication = service.interface_publication();
  assert_eq!(publication.namespace, CHAT_NAMESPACE);
  assert_eq!(publication.major, CHAT_ABI_MAJOR);
  let table = publication.provider.resolve(context).unwrap();
  assert_eq!(table.header().major, CHAT_ABI_MAJOR);
  assert!(table.header().minor >= CHAT_ABI_MINOR);
}

#[test]
fn ffi_rejects_short_output_and_bad_buffer() {
  let (service, access) = fixture();
  let context = bind(&service, &access, 1, context());
  ffi::bind(context as usize, service).unwrap();
  let table = &ffi::TABLE;
  let mut event = AnChatEventV1::default();
  let status = unsafe { (table.pull.unwrap())(context, &mut event, 1, std::ptr::null_mut(), 0) };
  assert_eq!(status, andromeda_abi::AN_STATUS_BUFFER_TOO_SMALL);
  let status = unsafe {
    (table.pull.unwrap())(
      context,
      &mut event,
      std::mem::size_of::<AnChatEventV1>() as u32,
      std::ptr::null_mut(),
      1
    )
  };
  assert_eq!(status, AN_STATUS_INVALID_ARGUMENT);
  let status = unsafe {
    (table.pull.unwrap())(
      context,
      &mut event,
      std::mem::size_of::<AnChatEventV1>() as u32,
      std::ptr::null_mut(),
      0
    )
  };
  assert_eq!(status, AN_STATUS_NOT_FOUND);
}

#[test]
fn ffi_writes_initialized_event_and_exact_payload() {
  let (service, access) = fixture();
  let context = bind(&service, &access, 1, context());
  service.publish(b"source", b"channel", b"sender", b"text").unwrap();

  let mut event = MaybeUninit::<AnChatEventV1>::uninit();
  let payload_len = "sourcechannelsendertext".len();
  let mut buffer = vec![0; payload_len];
  let status = unsafe {
    (ffi::TABLE.pull.unwrap())(
      context,
      event.as_mut_ptr(),
      std::mem::size_of::<AnChatEventV1>() as u32,
      buffer.as_mut_ptr(),
      buffer.len() as u32
    )
  };
  assert_eq!(status, AN_OK);
  let event = unsafe { event.assume_init() };
  assert_eq!(event.buffer_len as usize, payload_len);
  assert_eq!(&buffer[..], b"sourcechannelsendertext");
  assert_eq!(event.sequence, 1);
}

#[test]
fn ffi_rejects_overlapping_output_and_buffer_without_advancing_cursor() {
  let (service, access) = fixture();
  let context = bind(&service, &access, 1, context());
  service.publish(b"s", b"c", b"a", b"first").unwrap();

  let mut overlapping = MaybeUninit::<AnChatEventV1>::uninit();
  let status = unsafe {
    (ffi::TABLE.pull.unwrap())(
      context,
      overlapping.as_mut_ptr(),
      std::mem::size_of::<AnChatEventV1>() as u32,
      overlapping.as_mut_ptr().cast(),
      1
    )
  };
  assert_eq!(status, AN_STATUS_INVALID_ARGUMENT);

  let mut event = MaybeUninit::<AnChatEventV1>::uninit();
  let mut buffer = [0; 32];
  let status = unsafe {
    (ffi::TABLE.pull.unwrap())(
      context,
      event.as_mut_ptr(),
      std::mem::size_of::<AnChatEventV1>() as u32,
      buffer.as_mut_ptr(),
      buffer.len() as u32
    )
  };
  assert_eq!(status, AN_OK);
  assert_eq!(unsafe { event.assume_init() }.sequence, 1);
}

#[test]
fn ffi_short_retry_can_observe_overwrite_and_exact_loss() {
  let (service, access) = fixture();
  let context = bind(&service, &access, 1, context());
  service.publish(b"source", b"channel", b"sender", b"first").unwrap();

  let mut short_event = MaybeUninit::<AnChatEventV1>::uninit();
  let short_status = unsafe {
    (ffi::TABLE.pull.unwrap())(
      context,
      short_event.as_mut_ptr(),
      std::mem::size_of::<AnChatEventV1>() as u32,
      ptr::null_mut(),
      0
    )
  };
  assert_eq!(short_status, andromeda_abi::AN_STATUS_BUFFER_TOO_SMALL);
  let short_event = unsafe { short_event.assume_init() };
  assert_eq!(short_event.sequence, 1);
  assert_eq!(short_event.skipped, 0);

  for _ in 0..CHAT_MAX_RECORDS {
    service.publish(b"source", b"channel", b"sender", b"next").unwrap();
  }

  let mut retry_event = MaybeUninit::<AnChatEventV1>::uninit();
  let mut buffer = vec![0; short_event.buffer_len as usize];
  let retry_status = unsafe {
    (ffi::TABLE.pull.unwrap())(
      context,
      retry_event.as_mut_ptr(),
      std::mem::size_of::<AnChatEventV1>() as u32,
      buffer.as_mut_ptr(),
      buffer.len() as u32
    )
  };
  assert_eq!(retry_status, AN_OK);
  let retry_event = unsafe { retry_event.assume_init() };
  assert_eq!(retry_event.sequence, 2);
  assert_eq!(retry_event.skipped, 1);
  assert_eq!(
    &buffer[retry_event.text_offset as usize..][..retry_event.text_len as usize],
    b"next"
  );
}
