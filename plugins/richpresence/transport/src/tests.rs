use super::*;
use std::collections::VecDeque;
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering as AtomicOrdering};
use std::sync::mpsc;

fn send_json(stream: &mut TcpStream, value: Value) {
  let bytes = serde_json::to_vec(&value).unwrap();
  write_frame(stream, OP_FRAME, &bytes, HARD_MAX_PAYLOAD_BYTES).unwrap();
}

fn receive_json(stream: &mut TcpStream) -> Value {
  let (opcode, bytes) = read_frame(stream, HARD_MAX_PAYLOAD_BYTES).unwrap();
  assert_eq!(opcode, OP_FRAME);
  serde_json::from_slice(&bytes).unwrap()
}

struct ScriptedStream {
  writes: Vec<u8>,
  reads: VecDeque<u8>,
  handshake_failure: bool,
  send_failure: bool,
  handshake_done: bool,
  held_response: Option<Vec<u8>>,
  ack_release: Option<Arc<(Mutex<bool>, Condvar)>>
}

impl ScriptedStream {
  fn new(handshake_failure: bool, send_failure: bool, ack_release: Option<Arc<(Mutex<bool>, Condvar)>>) -> Self {
    Self {
      writes: Vec::new(),
      reads: VecDeque::new(),
      handshake_failure,
      send_failure,
      handshake_done: false,
      held_response: None,
      ack_release
    }
  }

  fn queue_frame(&mut self, opcode: u32, payload: Value) {
    let mut frame = Vec::new();
    let bytes = serde_json::to_vec(&payload).unwrap();
    write_frame(&mut frame, opcode, &bytes, HARD_MAX_PAYLOAD_BYTES).unwrap();
    self.reads.extend(frame);
  }

  fn process_frames(&mut self) {
    loop {
      if self.writes.len() < 8 {
        return;
      }
      let opcode = u32::from_le_bytes(self.writes[..4].try_into().unwrap());
      let length = u32::from_le_bytes(self.writes[4..8].try_into().unwrap()) as usize;
      if self.writes.len() < 8 + length {
        return;
      }
      let frame = self.writes.drain(..8 + length).collect::<Vec<_>>();
      let payload = &frame[8..];
      let value: Value = serde_json::from_slice(payload).unwrap();
      match opcode {
        OP_HANDSHAKE => {
          self.handshake_done = true;
          if self.handshake_failure {
            self.queue_frame(OP_FRAME, json!({"evt": "ERROR", "data": {}}));
          } else {
            self.queue_frame(OP_FRAME, json!({"evt": "READY", "data": {}, "nonce": Value::Null}));
          }
        }
        OP_FRAME => {
          let response = json!({
            "evt": Value::Null,
            "data": {},
            "nonce": value["nonce"].as_str().unwrap()
          });
          let mut frame = Vec::new();
          let bytes = serde_json::to_vec(&response).unwrap();
          write_frame(&mut frame, OP_FRAME, &bytes, HARD_MAX_PAYLOAD_BYTES).unwrap();
          if self.ack_release.is_some() {
            self.held_response = Some(frame);
          } else {
            self.reads.extend(frame);
          }
        }
        _ => panic!("script received unexpected opcode {opcode}")
      }
    }
  }
}

impl Read for ScriptedStream {
  fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
    if self.reads.is_empty() {
      if let Some(release) = &self.ack_release {
        let (released, wake) = &**release;
        let mut released = released.lock().unwrap();
        while !*released {
          released = wake.wait(released).unwrap();
        }
        if let Some(frame) = self.held_response.take() {
          self.reads.extend(frame);
        }
      }
    }
    if self.reads.is_empty() {
      return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "scripted stream is empty"));
    }
    let count = output.len().min(self.reads.len());
    for byte in &mut output[..count] {
      *byte = self.reads.pop_front().unwrap();
    }
    Ok(count)
  }
}

impl Write for ScriptedStream {
  fn write(&mut self, input: &[u8]) -> io::Result<usize> {
    if input.len() < 8 {
      return Err(io::Error::new(
        io::ErrorKind::InvalidData,
        "scripted parser requires a complete frame"
      ));
    }
    let length = u32::from_le_bytes(input[4..8].try_into().unwrap()) as usize;
    if input.len() != 8 + length {
      return Err(io::Error::new(
        io::ErrorKind::InvalidData,
        "scripted parser rejects split frames"
      ));
    }
    if self.send_failure &&
      self.handshake_done &&
      input.len() >= 4 &&
      u32::from_le_bytes(input[..4].try_into().unwrap()) == OP_FRAME
    {
      return Err(io::Error::new(io::ErrorKind::BrokenPipe, "scripted send failure"));
    }
    self.writes.extend_from_slice(input);
    self.process_frames();
    Ok(input.len())
  }

  fn flush(&mut self) -> io::Result<()> {
    Ok(())
  }
}

struct PartialWriter {
  bytes: Vec<u8>,
  maximum_write: usize
}

impl Write for PartialWriter {
  fn write(&mut self, input: &[u8]) -> io::Result<usize> {
    let count = input.len().min(self.maximum_write);
    self.bytes.extend_from_slice(&input[..count]);
    Ok(count)
  }

  fn flush(&mut self) -> io::Result<()> {
    Ok(())
  }
}

fn old_split_writer(stream: &mut dyn Write, opcode: u32, payload: &[u8]) -> io::Result<()> {
  let mut header = [0_u8; 8];
  header[..4].copy_from_slice(&opcode.to_le_bytes());
  header[4..].copy_from_slice(&(payload.len() as u32).to_le_bytes());
  stream.write_all(&header)?;
  stream.write_all(payload)
}

fn wait_for_snapshot(client: &DiscordIpc, predicate: impl Fn(TransportSnapshot) -> bool) -> TransportSnapshot {
  let deadline = Instant::now() + Duration::from_secs(1);
  loop {
    let snapshot = client.status_snapshot();
    if predicate(snapshot) {
      return snapshot;
    }
    assert!(
      Instant::now() < deadline,
      "transport snapshot did not reach expected state: {snapshot:?}"
    );
    thread::yield_now();
  }
}

fn retry_busy<T>(mut callback: impl FnMut() -> Result<T, TransportError>) -> Result<T, TransportError> {
  let deadline = Instant::now() + Duration::from_secs(1);
  loop {
    match callback() {
      Err(TransportError::Lifecycle("presence state is busy")) if Instant::now() < deadline => {
        thread::yield_now();
      }
      result => return result
    }
  }
}

fn send_response(stream: &mut TcpStream, request: &Value) {
  let nonce = request["nonce"].as_str().unwrap().to_owned();
  send_json(stream, json!({"evt": Value::Null, "data": {}, "nonce": nonce}));
}

fn serve_handshake(stream: &mut TcpStream, ping: bool, client_id: &str) {
  let (opcode, bytes) = read_frame(stream, HARD_MAX_PAYLOAD_BYTES).unwrap();
  assert_eq!(opcode, OP_HANDSHAKE);
  let handshake: Value = serde_json::from_slice(&bytes).unwrap();
  assert_eq!(handshake["v"], 1);
  assert_eq!(handshake["client_id"], client_id);
  if ping {
    write_frame(stream, OP_PING, b"probe", HARD_MAX_PAYLOAD_BYTES).unwrap();
    let (opcode, body) = read_frame(stream, HARD_MAX_PAYLOAD_BYTES).unwrap();
    assert_eq!(opcode, OP_PONG);
    assert_eq!(body, b"probe");
  }
  send_json(stream, json!({"evt": "READY", "data": {}, "nonce": Value::Null}));
}

#[test]
fn framing_is_little_endian_and_bounded() {
  let mut bytes = Vec::new();
  write_frame(&mut bytes, 7, b"{}", 64).unwrap();
  assert_eq!(&bytes[..8], &[7, 0, 0, 0, 2, 0, 0, 0]);
  assert_eq!(read_frame(&mut bytes.as_slice(), 64).unwrap(), (7, b"{}".to_vec()));
  assert!(matches!(
    read_frame(&mut [1, 0, 0, 0, 0, 0, 1, 0].as_slice(), 64),
    Err(TransportError::PayloadTooLarge { .. })
  ));
  assert!(matches!(
    write_frame(
      &mut Vec::new(),
      1,
      &vec![0; HARD_MAX_PAYLOAD_BYTES + 1],
      HARD_MAX_PAYLOAD_BYTES
    ),
    Err(TransportError::PayloadTooLarge { .. })
  ));
}

#[test]
fn contiguous_frame_is_required_by_one_shot_parser_and_split_writer_fails() {
  let payload = br#"{}"#;
  let mut parser = ScriptedStream::new(false, false, None);
  assert!(old_split_writer(&mut parser, OP_FRAME, payload).is_err());

  let mut encoded = Vec::new();
  write_frame(&mut encoded, OP_FRAME, payload, HARD_MAX_PAYLOAD_BYTES).unwrap();
  assert_eq!(
    read_frame(&mut encoded.as_slice(), HARD_MAX_PAYLOAD_BYTES).unwrap(),
    (OP_FRAME, payload.to_vec())
  );
}

#[test]
fn public_frame_writer_retains_partial_writes_for_large_valid_payloads() {
  let payload = vec![0xA5; HARD_MAX_PAYLOAD_BYTES];
  let mut stream = PartialWriter {
    bytes: Vec::new(),
    maximum_write: 7
  };
  write_frame(&mut stream, OP_FRAME, &payload, HARD_MAX_PAYLOAD_BYTES).unwrap();
  assert_eq!(
    read_frame(&mut stream.bytes.as_slice(), HARD_MAX_PAYLOAD_BYTES).unwrap(),
    (OP_FRAME, payload)
  );
}

#[cfg(windows)]
#[test]
fn pending_io_storage_owns_operation_buffer_and_handle_lease() {
  let handle = Arc::new(WindowsHandle {
    raw: std::ptr::null_mut()
  });
  let operation = PendingIo::new(handle.clone(), std::ptr::null_mut(), vec![1, 2, 3]);
  let operation_address = (&operation.overlapped as *const Overlapped) as usize;
  let buffer_address = operation.buffer.as_ptr() as usize;
  assert_ne!(operation_address, 0);
  assert_ne!(buffer_address, 0);
  assert_eq!(operation.handle.raw, handle.raw);
  assert_eq!(operation.buffer, vec![1, 2, 3]);
  drop(operation);
}

#[test]
fn application_id_is_explicit_and_party_debug_redacts_id() {
  assert!(TransportConfig::default().validate().is_err());
  assert!(!is_valid_application_id("andromeda"));
  assert!(is_valid_application_id("100000000000000001"));
  let party = Party::new("party-secret-id", 3, 8);
  let debug = format!("{party:?}");
  assert!(!debug.contains("party-secret-id"));
  assert!(debug.contains("<redacted>"));
  assert!(
    Activity::new("invalid")
      .party(Party::new("id", 9, 8))
      .validate()
      .is_err()
  );
  assert!(Activity::new("😀".repeat(64)).validate().is_ok());
  assert!(Activity::new("😀".repeat(65)).validate().is_err());
}

#[test]
fn stale_source_and_sequence_cannot_republish() {
  let lease = LeaseState::new();
  let queue = Queue::new();
  assert_eq!(
    lease.heartbeat("source-a".to_owned(), 1).unwrap(),
    EnqueueStatus::Queued
  );
  assert!(matches!(
    lease.publish(
      &queue,
      "source-a".to_owned(),
      1,
      b"sample".to_vec(),
      Instant::now() + Duration::from_secs(1)
    ),
    Ok(EnqueueStatus::Queued)
  ));
  assert_eq!(lease.heartbeat("source-a".to_owned(), 1).unwrap(), EnqueueStatus::Stale);
  assert!(matches!(
    lease.publish(
      &queue,
      "source-a".to_owned(),
      1,
      b"old".to_vec(),
      Instant::now() + Duration::from_secs(1)
    ),
    Ok(EnqueueStatus::Stale) | Err(TransportError::Lifecycle("no current activity can be retained"))
  ));
  assert!(matches!(
    lease.heartbeat("source-b".to_owned(), 1),
    Err(TransportError::Lifecycle(_))
  ));
  assert!(matches!(
    lease.publish(
      &queue,
      "source-a".to_owned(),
      2,
      b"old-source".to_vec(),
      Instant::now() + Duration::from_secs(1)
    ),
    Err(TransportError::Lifecycle(_))
  ));
}

#[test]
fn generation_token_cannot_cross_transport_instances() {
  let first = LeaseState::new();
  let first_queue = Queue::new();
  first.heartbeat("cross-source".to_owned(), 1).unwrap();
  first
    .publish(
      &first_queue,
      "cross-source".to_owned(),
      1,
      b"first".to_vec(),
      Instant::now() + Duration::from_secs(2)
    )
    .unwrap();
  let first_command = first_queue.take(None, false).unwrap();
  first.acknowledge_set(&first_command);
  let old_token = first.current_activity_generation().unwrap();

  let second = LeaseState::new();
  let second_queue = Queue::new();
  second.heartbeat("cross-source".to_owned(), 1).unwrap();
  second
    .publish(
      &second_queue,
      "cross-source".to_owned(),
      1,
      b"second".to_vec(),
      Instant::now() + Duration::from_secs(2)
    )
    .unwrap();
  let second_command = second_queue.take(None, false).unwrap();
  second.acknowledge_set(&second_command);
  assert_ne!(old_token, second.current_activity_generation().unwrap());
  assert!(matches!(
    second.retain_existing(
      "cross-source".to_owned(),
      1,
      old_token,
      Instant::now(),
      Instant::now(),
      Duration::from_secs(2)
    ),
    Err(TransportError::Lifecycle(
      "hold observation does not match current activity"
    ))
  ));
}

#[test]
fn clear_revokes_admitted_set_against_late_ack() {
  let lease = LeaseState::new();
  let queue = Queue::new();
  lease.heartbeat("late-ack-source".to_owned(), 1).unwrap();
  lease
    .publish(
      &queue,
      "late-ack-source".to_owned(),
      1,
      b"late".to_vec(),
      Instant::now() + Duration::from_secs(2)
    )
    .unwrap();
  let command = queue.take(None, false).unwrap();
  lease.acknowledge_set(&command);
  let generation = command_generation(&command);
  assert!(lease.admit_set(&command, Instant::now()));
  lease.clear();
  assert!(!lease.admission_is_valid(generation, Instant::now()));
  lease.acknowledge_set(&command);
  lease.finish_set(generation);
  assert!(lease.current_activity_generation().is_none());
  assert!(matches!(
    lease.retain_existing(
      "late-ack-source".to_owned(),
      2,
      generation,
      Instant::now(),
      Instant::now(),
      Duration::from_secs(2)
    ),
    Err(TransportError::Lifecycle("no current activity can be retained"))
  ));
}

#[test]
fn retain_requires_acked_current_generation_and_fresh_advancing_observations() {
  let lease = LeaseState::new();
  let queue = Queue::new();
  assert_eq!(
    lease.heartbeat("hold-source".to_owned(), 1).unwrap(),
    EnqueueStatus::Queued
  );
  assert!(matches!(
    lease.publish(
      &queue,
      "hold-source".to_owned(),
      1,
      b"activity".to_vec(),
      Instant::now() + Duration::from_secs(2)
    ),
    Ok(EnqueueStatus::Queued)
  ));
  let generation = lease.snapshot.lock().unwrap().generation;
  let pending = queue.take(None, false).expect("published SET should be queued");
  lease.acknowledge_set(&pending);
  assert!(lease.admit_set(&pending, Instant::now()));
  assert!(matches!(
    lease.retain_existing(
      "hold-source".to_owned(),
      9,
      generation,
      Instant::now(),
      Instant::now(),
      Duration::from_secs(2)
    ),
    Err(TransportError::Lifecycle("SET dispatch is in flight"))
  ));
  lease.finish_set(generation);

  let received_at = Instant::now();
  assert_eq!(
    lease
      .retain_existing(
        "hold-source".to_owned(),
        10,
        generation,
        received_at,
        Instant::now(),
        Duration::from_secs(2)
      )
      .unwrap(),
    EnqueueStatus::Queued
  );
  lease.acknowledge_set(&pending);
  assert!(lease.current_command(Instant::now()).is_none());
  assert_eq!(
    lease
      .retain_existing(
        "hold-source".to_owned(),
        10,
        generation,
        received_at,
        Instant::now(),
        Duration::from_secs(2)
      )
      .unwrap(),
    EnqueueStatus::Stale
  );
  assert!(matches!(
    lease.retain_existing(
      "wrong-source".to_owned(),
      11,
      generation,
      Instant::now(),
      Instant::now(),
      Duration::from_secs(2)
    ),
    Err(TransportError::Lifecycle(
      "hold observation does not match current activity"
    ))
  ));
  assert!(matches!(
    lease.retain_existing(
      "hold-source".to_owned(),
      11,
      ActivityGeneration {
        instance: generation.instance,
        generation: generation.generation.saturating_add(1)
      },
      Instant::now(),
      Instant::now(),
      Duration::from_secs(2)
    ),
    Err(TransportError::Lifecycle(
      "hold observation does not match current activity"
    ))
  ));
  assert!(matches!(
    lease.retain_existing(
      "hold-source".to_owned(),
      11,
      generation,
      Instant::now() + Duration::from_secs(1),
      Instant::now(),
      Duration::from_secs(2)
    ),
    Err(TransportError::Lifecycle("hold observation receipt is in the future"))
  ));
  assert_eq!(
    lease
      .retain_existing(
        "hold-source".to_owned(),
        11,
        generation,
        Instant::now() - Duration::from_secs(2),
        Instant::now(),
        Duration::from_secs(2)
      )
      .unwrap(),
    EnqueueStatus::Stale
  );

  {
    let mut snapshot = lease.snapshot.lock().unwrap();
    snapshot.held = false;
    snapshot.deadline = Some(Instant::now() - Duration::from_millis(1));
  }
  assert_eq!(
    lease
      .retain_existing(
        "hold-source".to_owned(),
        13,
        generation,
        Instant::now(),
        Instant::now(),
        Duration::from_secs(2)
      )
      .unwrap(),
    EnqueueStatus::Stale
  );

  lease.clear();
  queue.request_clear();
  assert!(queue.clear_requested());
  assert!(matches!(
    lease.retain_existing(
      "hold-source".to_owned(),
      12,
      generation,
      Instant::now(),
      Instant::now(),
      Duration::from_secs(2)
    ),
    Err(TransportError::Lifecycle("no current activity can be retained"))
  ));
}

#[test]
fn timely_accepted_publishes_do_not_increment_lease_expiry_count() {
  let lease = LeaseState::new();
  let queue = Queue::new();
  let status = TransportStatus::new();
  for sequence in 1..=4 {
    thread::sleep(Duration::from_millis(30));
    assert_eq!(
      lease.heartbeat("timely-source".to_owned(), sequence).unwrap(),
      EnqueueStatus::Queued
    );
    assert!(matches!(
      lease.publish(
        &queue,
        "timely-source".to_owned(),
        sequence,
        vec![sequence as u8],
        Instant::now() + Duration::from_millis(100)
      ),
      Ok(EnqueueStatus::Queued | EnqueueStatus::Replaced)
    ));
    let pending = Command::Set {
      source: "timely-source".to_owned(),
      sequence,
      generation: lease.snapshot.lock().unwrap().generation,
      payload: vec![sequence as u8]
    };
    assert!(matches!(
      refresh_pending(Some(pending), &lease, &status),
      Some(Command::Set { .. })
    ));
    assert_eq!(status.snapshot().lease_expiry_count, 0);
  }
}

#[test]
fn callback_reports_busy_then_later_retry_recovers() {
  let lease = Arc::new(LeaseState::new());
  let queue = Queue::new();
  let held = lease.snapshot.lock().unwrap();
  let lease_for_thread = Arc::clone(&lease);
  let (result_tx, result_rx) = mpsc::channel();
  let callback = thread::spawn(move || {
    result_tx
      .send(lease_for_thread.heartbeat("contended-source".to_owned(), 1))
      .unwrap();
  });
  assert_eq!(
    result_rx
      .recv_timeout(Duration::from_millis(100))
      .unwrap()
      .unwrap_err()
      .to_string(),
    "invalid presence lifecycle: presence state is busy"
  );
  drop(held);
  callback.join().unwrap();
  assert_eq!(
    lease.heartbeat("contended-source".to_owned(), 1).unwrap(),
    EnqueueStatus::Queued
  );
  assert!(
    lease
      .publish(
        &queue,
        "contended-source".to_owned(),
        1,
        b"sample".to_vec(),
        Instant::now() + Duration::from_secs(1)
      )
      .is_ok()
  );
}

#[test]
fn clear_and_stop_return_while_lease_mutex_is_held() {
  let mut client = DiscordIpc::with_connector(TransportConfig::new("100000000000000019"), || {
    Err(io::Error::new(io::ErrorKind::ConnectionRefused, "offline"))
  })
  .unwrap();
  fn assert_send_sync<T: Send + Sync>() {}
  assert_send_sync::<RevocationHandle>();
  let handle = client.revocation_handle();
  let held = client.lease.snapshot.lock().unwrap();

  let clear_started = Instant::now();
  assert!(matches!(
    client.clear(),
    Ok(EnqueueStatus::Queued | EnqueueStatus::Replaced | EnqueueStatus::Busy)
  ));
  assert!(clear_started.elapsed() < Duration::from_millis(100));
  assert!(matches!(
    handle.clear(),
    Ok(EnqueueStatus::Queued | EnqueueStatus::Replaced | EnqueueStatus::Busy)
  ));

  let stop_started = Instant::now();
  assert!(client.stop());
  assert!(stop_started.elapsed() < Duration::from_millis(100));
  drop(held);
  client.wait_stopped();
}

#[test]
fn clear_during_locked_publication_keeps_clear_obligation() {
  let lease = Arc::new(LeaseState::new());
  let queue = Arc::new(Queue::new());
  let (entered_tx, entered_rx) = mpsc::channel();
  let (release_tx, release_rx) = mpsc::channel();
  *lease.publish_commit_pause.lock().unwrap() = Some((entered_tx, release_rx));
  lease.heartbeat("racing-source".to_owned(), 1).unwrap();
  let writer_lease = Arc::clone(&lease);
  let writer_queue = Arc::clone(&queue);
  let writer = thread::spawn(move || {
    writer_lease.publish(
      &writer_queue,
      "racing-source".to_owned(),
      1,
      b"pending".to_vec(),
      Instant::now() + Duration::from_secs(2)
    )
  });
  entered_rx.recv_timeout(Duration::from_secs(2)).unwrap();
  lease.clear();
  queue.request_clear();
  assert!(queue.clear_requested());
  release_tx.send(()).unwrap();
  assert!(matches!(writer.join().unwrap(), Ok(EnqueueStatus::Stale)));
  assert!(queue.clear_requested(), "the older publication canceled a newer clear");
  assert!(lease.current_activity_generation().is_none());
  assert!(matches!(
    queue.take(Some(Duration::from_millis(50)), true),
    Some(Command::Clear)
  ));
}

#[test]
fn worker_exit_and_detected_loss_revoke_held_token() {
  let lease = Arc::new(LeaseState::new());
  let queue = Arc::new(Queue::new());
  lease.heartbeat("exit-source".to_owned(), 1).unwrap();
  lease
    .publish(
      &queue,
      "exit-source".to_owned(),
      1,
      b"accepted".to_vec(),
      Instant::now() + Duration::from_secs(2)
    )
    .unwrap();
  let generation = lease.snapshot.lock().unwrap().generation;
  let command = queue.take(Some(Duration::from_millis(50)), false).unwrap();
  lease.acknowledge_set(&command);
  assert_eq!(lease.current_activity_generation(), Some(generation));
  lease
    .retain_existing(
      "exit-source".to_owned(),
      2,
      generation,
      Instant::now(),
      Instant::now(),
      Duration::from_secs(2)
    )
    .unwrap();
  lease.connection_lost();
  assert!(lease.current_activity_generation().is_none());
  assert!(
    lease
      .retain_existing(
        "exit-source".to_owned(),
        3,
        generation,
        Instant::now(),
        Instant::now(),
        Duration::from_secs(2)
      )
      .is_err()
  );
  drop(WorkerExitGuard {
    queue: Arc::clone(&queue),
    lease: Arc::clone(&lease)
  });
  assert!(queue.is_stopped());
  assert!(
    lease
      .retain_existing(
        "exit-source".to_owned(),
        4,
        generation,
        Instant::now(),
        Instant::now(),
        Duration::from_secs(2)
      )
      .is_err()
  );
}

#[test]
fn newer_clear_request_survives_older_clear_ack() {
  let queue = Queue::new();
  queue.request_clear();
  let older = queue.clear_state.load(AtomicOrdering::Acquire);
  queue.request_clear();
  queue.acknowledge_clear(older);
  assert!(queue.clear_requested());
}

#[test]
fn outstanding_clear_precedes_a_new_ready_publication() {
  let lease = LeaseState::new();
  let queue = Queue::new();
  let status = TransportStatus::new();
  queue.request_clear();
  lease.heartbeat("recover-source".to_owned(), 1).unwrap();
  lease
    .publish(
      &queue,
      "recover-source".to_owned(),
      1,
      b"fresh".to_vec(),
      Instant::now() + Duration::from_secs(2)
    )
    .unwrap();
  let refreshed = refresh_pending(Some(Command::Clear), &lease, &status).unwrap();
  assert!(matches!(refreshed, Command::Set { .. }));
  assert!(matches!(prioritize_clear(refreshed, &queue), Command::Clear));
  let previous = queue.clear_state.load(AtomicOrdering::Acquire);
  queue.acknowledge_clear(previous);
  assert!(!queue.clear_requested());
  assert!(matches!(
    lease.current_command(Instant::now()),
    Some(Command::Set { .. })
  ));
}

#[test]
fn queue_timeout_is_absolute_across_repeated_wakes() {
  let queue = Arc::new(Queue::new());
  let worker_queue = Arc::clone(&queue);
  let (began_tx, began_rx) = mpsc::channel();
  let worker = thread::spawn(move || {
    began_tx.send(()).unwrap();
    let started = Instant::now();
    assert!(worker_queue.take(Some(Duration::from_millis(40)), true).is_none());
    started.elapsed()
  });
  began_rx.recv().unwrap();
  for _ in 0..60 {
    thread::sleep(Duration::from_millis(2));
    queue.notify();
  }
  let elapsed = worker.join().unwrap();
  assert!(
    elapsed < Duration::from_millis(100),
    "timeout was reset by wake notifications: {elapsed:?}"
  );
}

#[test]
fn clear_request_survives_busy_queue_slot() {
  let queue = Queue::new();
  let slot_guard = queue.slot.lock().unwrap();
  assert!(matches!(queue.try_replace(Command::Clear), EnqueueStatus::Busy));
  queue.request_clear();
  assert!(queue.clear_requested());
  drop(slot_guard);
  assert!(queue.clear_requested());
}

#[test]
fn clear_check_to_park_interleaving_is_bounded() {
  let queue = Arc::new(Queue::new());
  let worker_queue = Arc::clone(&queue);
  let (park_check_tx, park_check_rx) = mpsc::channel();
  let worker = thread::spawn(move || {
    park_check_tx.send(()).unwrap();
    let started = Instant::now();
    assert!(matches!(worker_queue.take(None, true), Some(Command::Clear)));
    started.elapsed()
  });
  park_check_rx.recv().unwrap();
  queue.request_clear();
  let elapsed = worker.join().unwrap();
  assert!(
    elapsed < Duration::from_millis(100),
    "clear wake was not bounded: {elapsed:?}"
  );
}

#[test]
fn unavailable_discord_keeps_reconnect_backoff_with_durable_clear() {
  let attempts = Arc::new(AtomicUsize::new(0));
  let connector_attempts = Arc::clone(&attempts);
  let mut config = TransportConfig::new("100000000000000012");
  config.reconnect_initial = Duration::from_millis(25);
  config.reconnect_max = Duration::from_millis(75);
  let mut client = DiscordIpc::with_connector(config, move || {
    connector_attempts.fetch_add(1, AtomicOrdering::Relaxed);
    Err(io::Error::new(io::ErrorKind::ConnectionRefused, "Discord unavailable"))
  })
  .unwrap();
  client.clear().unwrap();
  thread::sleep(Duration::from_millis(180));
  client.wait_stopped();
  let attempts = attempts.load(AtomicOrdering::Relaxed);
  assert!(attempts > 0);
  assert!(attempts <= 8, "durable clear caused reconnect hot loop: {attempts}");
}

#[cfg(unix)]
#[test]
fn unix_exchange_deadline_rejects_slow_drip_frames() {
  use std::os::unix::net::UnixListener;

  let socket_path = std::env::temp_dir().join(format!("andromeda-richpresence-{}", std::process::id()));
  let _ = std::fs::remove_file(&socket_path);
  let listener = UnixListener::bind(&socket_path).unwrap();
  let server_path = socket_path.clone();
  let server = thread::spawn(move || {
    let (mut stream, _) = listener.accept().unwrap();
    let payload = br#"{"evt":null,"data":{},"nonce":"n"}"#;
    let mut frame = Vec::with_capacity(8 + payload.len());
    frame.extend_from_slice(&OP_FRAME.to_le_bytes());
    frame.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    frame.extend_from_slice(payload);
    for byte in frame {
      if stream.write_all(&[byte]).is_err() {
        break;
      }
      thread::sleep(Duration::from_millis(4));
    }
  });
  let mut stream = std::os::unix::net::UnixStream::connect(&socket_path).unwrap();
  stream.set_read_timeout(Some(Duration::from_secs(1))).unwrap();
  stream.set_write_timeout(Some(Duration::from_secs(1))).unwrap();
  let started = Instant::now();
  let result = read_response(&mut stream, HARD_MAX_PAYLOAD_BYTES, started + Duration::from_millis(30));
  assert!(result.is_err());
  assert!(started.elapsed() < Duration::from_millis(150));
  drop(stream);
  server.join().unwrap();
  let _ = std::fs::remove_file(server_path);
}

#[test]
fn exchange_deadline_covers_repeated_ping_frames() {
  let listener = TcpListener::bind("127.0.0.1:0").unwrap();
  let address = listener.local_addr().unwrap();
  let (count_tx, count_rx) = mpsc::channel();
  let server = thread::spawn(move || {
    let (mut stream, _) = listener.accept().unwrap();
    let (_opcode, handshake) = read_frame(&mut stream, HARD_MAX_PAYLOAD_BYTES).unwrap();
    let _: Value = serde_json::from_slice(&handshake).unwrap();
    let mut pongs = 0u32;
    for index in 0..32u8 {
      if write_frame(&mut stream, OP_PING, &[index], HARD_MAX_PAYLOAD_BYTES).is_err() {
        break;
      }
      match read_frame(&mut stream, HARD_MAX_PAYLOAD_BYTES) {
        Ok((opcode, body)) if opcode == OP_PONG && body == [index] => pongs += 1,
        _ => break
      }
      thread::sleep(Duration::from_millis(3));
    }
    count_tx.send(pongs).unwrap();
  });
  let mut config = TransportConfig::new("100000000000000010");
  config.io_timeout = Duration::from_millis(35);
  config.reconnect_initial = Duration::from_millis(5);
  config.reconnect_max = Duration::from_millis(10);
  let mut client = DiscordIpc::with_connector(config, move || {
    TcpStream::connect(address).and_then(|stream| {
      stream.set_read_timeout(Some(Duration::from_secs(1)))?;
      stream.set_write_timeout(Some(Duration::from_secs(1)))?;
      Ok(Box::new(stream) as Box<dyn IpcStream>)
    })
  })
  .unwrap();
  client.heartbeat("deadline-source", 1).unwrap();
  client
    .publish(PresenceSample::new("deadline-source", 1, Activity::new("deadline")))
    .unwrap();
  let pongs = count_rx.recv_timeout(Duration::from_secs(2)).unwrap();
  assert!(pongs < 32, "exchange deadline was not absolute across PINGs: {pongs}");
  client.wait_stopped();
  server.join().unwrap();
}

#[test]
fn stop_during_handshake_sends_clear_not_pending_activity() {
  let listener = TcpListener::bind("127.0.0.1:0").unwrap();
  let address = listener.local_addr().unwrap();
  let (handshake_tx, handshake_rx) = mpsc::channel();
  let (release_tx, release_rx) = mpsc::channel();
  let (done_tx, done_rx) = mpsc::channel();
  let server = thread::spawn(move || {
    let (mut stream, _) = listener.accept().unwrap();
    let (opcode, _) = read_frame(&mut stream, HARD_MAX_PAYLOAD_BYTES).unwrap();
    assert_eq!(opcode, OP_HANDSHAKE);
    handshake_tx.send(()).unwrap();
    release_rx.recv().unwrap();
    send_json(&mut stream, json!({"evt": "READY", "data": {}, "nonce": Value::Null}));
    let clear = receive_json(&mut stream);
    assert!(clear["args"]["activity"].is_null());
    send_response(&mut stream, &clear);
    done_tx.send(()).unwrap();
  });
  let mut config = TransportConfig::new("100000000000000011");
  config.io_timeout = Duration::from_secs(1);
  let mut client = DiscordIpc::with_connector(config, move || {
    TcpStream::connect(address).map(|stream| Box::new(stream) as Box<dyn IpcStream>)
  })
  .unwrap();
  client.heartbeat("handshake-source", 1).unwrap();
  retry_busy(|| {
    client.publish(PresenceSample::new(
      "handshake-source",
      1,
      Activity::new("must-not-send")
    ))
  })
  .unwrap();
  handshake_rx.recv_timeout(Duration::from_secs(1)).unwrap();
  assert!(client.stop());
  release_tx.send(()).unwrap();
  client.wait_stopped();
  done_rx.recv_timeout(Duration::from_secs(1)).unwrap();
  server.join().unwrap();
}

#[test]
fn positive_activity_expires_to_clear_and_ping_is_ponged() {
  let listener = TcpListener::bind("127.0.0.1:0").unwrap();
  let address = listener.local_addr().unwrap();
  let (done_tx, done_rx) = mpsc::channel();
  let server = thread::spawn(move || {
    let (mut stream, _) = listener.accept().unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    serve_handshake(&mut stream, true, "100000000000000001");

    let set = receive_json(&mut stream);
    assert_eq!(set["cmd"], "SET_ACTIVITY");
    assert_eq!(set["args"]["activity"]["details"], "duty");
    assert_eq!(set["args"]["activity"]["party"]["id"], "party-secret-id");
    assert_eq!(set["args"]["activity"]["party"]["size"], json!([3, 8]));
    assert!(set["args"]["activity"]["party"]["max"].is_null());
    assert!(!set["nonce"].as_str().unwrap().is_empty());
    send_response(&mut stream, &set);

    let clear = receive_json(&mut stream);
    assert!(clear["args"]["activity"].is_null());
    send_response(&mut stream, &clear);
    done_tx.send(()).unwrap();
  });

  let mut config = TransportConfig::new("100000000000000001");
  config.io_timeout = Duration::from_secs(2);
  config.reconnect_initial = Duration::from_millis(5);
  config.reconnect_max = Duration::from_millis(20);
  config.freshness_lease = Duration::from_millis(500);
  let client = DiscordIpc::with_connector(config, move || {
    TcpStream::connect(address).map(|stream| Box::new(stream) as Box<dyn IpcStream>)
  })
  .unwrap();
  assert_eq!(
    retry_busy(|| client.heartbeat("frame-source", 1)).unwrap(),
    EnqueueStatus::Queued
  );
  assert!(matches!(
    retry_busy(|| client.publish(PresenceSample::new(
      "frame-source",
      1,
      Activity::new("duty").party(Party::new("party-secret-id", 3, 8))
    ))),
    Ok(EnqueueStatus::Queued)
  ));
  let heartbeat_deadline = Instant::now() + Duration::from_millis(900);
  loop {
    match done_rx.recv_timeout(Duration::from_millis(5)) {
      Ok(()) => break,
      Err(mpsc::RecvTimeoutError::Timeout) if Instant::now() < heartbeat_deadline => {
        assert_eq!(
          retry_busy(|| client.heartbeat("frame-source", 1)).unwrap(),
          EnqueueStatus::Stale
        );
      }
      Err(error) => panic!("stale activity did not clear before deadline: {error:?}")
    }
  }
  let snapshot = wait_for_snapshot(&client, |snapshot| {
    snapshot.lease_expiry_count == 1 && snapshot.clear_ack_count == 1
  });
  assert_eq!(snapshot.lease_expiry_count, 1);
  assert_eq!(snapshot.clear_ack_count, 1);
  server.join().unwrap();
}

#[test]
fn acked_activity_holds_indefinitely_after_one_admission_until_explicit_clear() {
  let listener = TcpListener::bind("127.0.0.1:0").unwrap();
  let address = listener.local_addr().unwrap();
  let (done_tx, done_rx) = mpsc::channel();
  let server = thread::spawn(move || {
    let (mut stream, _) = listener.accept().unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(7))).unwrap();
    serve_handshake(&mut stream, false, "100000000000000017");

    let set = receive_json(&mut stream);
    assert_eq!(set["cmd"], "SET_ACTIVITY");
    assert_eq!(set["args"]["activity"]["details"], "held");
    send_response(&mut stream, &set);

    // No SET or watchdog clear is valid during an indefinite hold.  The
    // explicit clear below is the first command after the silence interval.
    let clear = receive_json(&mut stream);
    assert!(clear["args"]["activity"].is_null());
    send_response(&mut stream, &clear);
    let stop_clear = receive_json(&mut stream);
    assert!(stop_clear["args"]["activity"].is_null());
    send_response(&mut stream, &stop_clear);
    done_tx.send(()).unwrap();
  });

  let mut config = TransportConfig::new("100000000000000017");
  config.io_timeout = Duration::from_secs(2);
  config.reconnect_initial = Duration::from_millis(5);
  config.reconnect_max = Duration::from_millis(20);
  let mut client = DiscordIpc::with_connector(config, move || {
    TcpStream::connect(address).map(|stream| Box::new(stream) as Box<dyn IpcStream>)
  })
  .unwrap();
  client.heartbeat("hold-source", 1).unwrap();
  client
    .publish(PresenceSample::new("hold-source", 1, Activity::new("held")))
    .unwrap();
  wait_for_snapshot(&client, |snapshot| {
    snapshot.last_ack_sequence == Some(1) && snapshot.ack_count == 1
  });
  let generation = loop {
    if let Some(generation) = client.current_activity_generation() {
      break generation;
    }
    thread::yield_now();
  };

  assert_eq!(
    client
      .retain_existing(RetainExistingObservation::new(
        "hold-source",
        1,
        generation,
        Instant::now()
      ))
      .unwrap(),
    EnqueueStatus::Queued
  );
  thread::sleep(Duration::from_secs(3));
  let held_snapshot = client.status_snapshot();
  assert_eq!(held_snapshot.lease_expiry_count, 0);
  assert_eq!(held_snapshot.clear_ack_count, 0);
  assert_eq!(
    client
      .retain_existing(RetainExistingObservation::new(
        "hold-source",
        2,
        generation,
        Instant::now()
      ))
      .unwrap(),
    EnqueueStatus::Queued
  );
  client.clear().unwrap();
  let clear_deadline = Instant::now() + Duration::from_secs(2);
  while client.status_snapshot().clear_ack_count != 1 {
    assert!(
      Instant::now() < clear_deadline,
      "explicit hold clear was not acknowledged"
    );
    thread::yield_now();
  }
  assert!(client.stop());
  done_rx.recv_timeout(Duration::from_secs(2)).unwrap();
  client.wait_stopped();
  server.join().unwrap();
}

#[test]
fn fresh_publication_exits_hold_and_returns_to_finite_expiry() {
  let lease = LeaseState::new();
  let queue = Queue::new();
  lease.heartbeat("recovery-source".to_owned(), 1).unwrap();
  lease
    .publish(
      &queue,
      "recovery-source".to_owned(),
      1,
      b"same-activity".to_vec(),
      Instant::now() + Duration::from_secs(2)
    )
    .unwrap();
  let first = queue.take(None, false).unwrap();
  lease.acknowledge_set(&first);
  let generation = lease.current_activity_generation().unwrap();
  lease
    .retain_existing(
      "recovery-source".to_owned(),
      1,
      generation,
      Instant::now(),
      Instant::now(),
      Duration::from_secs(2)
    )
    .unwrap();
  assert!(lease.snapshot.lock().unwrap().held);

  lease.heartbeat("recovery-source".to_owned(), 2).unwrap();
  lease
    .publish(
      &queue,
      "recovery-source".to_owned(),
      2,
      b"same-activity".to_vec(),
      Instant::now() + Duration::from_millis(40)
    )
    .unwrap();
  let second = queue.take(None, false).unwrap();
  lease.acknowledge_set(&second);
  assert!(!lease.snapshot.lock().unwrap().held);
  thread::sleep(Duration::from_millis(50));
  assert!(matches!(lease.expire(Instant::now()), LeaseExpiry::Deadline));
}

#[test]
fn unacked_publication_expires_without_hold_authorization() {
  let lease = LeaseState::new();
  let queue = Queue::new();
  lease.heartbeat("unacked-source".to_owned(), 1).unwrap();
  lease
    .publish(
      &queue,
      "unacked-source".to_owned(),
      1,
      b"unacked".to_vec(),
      Instant::now() - Duration::from_millis(1)
    )
    .unwrap();
  let pending = queue.take(None, false).unwrap();
  let status = TransportStatus::new();
  assert!(matches!(
    refresh_pending(Some(pending), &lease, &status),
    Some(Command::Clear)
  ));
  assert_eq!(status.snapshot().lease_expiry_count, 1);
}

#[test]
fn heartbeat_invalidation_wakes_indefinite_hold_for_durable_clear() {
  let listener = TcpListener::bind("127.0.0.1:0").unwrap();
  let address = listener.local_addr().unwrap();
  let (done_tx, done_rx) = mpsc::channel();
  let server = thread::spawn(move || {
    let (mut stream, _) = listener.accept().unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
    serve_handshake(&mut stream, false, "100000000000000020");
    let set = receive_json(&mut stream);
    send_response(&mut stream, &set);
    let clear = receive_json(&mut stream);
    assert!(clear["args"]["activity"].is_null());
    send_response(&mut stream, &clear);
    let stop_clear = receive_json(&mut stream);
    assert!(stop_clear["args"]["activity"].is_null());
    send_response(&mut stream, &stop_clear);
    done_tx.send(()).unwrap();
  });

  let mut config = TransportConfig::new("100000000000000020");
  config.io_timeout = Duration::from_secs(1);
  let mut client = DiscordIpc::with_connector(config, move || {
    TcpStream::connect(address).map(|stream| Box::new(stream) as Box<dyn IpcStream>)
  })
  .unwrap();
  client.heartbeat("heartbeat-hold-source", 1).unwrap();
  client
    .publish(PresenceSample::new(
      "heartbeat-hold-source",
      1,
      Activity::new("heartbeat-hold")
    ))
    .unwrap();
  wait_for_snapshot(&client, |snapshot| {
    snapshot.last_ack_sequence == Some(1) && snapshot.ack_count == 1
  });
  let generation = loop {
    if let Some(generation) = client.current_activity_generation() {
      break generation;
    }
    thread::yield_now();
  };
  retry_busy(|| {
    client.retain_existing(RetainExistingObservation::new(
      "heartbeat-hold-source",
      1,
      generation,
      Instant::now()
    ))
  })
  .unwrap();
  client.heartbeat("heartbeat-hold-source", 2).unwrap();
  let clear_deadline = Instant::now() + Duration::from_secs(2);
  while client.status_snapshot().clear_ack_count != 1 {
    assert!(
      Instant::now() < clear_deadline,
      "heartbeat invalidation did not clear held activity"
    );
    thread::yield_now();
  }
  assert!(client.stop());
  done_rx.recv_timeout(Duration::from_secs(2)).unwrap();
  client.wait_stopped();
  server.join().unwrap();
}

#[test]
fn held_activity_drops_pending_set_without_replay() {
  let listener = TcpListener::bind("127.0.0.1:0").unwrap();
  let address = listener.local_addr().unwrap();
  let (done_tx, done_rx) = mpsc::channel();
  let server = thread::spawn(move || {
    let (mut first, _) = listener.accept().unwrap();
    serve_handshake(&mut first, false, "100000000000000018");
    let set = receive_json(&mut first);
    assert_eq!(set["args"]["activity"]["details"], "reconnect-held");
    send_response(&mut first, &set);
    let clear = receive_json(&mut first);
    assert!(clear["args"]["activity"].is_null());
    send_response(&mut first, &clear);
    let stop_clear = receive_json(&mut first);
    assert!(stop_clear["args"]["activity"].is_null());
    send_response(&mut first, &stop_clear);
    done_tx.send(()).unwrap();
  });

  let mut config = TransportConfig::new("100000000000000018");
  config.io_timeout = Duration::from_secs(2);
  config.reconnect_initial = Duration::from_millis(5);
  config.reconnect_max = Duration::from_millis(20);
  let mut client = DiscordIpc::with_connector(config, move || {
    TcpStream::connect(address).map(|stream| Box::new(stream) as Box<dyn IpcStream>)
  })
  .unwrap();
  client.heartbeat("reconnect-hold-source", 1).unwrap();
  retry_busy(|| {
    client.publish(PresenceSample::new(
      "reconnect-hold-source",
      1,
      Activity::new("reconnect-held")
    ))
  })
  .unwrap();
  wait_for_snapshot(&client, |snapshot| {
    snapshot.last_ack_sequence == Some(1) && snapshot.ack_count == 1
  });
  let generation = loop {
    if let Some(generation) = client.current_activity_generation() {
      break generation;
    }
    thread::yield_now();
  };
  assert_eq!(
    retry_busy(|| {
      client.retain_existing(RetainExistingObservation::new(
        "reconnect-hold-source",
        1,
        generation,
        Instant::now()
      ))
    })
    .unwrap(),
    EnqueueStatus::Queued
  );
  let (source, sequence, generation, payload) = {
    let snapshot = client.lease.snapshot.lock().unwrap();
    let active = snapshot.active.as_ref().unwrap();
    (
      active.source.clone(),
      active.sequence,
      snapshot.active_generation().unwrap(),
      active.payload.clone()
    )
  };
  let queue_deadline = Instant::now() + Duration::from_secs(1);
  loop {
    match client.queue.try_replace(Command::Set {
      source: source.clone(),
      sequence,
      generation,
      payload: payload.clone()
    }) {
      EnqueueStatus::Queued | EnqueueStatus::Replaced => break,
      EnqueueStatus::Busy if Instant::now() < queue_deadline => thread::yield_now(),
      status => panic!("unable to inject pending SET: {status:?}")
    }
  }

  thread::sleep(Duration::from_secs(3));
  assert_eq!(client.status_snapshot().lease_expiry_count, 0);
  assert_eq!(client.status_snapshot().clear_ack_count, 0);
  client.clear().unwrap();
  let clear_deadline = Instant::now() + Duration::from_secs(2);
  while client.status_snapshot().clear_ack_count != 1 {
    assert!(
      Instant::now() < clear_deadline,
      "explicit hold clear was not acknowledged"
    );
    thread::yield_now();
  }
  assert!(client.stop());
  done_rx.recv_timeout(Duration::from_secs(2)).unwrap();
  client.wait_stopped();
  server.join().unwrap();
}

#[test]
fn late_ack_after_ordinary_lease_expiry_cannot_start_hold() {
  let listener = TcpListener::bind("127.0.0.1:0").unwrap();
  let address = listener.local_addr().unwrap();
  let (done_tx, done_rx) = mpsc::channel();
  let server = thread::spawn(move || {
    let (mut stream, _) = listener.accept().unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    serve_handshake(&mut stream, false, "100000000000000021");
    let set = receive_json(&mut stream);
    thread::sleep(Duration::from_millis(250));
    // The ACK arrives after the ordinary lease deadline. It must not
    // authorize an indefinite hold or prevent the subsequent null clear.
    send_response(&mut stream, &set);
    let clear = receive_json(&mut stream);
    assert!(clear["args"]["activity"].is_null());
    send_response(&mut stream, &clear);
    done_tx.send(()).unwrap();
  });

  let mut config = TransportConfig::new("100000000000000021");
  config.freshness_lease = Duration::from_millis(100);
  config.io_timeout = Duration::from_secs(2);
  let mut client = DiscordIpc::with_connector(config, move || {
    TcpStream::connect(address).and_then(|stream| {
      stream.set_read_timeout(Some(Duration::from_secs(2)))?;
      stream.set_write_timeout(Some(Duration::from_secs(2)))?;
      Ok(Box::new(stream) as Box<dyn IpcStream>)
    })
  })
  .unwrap();
  client.heartbeat("late-ack-source", 1).unwrap();
  client
    .publish(PresenceSample::new("late-ack-source", 1, Activity::new("late-ack")))
    .unwrap();
  let deadline = Instant::now() + Duration::from_secs(3);
  while client.status_snapshot().clear_ack_count != 1 {
    assert!(
      Instant::now() < deadline,
      "late ACK did not lead to ordinary expiry clear"
    );
    thread::yield_now();
  }
  let snapshot = client.status_snapshot();
  assert_eq!(snapshot.lease_expiry_count, 1);
  assert!(client.stop());
  done_rx.recv_timeout(Duration::from_secs(2)).unwrap();
  client.wait_stopped();
  server.join().unwrap();
}

#[test]
fn stop_clears_without_blocking_drop_or_reconnecting() {
  let listener = TcpListener::bind("127.0.0.1:0").unwrap();
  let address = listener.local_addr().unwrap();
  let (done_tx, done_rx) = mpsc::channel();
  let (delivered_tx, delivered_rx) = mpsc::channel::<()>();
  let (clear_tx, clear_rx) = mpsc::channel::<()>();
  let server = thread::spawn(move || {
    let (mut stream, _) = listener.accept().unwrap();
    serve_handshake(&mut stream, false, "100000000000000002");
    let set = receive_json(&mut stream);
    send_response(&mut stream, &set);
    delivered_tx.send(()).unwrap();
    let clear = receive_json(&mut stream);
    assert!(clear["args"]["activity"].is_null());
    send_response(&mut stream, &clear);
    clear_tx.send(()).unwrap();
    let stop_clear = receive_json(&mut stream);
    assert!(stop_clear["args"]["activity"].is_null());
    send_response(&mut stream, &stop_clear);
    done_tx.send(()).unwrap();
  });

  let mut config = TransportConfig::new("100000000000000002");
  config.freshness_lease = Duration::from_secs(1);
  let client = DiscordIpc::with_connector(config, move || {
    TcpStream::connect(address).map(|stream| Box::new(stream) as Box<dyn IpcStream>)
  })
  .unwrap();
  client.heartbeat("stop-source", 1).unwrap();
  client
    .publish(PresenceSample::new("stop-source", 1, Activity::new("stop-me")))
    .unwrap();
  delivered_rx.recv_timeout(Duration::from_secs(2)).unwrap();
  let slot_guard = client.queue.slot.lock().unwrap();
  assert!(matches!(client.clear(), Ok(EnqueueStatus::Busy)));
  drop(slot_guard);
  clear_rx.recv_timeout(Duration::from_secs(2)).unwrap();
  let slot_guard = client.queue.slot.lock().unwrap();
  assert!(client.stop());
  drop(slot_guard);
  done_rx.recv_timeout(Duration::from_secs(2)).unwrap();
  server.join().unwrap();
  drop(client);
}

#[test]
fn reconnect_after_clear_never_resurrects_activity() {
  let listener = TcpListener::bind("127.0.0.1:0").unwrap();
  let address = listener.local_addr().unwrap();
  let (done_tx, done_rx) = mpsc::channel();
  let (cleared_tx, cleared_rx) = mpsc::channel::<()>();
  let server = thread::spawn(move || {
    let (mut first, _) = listener.accept().unwrap();
    serve_handshake(&mut first, false, "100000000000000003");
    let set = receive_json(&mut first);
    send_response(&mut first, &set);
    let clear = receive_json(&mut first);
    assert!(clear["args"]["activity"].is_null());
    send_response(&mut first, &clear);
    drop(first);
    cleared_tx.send(()).unwrap();

    let (mut second, _) = listener.accept().unwrap();
    serve_handshake(&mut second, false, "100000000000000003");
    let reconnect_clear = receive_json(&mut second);
    assert!(reconnect_clear["args"]["activity"].is_null());
    send_response(&mut second, &reconnect_clear);
    done_tx.send(()).unwrap();
  });

  let mut config = TransportConfig::new("100000000000000003");
  config.freshness_lease = Duration::from_millis(500);
  config.reconnect_initial = Duration::from_millis(5);
  config.reconnect_max = Duration::from_millis(20);
  let client = DiscordIpc::with_connector(config, move || {
    TcpStream::connect(address).map(|stream| Box::new(stream) as Box<dyn IpcStream>)
  })
  .unwrap();
  client.heartbeat("reconnect-source", 1).unwrap();
  client
    .publish(PresenceSample::new("reconnect-source", 1, Activity::new("one-shot")))
    .unwrap();
  cleared_rx.recv_timeout(Duration::from_secs(3)).unwrap();
  client.clear().unwrap();
  done_rx.recv_timeout(Duration::from_secs(3)).unwrap();
  server.join().unwrap();
}

#[test]
fn scripted_worker_exposes_ready_and_activity_ack_with_enqueue_results() {
  let release = Arc::new((Mutex::new(false), Condvar::new()));
  let stream = ScriptedStream::new(false, false, Some(Arc::clone(&release)));
  let mut config = TransportConfig::new("100000000000000013");
  config.io_timeout = Duration::from_secs(1);
  config.reconnect_initial = Duration::from_millis(500);
  config.reconnect_max = Duration::from_millis(500);
  let mut stream = Some(stream);
  let mut client = DiscordIpc::with_connector(config, move || {
    stream
      .take()
      .map(|stream| Box::new(stream) as Box<dyn IpcStream>)
      .ok_or_else(|| io::Error::new(io::ErrorKind::ConnectionRefused, "script exhausted"))
  })
  .unwrap();

  assert_eq!(client.heartbeat("script-source", 7).unwrap(), EnqueueStatus::Queued);
  assert_eq!(
    retry_busy(|| client.publish(PresenceSample::new("script-source", 7, Activity::new("scripted")))).unwrap(),
    EnqueueStatus::Queued
  );
  wait_for_snapshot(&client, |snapshot| snapshot.stage == TransportStage::Ready);
  let (released, wake) = &*release;
  *released.lock().unwrap() = true;
  wake.notify_all();
  let snapshot = wait_for_snapshot(&client, |snapshot| {
    snapshot.stage == TransportStage::CommandAck && snapshot.last_ack_sequence == Some(7)
  });
  assert_eq!(snapshot.ack_count, 1);
  assert_eq!(snapshot.last_heartbeat, Some(EnqueueStatus::Queued));
  assert_eq!(snapshot.last_publish, Some(EnqueueStatus::Queued));
  client.wait_stopped();
  assert_eq!(client.status_snapshot().stage, TransportStage::Stopped);
}

#[test]
fn scripted_connect_failure_is_classified_without_error_text() {
  let mut config = TransportConfig::new("100000000000000014");
  config.reconnect_initial = Duration::from_millis(500);
  config.reconnect_max = Duration::from_millis(500);
  let mut client = DiscordIpc::with_connector(config, || {
    Err(io::Error::new(io::ErrorKind::ConnectionRefused, "path and OS detail"))
  })
  .unwrap();
  client.heartbeat("connect-failure", 1).unwrap();
  client
    .publish(PresenceSample::new("connect-failure", 1, Activity::new("x")))
    .unwrap();
  let snapshot = wait_for_snapshot(&client, |snapshot| {
    snapshot.stage ==
      (TransportStage::ReconnectFailure {
        stage: TransportFailureStage::Connect
      })
  });
  assert!(!format!("{snapshot:?}").contains("path and OS detail"));
  client.wait_stopped();
}

#[test]
fn scripted_handshake_failure_is_classified() {
  let mut config = TransportConfig::new("100000000000000015");
  config.reconnect_initial = Duration::from_millis(500);
  config.reconnect_max = Duration::from_millis(500);
  let mut stream = Some(ScriptedStream::new(true, false, None));
  let mut client = DiscordIpc::with_connector(config, move || {
    stream
      .take()
      .map(|stream| Box::new(stream) as Box<dyn IpcStream>)
      .ok_or_else(|| io::Error::new(io::ErrorKind::ConnectionRefused, "script exhausted"))
  })
  .unwrap();
  client.heartbeat("handshake-failure", 1).unwrap();
  client
    .publish(PresenceSample::new("handshake-failure", 1, Activity::new("x")))
    .unwrap();
  wait_for_snapshot(&client, |snapshot| {
    snapshot.stage ==
      (TransportStage::ReconnectFailure {
        stage: TransportFailureStage::Handshake
      })
  });
  client.wait_stopped();
}

#[test]
fn scripted_send_failure_is_classified() {
  let mut config = TransportConfig::new("100000000000000016");
  config.reconnect_initial = Duration::from_millis(500);
  config.reconnect_max = Duration::from_millis(500);
  let mut stream = Some(ScriptedStream::new(false, true, None));
  let mut client = DiscordIpc::with_connector(config, move || {
    stream
      .take()
      .map(|stream| Box::new(stream) as Box<dyn IpcStream>)
      .ok_or_else(|| io::Error::new(io::ErrorKind::ConnectionRefused, "script exhausted"))
  })
  .unwrap();
  client.heartbeat("send-failure", 1).unwrap();
  client
    .publish(PresenceSample::new("send-failure", 1, Activity::new("x")))
    .unwrap();
  wait_for_snapshot(&client, |snapshot| {
    snapshot.stage ==
      (TransportStage::ReconnectFailure {
        stage: TransportFailureStage::Send
      })
  });
  client.wait_stopped();
}

#[test]
fn silence_ack_at_publication_deadline_enters_distinct_hold_without_wire_clear() {
  let lease = LeaseState::new();
  let queue = Queue::new();
  let freshness = Duration::from_millis(35);
  let receipt = Instant::now();
  lease.heartbeat("silence-source".to_owned(), 1).unwrap();
  lease
    .publish_with_candidate(
      &queue,
      "silence-source".to_owned(),
      1,
      b"activity".to_vec(),
      receipt + freshness,
      Some(SilencePermissionCandidate::new(SilenceIngress::new(
        7, 1, receipt, true, true
      ))),
      freshness
    )
    .unwrap();
  let command = queue.take(Some(Duration::from_millis(10)), false).unwrap();
  lease.acknowledge_set(&command);
  thread::sleep(freshness + Duration::from_millis(5));
  assert_eq!(lease.expire(Instant::now()), LeaseExpiry::Held);
  assert_eq!(lease.current_hold_reason(), Some(HoldReason::Silence));
  assert!(queue.take(Some(Duration::from_millis(1)), false).is_none());
  assert!(matches!(
    lease.heartbeat("silence-source".to_owned(), 2),
    Err(TransportError::Lifecycle(
      "heartbeat is not allowed during silence hold"
    ))
  ));
}

#[test]
fn publication_receipt_exposes_attachment_and_rejects_reused_candidate_after_clear() {
  let lease = LeaseState::new();
  let queue = Queue::new();
  let receipt = Instant::now();
  let candidate = SilencePermissionCandidate::new(SilenceIngress::new(5, 1, receipt, true, true));
  lease.heartbeat("receipt-source".to_owned(), 1).unwrap();
  lease
    .publish_with_candidate(
      &queue,
      "receipt-source".to_owned(),
      1,
      b"activity".to_vec(),
      receipt + Duration::from_secs(2),
      Some(candidate),
      Duration::from_secs(2)
    )
    .unwrap();
  let publication = lease.current_publication_receipt().unwrap();
  assert!(publication.silence_attached);
  assert_eq!(publication.lifecycle_ticket, 0);
  let _ = queue.take(Some(Duration::from_millis(10)), false).unwrap();
  lease.clear();
  assert!(lease.current_publication_receipt().is_none());
  lease.heartbeat("receipt-source".to_owned(), 2).unwrap();
  let reused = lease.publish_with_candidate(
    &queue,
    "receipt-source".to_owned(),
    2,
    b"new".to_vec(),
    Instant::now() + Duration::from_secs(2),
    Some(candidate),
    Duration::from_secs(2)
  );
  assert!(matches!(
    reused,
    Ok(EnqueueStatus::Stale) | Err(TransportError::Lifecycle("input admission is stale"))
  ));
  assert!(queue.take(Some(Duration::from_millis(1)), false).is_none());
}

#[test]
fn silence_late_ack_cannot_authorize_hold() {
  let lease = LeaseState::new();
  let queue = Queue::new();
  let freshness = Duration::from_millis(25);
  let receipt = Instant::now();
  lease.heartbeat("late-silence".to_owned(), 1).unwrap();
  lease
    .publish_with_candidate(
      &queue,
      "late-silence".to_owned(),
      1,
      b"activity".to_vec(),
      receipt + freshness,
      Some(SilencePermissionCandidate::new(SilenceIngress::new(
        4, 1, receipt, true, true
      ))),
      freshness
    )
    .unwrap();
  let command = queue.take(Some(Duration::from_millis(10)), false).unwrap();
  thread::sleep(freshness + Duration::from_millis(5));
  lease.acknowledge_set(&command);
  assert_eq!(lease.expire(Instant::now()), LeaseExpiry::NotExpired);
  assert_eq!(lease.current_hold_reason(), None);
}

#[test]
fn silence_unacked_candidate_expires_without_activation() {
  let lease = LeaseState::new();
  let queue = Queue::new();
  let freshness = Duration::from_millis(25);
  let receipt = Instant::now();
  lease.heartbeat("unacked-silence".to_owned(), 1).unwrap();
  lease
    .publish_with_candidate(
      &queue,
      "unacked-silence".to_owned(),
      1,
      b"activity".to_vec(),
      receipt + freshness,
      Some(SilencePermissionCandidate::new(SilenceIngress::new(
        8, 1, receipt, true, true
      ))),
      freshness
    )
    .unwrap();
  let _ = queue.take(Some(Duration::from_millis(10)), false).unwrap();
  thread::sleep(freshness + Duration::from_millis(5));
  assert_eq!(lease.expire(Instant::now()), LeaseExpiry::Deadline);
  assert_eq!(lease.current_hold_reason(), None);
}

#[test]
fn timely_ack_fact_survives_newer_ingress_and_refreshes_only_after_validation() {
  let lease = LeaseState::new();
  let queue = Queue::new();
  let freshness = Duration::from_millis(40);
  let first = Instant::now();
  lease.heartbeat("ack-fence".to_owned(), 1).unwrap();
  lease
    .publish_with_candidate(
      &queue,
      "ack-fence".to_owned(),
      1,
      b"activity".to_vec(),
      first + freshness,
      Some(SilencePermissionCandidate::new(SilenceIngress::new(
        6, 1, first, true, true
      ))),
      freshness
    )
    .unwrap();
  let command = queue.take(Some(Duration::from_millis(10)), false).unwrap();
  let unresolved = Instant::now();
  lease
    .record_silence_ingress(
      &queue,
      SilenceIngress::new(6, 2, unresolved, false, false),
      unresolved,
      freshness
    )
    .unwrap();
  lease.acknowledge_set(&command);
  assert!(lease.snapshot.lock().unwrap().active_acked);
  assert!(lease.snapshot.lock().unwrap().silence_permission.unwrap().acked);

  let validated = Instant::now();
  lease
    .record_silence_ingress(
      &queue,
      SilenceIngress::new(6, 3, validated, true, true),
      validated,
      freshness
    )
    .unwrap();
  assert!(matches!(
    lease.refresh_silence_permission(
      &queue,
      command_generation(&command),
      SilenceIngress::new(6, 3, validated, true, true),
      validated,
      freshness
    ),
    Ok(EnqueueStatus::Queued)
  ));
  thread::sleep(freshness + Duration::from_millis(5));
  assert_eq!(lease.expire(Instant::now()), LeaseExpiry::Held);
}

#[test]
fn silence_permission_refresh_requires_exact_generation_and_new_ingress_revision() {
  let lease = LeaseState::new();
  let queue = Queue::new();
  let freshness = Duration::from_millis(45);
  let first_receipt = Instant::now();
  lease.heartbeat("refresh-source".to_owned(), 1).unwrap();
  lease
    .publish_with_candidate(
      &queue,
      "refresh-source".to_owned(),
      1,
      b"activity".to_vec(),
      first_receipt + freshness,
      Some(SilencePermissionCandidate::new(SilenceIngress::new(
        3,
        10,
        first_receipt,
        true,
        true
      ))),
      freshness
    )
    .unwrap();
  let command = queue.take(Some(Duration::from_millis(10)), false).unwrap();
  lease.acknowledge_set(&command);
  let generation = lease.current_activity_generation().unwrap();
  thread::sleep(Duration::from_millis(20));
  let unresolved_at = Instant::now();
  assert!(matches!(
    lease.record_silence_ingress(
      &queue,
      SilenceIngress::new(3, 11, unresolved_at, false, false),
      unresolved_at,
      freshness
    ),
    Ok(EnqueueStatus::Queued)
  ));
  assert!(matches!(
    lease.refresh_silence_permission(
      &queue,
      generation,
      SilenceIngress::new(3, 11, unresolved_at, true, true),
      unresolved_at,
      freshness
    ),
    Ok(EnqueueStatus::Stale) | Err(TransportError::Lifecycle("input admission is stale"))
  ));
  assert_eq!(
    lease.snapshot.lock().unwrap().latest_ingress,
    Some(SilenceIngress::new(3, 11, unresolved_at, false, false))
  );

  let refreshed_at = Instant::now();
  assert!(matches!(
    lease.record_silence_ingress(
      &queue,
      SilenceIngress::new(3, 12, refreshed_at, true, true),
      refreshed_at,
      freshness
    ),
    Ok(EnqueueStatus::Queued)
  ));
  assert!(matches!(
    lease.refresh_silence_permission(
      &queue,
      generation,
      SilenceIngress::new(3, 12, refreshed_at, true, true),
      refreshed_at,
      freshness
    ),
    Ok(EnqueueStatus::Queued)
  ));
  assert_eq!(lease.expire(refreshed_at), LeaseExpiry::NotExpired);
  assert!(matches!(
    lease.refresh_silence_permission(
      &queue,
      generation,
      SilenceIngress::new(3, 12, refreshed_at, true, true),
      refreshed_at,
      freshness
    ),
    Ok(EnqueueStatus::Stale) | Err(TransportError::Lifecycle("input admission is stale"))
  ));
  thread::sleep(freshness + Duration::from_millis(5));
  assert_eq!(lease.expire(Instant::now()), LeaseExpiry::Held);
}

#[test]
fn silence_ingress_enters_one_shot_recovery_and_requires_new_publication() {
  let lease = LeaseState::new();
  let queue = Queue::new();
  let freshness = Duration::from_millis(35);
  let first_receipt = Instant::now();
  lease.heartbeat("recovery-source".to_owned(), 1).unwrap();
  lease
    .publish_with_candidate(
      &queue,
      "recovery-source".to_owned(),
      1,
      b"same".to_vec(),
      first_receipt + freshness,
      Some(SilencePermissionCandidate::new(SilenceIngress::new(
        9,
        1,
        first_receipt,
        true,
        true
      ))),
      freshness
    )
    .unwrap();
  let first_command = queue.take(Some(Duration::from_millis(10)), false).unwrap();
  lease.acknowledge_set(&first_command);
  let first_generation = lease.current_activity_generation().unwrap();
  thread::sleep(freshness + Duration::from_millis(5));
  assert_eq!(lease.expire(Instant::now()), LeaseExpiry::Held);

  let recovery_receipt = Instant::now();
  lease
    .record_silence_ingress(
      &queue,
      SilenceIngress::new(9, 2, recovery_receipt, false, false),
      recovery_receipt,
      freshness
    )
    .unwrap();
  assert_eq!(lease.current_hold_reason(), None);
  assert_eq!(lease.current_activity_generation(), Some(first_generation));
  let recovery_deadline = lease.snapshot.lock().unwrap().deadline.unwrap();
  let later = recovery_receipt + Duration::from_millis(10);
  lease
    .record_silence_ingress(&queue, SilenceIngress::new(9, 3, later, false, false), later, freshness)
    .unwrap();
  assert_eq!(lease.snapshot.lock().unwrap().deadline, Some(recovery_deadline));
  assert!(matches!(
    lease.retain_existing(
      "recovery-source".to_owned(),
      2,
      first_generation,
      recovery_receipt,
      recovery_receipt,
      freshness
    ),
    Ok(EnqueueStatus::Queued)
  ));
  assert_eq!(lease.current_hold_reason(), Some(HoldReason::Absence));

  lease.heartbeat("recovery-source".to_owned(), 2).unwrap();
  let publish_receipt = Instant::now();
  lease
    .publish_with_candidate(
      &queue,
      "recovery-source".to_owned(),
      2,
      b"same".to_vec(),
      publish_receipt + freshness,
      Some(SilencePermissionCandidate::new(SilenceIngress::new(
        9,
        4,
        publish_receipt,
        true,
        true
      ))),
      freshness
    )
    .unwrap();
  let second_command = queue.take(Some(Duration::from_millis(10)), false).unwrap();
  lease.acknowledge_set(&second_command);
  assert_ne!(lease.current_activity_generation(), Some(first_generation));
  thread::sleep(freshness + Duration::from_millis(5));
  assert_eq!(lease.expire(Instant::now()), LeaseExpiry::Held);
  assert_eq!(lease.current_hold_reason(), Some(HoldReason::Silence));
}

#[test]
fn event_time_reconciliation_rejects_expired_token_before_worker_expire() {
  let lease = LeaseState::new();
  let queue = Queue::new();
  let freshness = Duration::from_millis(25);
  lease.heartbeat("event-time".to_owned(), 1).unwrap();
  lease
    .publish(
      &queue,
      "event-time".to_owned(),
      1,
      b"activity".to_vec(),
      Instant::now() + freshness
    )
    .unwrap();
  let command = queue.take(Some(Duration::from_millis(10)), false).unwrap();
  lease.acknowledge_set(&command);
  let generation = command_generation(&command);
  thread::sleep(freshness + Duration::from_millis(5));
  assert!(lease.current_activity_generation().is_none());
  assert!(lease.current_publication_receipt().is_none());
  assert!(matches!(
    lease.retain_existing(
      "event-time".to_owned(),
      2,
      generation,
      Instant::now(),
      Instant::now(),
      freshness
    ),
    Ok(EnqueueStatus::Stale) | Err(TransportError::Lifecycle("no current activity can be retained"))
  ));
}

#[test]
fn blocked_recovery_expires_without_republishing_old_activity() {
  let lease = LeaseState::new();
  let queue = Queue::new();
  let freshness = Duration::from_millis(25);
  let first = Instant::now();
  lease.heartbeat("blocked-recovery".to_owned(), 1).unwrap();
  lease
    .publish_with_candidate(
      &queue,
      "blocked-recovery".to_owned(),
      1,
      b"activity".to_vec(),
      first + freshness,
      Some(SilencePermissionCandidate::new(SilenceIngress::new(
        30, 1, first, true, true
      ))),
      freshness
    )
    .unwrap();
  let command = queue.take(Some(Duration::from_millis(10)), false).unwrap();
  lease.acknowledge_set(&command);
  thread::sleep(freshness + Duration::from_millis(5));
  assert_eq!(lease.expire(Instant::now()), LeaseExpiry::Held);
  let ingress = Instant::now();
  lease
    .record_silence_ingress(
      &queue,
      SilenceIngress::new(30, 2, ingress, true, true),
      ingress,
      freshness
    )
    .unwrap();
  thread::sleep(freshness + Duration::from_millis(5));
  assert_eq!(lease.expire(Instant::now()), LeaseExpiry::Deadline);
  assert!(lease.current_activity_generation().is_none());
}

#[test]
fn disabled_or_stale_silence_candidate_can_only_take_finite_expiry() {
  let stale_lease = LeaseState::new();
  let stale_queue = Queue::new();
  let freshness = Duration::from_millis(30);
  stale_lease.heartbeat("stale-source".to_owned(), 1).unwrap();
  assert!(matches!(
    stale_lease.publish_with_candidate(
      &stale_queue,
      "stale-source".to_owned(),
      1,
      b"activity".to_vec(),
      Instant::now() + freshness,
      Some(SilencePermissionCandidate::new(SilenceIngress::new(
        1,
        1,
        Instant::now() - Duration::from_millis(100),
        true,
        true
      ))),
      freshness
    ),
    Ok(EnqueueStatus::Stale) | Err(TransportError::Lifecycle("input admission is stale"))
  ));
  assert!(stale_queue.take(Some(Duration::from_millis(1)), false).is_none());

  let lease = LeaseState::new();
  let queue = Queue::new();
  lease.heartbeat("disabled-source".to_owned(), 1).unwrap();
  lease
    .publish_with_candidate(
      &queue,
      "disabled-source".to_owned(),
      1,
      b"activity".to_vec(),
      Instant::now() + freshness,
      Some(
        SilencePermissionCandidate::new(SilenceIngress::new(1, 1, Instant::now(), true, false)).policy_verified(false)
      ),
      freshness
    )
    .unwrap();
  let command = queue.take(Some(Duration::from_millis(10)), false).unwrap();
  lease.acknowledge_set(&command);
  thread::sleep(freshness + Duration::from_millis(5));
  assert_eq!(lease.expire(Instant::now()), LeaseExpiry::Deadline);
  assert_eq!(lease.current_hold_reason(), None);
}

#[test]
fn connector_silence_hold_has_no_set_heartbeat_or_clear_wire_mutation() {
  let listener = TcpListener::bind("127.0.0.1:0").unwrap();
  let address = listener.local_addr().unwrap();
  let (done_tx, done_rx) = mpsc::channel();
  let server = thread::spawn(move || {
    let (mut stream, _) = listener.accept().unwrap();
    serve_handshake(&mut stream, false, "100000000000000022");
    let set = receive_json(&mut stream);
    send_response(&mut stream, &set);
    stream.set_read_timeout(Some(Duration::from_millis(180))).unwrap();
    match read_frame(&mut stream, HARD_MAX_PAYLOAD_BYTES) {
      Err(TransportError::Io(error)) if matches!(error.kind(), io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock) => {
      }
      Ok(_) => panic!("silence hold emitted an unexpected wire frame"),
      Err(error) => panic!("silence hold read failed: {error:?}")
    }
    stream.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    let clear = receive_json(&mut stream);
    assert!(clear["args"]["activity"].is_null());
    send_response(&mut stream, &clear);
    let stop_clear = receive_json(&mut stream);
    assert!(stop_clear["args"]["activity"].is_null());
    send_response(&mut stream, &stop_clear);
    done_tx.send(()).unwrap();
  });

  let mut config = TransportConfig::new("100000000000000022");
  config.freshness_lease = Duration::from_millis(100);
  let mut client = DiscordIpc::with_connector(config, move || {
    TcpStream::connect(address).map(|stream| Box::new(stream) as Box<dyn IpcStream>)
  })
  .unwrap();
  client.heartbeat("connector-silence", 1).unwrap();
  let ingress_receipt = Instant::now();
  retry_busy(|| {
    client.publish_with_silence(
      PresenceSample::new("connector-silence", 1, Activity::new("silent")),
      SilencePermissionCandidate::new(SilenceIngress::new(12, 1, ingress_receipt, true, true))
    )
  })
  .unwrap();
  wait_for_snapshot(&client, |snapshot| {
    snapshot.last_ack_sequence == Some(1) && snapshot.ack_count == 1
  });
  thread::sleep(Duration::from_millis(220));
  let held_snapshot = client.status_snapshot();
  assert_eq!(held_snapshot.lease_expiry_count, 0);
  assert_eq!(held_snapshot.clear_ack_count, 0);
  assert_eq!(client.current_hold_reason(), Some(HoldReason::Silence));
  assert!(matches!(
    client.heartbeat("connector-silence", 2),
    Err(TransportError::Lifecycle(
      "heartbeat is not allowed during silence hold"
    ))
  ));
  client.clear().unwrap();
  let clear_deadline = Instant::now() + Duration::from_secs(2);
  while client.status_snapshot().clear_ack_count != 1 {
    assert!(
      Instant::now() < clear_deadline,
      "explicit silence clear was not acknowledged"
    );
    thread::yield_now();
  }
  assert!(client.stop());
  done_rx.recv_timeout(Duration::from_secs(2)).unwrap();
  client.wait_stopped();
  server.join().unwrap();
}

#[test]
fn persistent_presence_survives_silence_replaces_and_clears_without_hold_admission() {
  let listener = TcpListener::bind("127.0.0.1:0").unwrap();
  let address = listener.local_addr().unwrap();
  let server = thread::spawn(move || {
    let (mut stream, _) = listener.accept().unwrap();
    serve_handshake(&mut stream, false, "100000000000000031");
    let first = receive_json(&mut stream);
    assert_eq!(first["args"]["activity"]["details"], "first");
    send_response(&mut stream, &first);
    let second = receive_json(&mut stream);
    assert_eq!(second["args"]["activity"]["details"], "second");
    send_response(&mut stream, &second);
    let clear = receive_json(&mut stream);
    assert!(clear["args"]["activity"].is_null());
    send_response(&mut stream, &clear);
    let stop = receive_json(&mut stream);
    assert!(stop["args"]["activity"].is_null());
    send_response(&mut stream, &stop);
  });
  let mut config = TransportConfig::new("100000000000000031");
  config.persistent_presence = true;
  config.freshness_lease = Duration::from_millis(50);
  let mut client = DiscordIpc::with_connector(config, move || {
    TcpStream::connect(address).map(|s| Box::new(s) as Box<dyn IpcStream>)
  })
  .unwrap();
  client.heartbeat("original", 1).unwrap();
  retry_busy(|| client.publish(PresenceSample::new("original", 1, Activity::new("first")))).unwrap();
  wait_for_snapshot(&client, |s| s.last_ack_sequence == Some(1));
  thread::sleep(Duration::from_millis(180));
  assert!(client.current_activity_generation().is_some());
  assert_eq!(client.current_hold_reason(), None);
  assert_eq!(client.status_snapshot().lease_expiry_count, 0);
  assert_eq!(client.status_snapshot().clear_ack_count, 0);
  client.heartbeat("original", 2).unwrap();
  retry_busy(|| client.publish(PresenceSample::new("original", 2, Activity::new("second")))).unwrap();
  wait_for_snapshot(&client, |s| s.last_ack_sequence == Some(2));
  client.clear().unwrap();
  wait_for_snapshot(&client, |s| s.clear_ack_count == 1);
  assert!(client.current_activity_generation().is_none());
  client.stop();
  client.wait_stopped();
  server.join().unwrap();
}

#[test]
fn persistent_reconnect_replays_latest_intent_but_never_an_explicitly_cleared_value() {
  let listener = TcpListener::bind("127.0.0.1:0").unwrap();
  let address = listener.local_addr().unwrap();
  let (closed_tx, closed_rx) = mpsc::channel();
  let server = thread::spawn(move || {
    let (mut first, _) = listener.accept().unwrap();
    serve_handshake(&mut first, false, "100000000000000032");
    let initial = receive_json(&mut first);
    send_response(&mut first, &initial);
    first.shutdown(std::net::Shutdown::Both).unwrap();
    drop(first);
    closed_tx.send(()).unwrap();
    let (mut second, _) = listener.accept().unwrap();
    serve_handshake(&mut second, false, "100000000000000032");
    let replay = receive_json(&mut second);
    assert_eq!(replay["args"]["activity"]["details"], "latest");
    send_response(&mut second, &replay);
    let clear = receive_json(&mut second);
    assert!(clear["args"]["activity"].is_null());
    send_response(&mut second, &clear);
    let stop = receive_json(&mut second);
    assert!(stop["args"]["activity"].is_null());
    send_response(&mut second, &stop);
  });
  let mut config = TransportConfig::new("100000000000000032");
  config.persistent_presence = true;
  config.reconnect_initial = Duration::from_millis(10);
  let mut client = DiscordIpc::with_connector(config, move || {
    TcpStream::connect(address).map(|s| Box::new(s) as Box<dyn IpcStream>)
  })
  .unwrap();
  client.heartbeat("original", 1).unwrap();
  retry_busy(|| client.publish(PresenceSample::new("original", 1, Activity::new("old")))).unwrap();
  wait_for_snapshot(&client, |s| s.last_ack_sequence == Some(1));
  closed_rx.recv_timeout(Duration::from_secs(1)).unwrap();
  client.heartbeat("original", 2).unwrap();
  retry_busy(|| client.publish(PresenceSample::new("original", 2, Activity::new("latest")))).unwrap();
  wait_for_snapshot(&client, |s| s.last_ack_sequence == Some(2));
  client.clear().unwrap();
  wait_for_snapshot(&client, |s| s.clear_ack_count == 1);
  assert!(client.current_publication_receipt().is_none());
  client.stop();
  client.wait_stopped();
  server.join().unwrap();
}

#[test]
fn connector_recovery_republishes_new_generation_and_dedup_bridge_holds_again() {
  let listener = TcpListener::bind("127.0.0.1:0").unwrap();
  let address = listener.local_addr().unwrap();
  let (done_tx, done_rx) = mpsc::channel();
  let (silence_checked_tx, silence_checked_rx) = mpsc::channel();
  let (rearmed_checked_tx, rearmed_checked_rx) = mpsc::channel();
  let server = thread::spawn(move || {
    let (mut stream, _) = listener.accept().unwrap();
    serve_handshake(&mut stream, false, "100000000000000023");
    let first = receive_json(&mut stream);
    assert_eq!(first["args"]["activity"]["details"], "repeat");
    send_response(&mut stream, &first);
    stream.set_read_timeout(Some(Duration::from_millis(2200))).unwrap();
    match read_frame(&mut stream, HARD_MAX_PAYLOAD_BYTES) {
      Err(TransportError::Io(error)) if matches!(error.kind(), io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock) => {
      }
      Ok(_) => panic!("first silence hold emitted a frame"),
      Err(error) => panic!("first silence read failed: {error:?}")
    }
    silence_checked_tx.send(()).unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    let second = receive_json(&mut stream);
    assert_eq!(second["args"]["activity"]["details"], "repeat");
    send_response(&mut stream, &second);
    stream.set_read_timeout(Some(Duration::from_millis(2200))).unwrap();
    match read_frame(&mut stream, HARD_MAX_PAYLOAD_BYTES) {
      Err(TransportError::Io(error)) if matches!(error.kind(), io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock) => {
      }
      Ok(_) => panic!("re-armed silence hold emitted a frame"),
      Err(error) => panic!("second silence read failed: {error:?}")
    }
    rearmed_checked_tx.send(()).unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    let clear = receive_json(&mut stream);
    assert!(clear["args"]["activity"].is_null());
    send_response(&mut stream, &clear);
    let stop_clear = receive_json(&mut stream);
    assert!(stop_clear["args"]["activity"].is_null());
    send_response(&mut stream, &stop_clear);
    done_tx.send(()).unwrap();
  });

  let mut config = TransportConfig::new("100000000000000023");
  config.freshness_lease = Duration::from_secs(2);
  let mut client = DiscordIpc::with_connector(config, move || {
    TcpStream::connect(address).map(|stream| Box::new(stream) as Box<dyn IpcStream>)
  })
  .unwrap();
  let first_receipt = Instant::now();
  let first_ticket = retry_busy(|| client.admit_input(SilenceIngress::new(20, 1, first_receipt, true, true))).unwrap();
  client.heartbeat("repeat-source", 1).unwrap();
  retry_busy(|| {
    client.publish_with_admission_and_silence(
      first_ticket,
      PresenceSample::new("repeat-source", 1, Activity::new("repeat")),
      Some(SilencePermissionCandidate::new(SilenceIngress::new(
        20,
        1,
        first_receipt,
        true,
        true
      )))
    )
  })
  .unwrap();
  wait_for_snapshot(&client, |snapshot| snapshot.ack_count == 1);
  thread::sleep(Duration::from_millis(2100));
  assert_eq!(client.current_hold_reason(), Some(HoldReason::Silence));
  silence_checked_rx.recv_timeout(Duration::from_secs(2)).unwrap();

  let recovery = Instant::now();
  retry_busy(|| client.record_silence_ingress(SilenceIngress::new(20, 2, recovery, true, true))).unwrap();
  let recovery_generation = client.current_activity_generation().expect("recovery keeps ACK token");
  let retain_status = retry_busy(|| {
    client.retain_existing(RetainExistingObservation::new(
      "repeat-source",
      2,
      recovery_generation,
      recovery
    ))
  });
  assert!(matches!(retain_status, Ok(EnqueueStatus::Queued)));
  assert_eq!(client.current_hold_reason(), Some(HoldReason::Absence));
  let second_receipt = Instant::now();
  let second_ticket =
    retry_busy(|| client.admit_input(SilenceIngress::new(20, 3, second_receipt, true, true))).unwrap();
  client.heartbeat("repeat-source", 2).unwrap();
  let second_status = retry_busy(|| {
    client.publish_with_admission_and_silence(
      second_ticket,
      PresenceSample::new("repeat-source", 2, Activity::new("repeat")),
      Some(SilencePermissionCandidate::new(SilenceIngress::new(
        20,
        3,
        second_receipt,
        true,
        true
      )))
    )
  })
  .unwrap();
  assert!(matches!(second_status, EnqueueStatus::Queued | EnqueueStatus::Replaced));
  assert!(client.current_publication_receipt().is_some());
  wait_for_snapshot(&client, |snapshot| snapshot.ack_count == 2);
  let generation = loop {
    if let Some(generation) = client.current_activity_generation() {
      break generation;
    }
    thread::yield_now();
  };
  let bridge = Instant::now();
  retry_busy(|| client.record_silence_ingress(SilenceIngress::new(20, 4, bridge, true, true))).unwrap();
  assert!(matches!(
    client.refresh_silence_permission(generation, SilenceIngress::new(20, 4, bridge, true, true)),
    Ok(EnqueueStatus::Queued)
  ));
  thread::sleep(Duration::from_millis(2100));
  assert_eq!(client.current_hold_reason(), Some(HoldReason::Silence));
  rearmed_checked_rx.recv_timeout(Duration::from_secs(3)).unwrap();
  client.clear().unwrap();
  let clear_deadline = Instant::now() + Duration::from_secs(2);
  while client.status_snapshot().clear_ack_count != 1 {
    assert!(
      Instant::now() < clear_deadline,
      "repeated hold clear was not acknowledged"
    );
    thread::yield_now();
  }
  assert!(client.stop());
  done_rx.recv_timeout(Duration::from_secs(2)).unwrap();
  client.wait_stopped();
  server.join().unwrap();
}

#[test]
fn pre_mapping_admission_ticket_rejects_publication_after_clear() {
  let lease = LeaseState::new();
  let queue = Queue::new();
  lease.heartbeat("pre-map".to_owned(), 1).unwrap();
  let receipt = Instant::now();
  let ticket = lease
    .admit_input(
      &queue,
      SilenceIngress::new(40, 1, receipt, false, false),
      receipt,
      Duration::from_secs(2)
    )
    .unwrap();
  lease.clear();
  queue.request_clear();
  assert!(matches!(
    lease.publish_with_candidate_admitted(
      &queue,
      ticket,
      "pre-map".to_owned(),
      1,
      b"mapped-after-clear".to_vec(),
      Instant::now() + Duration::from_secs(2),
      None,
      Duration::from_secs(2)
    ),
    Ok(EnqueueStatus::Stale)
  ));
  assert!(matches!(
    queue.take(Some(Duration::from_millis(10)), false),
    Some(Command::Clear)
  ));
}

#[test]
fn same_revision_completion_preserves_receipt_and_older_completion_cannot_cross_newer_unresolved() {
  let lease = LeaseState::new();
  let queue = Queue::new();
  let freshness = Duration::from_secs(2);
  let first_receipt = Instant::now();
  let ticket = lease
    .admit_input(
      &queue,
      SilenceIngress::new(41, 7, first_receipt, false, false),
      first_receipt,
      freshness
    )
    .unwrap();
  assert!(matches!(
    lease.record_silence_ingress(
      &queue,
      SilenceIngress::new(41, 7, first_receipt, true, true),
      first_receipt,
      freshness
    ),
    Ok(EnqueueStatus::Queued)
  ));
  assert_eq!(lease.snapshot.lock().unwrap().ingress_received_at, Some(first_receipt));

  lease.heartbeat("same-revision".to_owned(), 1).unwrap();
  assert!(matches!(
    lease.publish_with_candidate_admitted(
      &queue,
      ticket,
      "same-revision".to_owned(),
      1,
      b"completed".to_vec(),
      first_receipt + freshness,
      Some(SilencePermissionCandidate::new(SilenceIngress::new(
        41,
        7,
        first_receipt,
        true,
        true
      ))),
      freshness
    ),
    Ok(EnqueueStatus::Queued)
  ));

  let newer_receipt = Instant::now();
  let newer_ticket = lease
    .admit_input(
      &queue,
      SilenceIngress::new(41, 8, newer_receipt, false, false),
      newer_receipt,
      freshness
    )
    .unwrap();
  assert!(matches!(
    lease.admit_input(
      &queue,
      SilenceIngress::new(41, 7, first_receipt, true, true),
      newer_receipt,
      freshness
    ),
    Err(TransportError::Lifecycle("input admission is stale"))
  ));
  assert!(matches!(
    lease.publish_with_candidate_admitted(
      &queue,
      newer_ticket,
      "same-revision".to_owned(),
      2,
      b"older-completion".to_vec(),
      newer_receipt + freshness,
      Some(SilencePermissionCandidate::new(SilenceIngress::new(
        41,
        7,
        first_receipt,
        true,
        true
      ))),
      freshness
    ),
    Ok(EnqueueStatus::Stale)
  ));
}

#[test]
fn query_first_expiry_enqueues_durable_null_clear() {
  let lease = LeaseState::new();
  let queue = Queue::new();
  let deadline = Instant::now() + Duration::from_millis(25);
  lease.heartbeat("query-first".to_owned(), 1).unwrap();
  lease
    .publish(&queue, "query-first".to_owned(), 1, b"activity".to_vec(), deadline)
    .unwrap();
  let command = queue.take(None, false).unwrap();
  lease.acknowledge_set(&command);
  thread::sleep(Duration::from_millis(35));
  assert_eq!(lease.current_hold_reason_with_queue(&queue), None);
  assert!(matches!(
    queue.take(Some(Duration::from_millis(10)), false),
    Some(Command::Clear)
  ));
}

#[test]
fn dispatch_admission_expiry_enqueues_durable_null_clear() {
  let lease = LeaseState::new();
  let queue = Queue::new();
  let deadline = Instant::now() + Duration::from_millis(25);
  lease.heartbeat("dispatch-expiry".to_owned(), 1).unwrap();
  lease
    .publish(&queue, "dispatch-expiry".to_owned(), 1, b"activity".to_vec(), deadline)
    .unwrap();
  let command = queue.take(None, false).unwrap();
  let generation = command_generation(&command);
  assert!(lease.admit_set_with_queue(&queue, &command, Instant::now()));
  thread::sleep(Duration::from_millis(35));
  assert!(!lease.admission_is_valid_with_queue(&queue, generation, Instant::now()));
  assert!(matches!(
    queue.take(Some(Duration::from_millis(10)), false),
    Some(Command::Clear)
  ));
}

#[test]
fn connector_dispatch_admission_expiry_sends_durable_null_clear() {
  let listener = TcpListener::bind("127.0.0.1:0").unwrap();
  let address = listener.local_addr().unwrap();
  let (done_tx, done_rx) = mpsc::channel();
  let server = thread::spawn(move || {
    let (mut stream, _) = listener.accept().unwrap();
    serve_handshake(&mut stream, false, "100000000000000025");
    let clear = receive_json(&mut stream);
    assert!(clear["args"]["activity"].is_null());
    send_response(&mut stream, &clear);
    let stop_clear = receive_json(&mut stream);
    assert!(stop_clear["args"]["activity"].is_null());
    send_response(&mut stream, &stop_clear);
    done_tx.send(()).unwrap();
  });

  let mut config = TransportConfig::new("100000000000000025");
  config.freshness_lease = Duration::from_millis(50);
  let mut client = DiscordIpc::with_connector(config, move || {
    TcpStream::connect(address).map(|stream| Box::new(stream) as Box<dyn IpcStream>)
  })
  .unwrap();
  let (entered_tx, entered_rx) = mpsc::channel();
  let (release_tx, release_rx) = mpsc::channel();
  *client.lease.dispatch_admission_pause.lock().unwrap() = Some((entered_tx, release_rx));

  client.heartbeat("dispatch-expiry", 1).unwrap();
  retry_busy(|| client.publish(PresenceSample::new("dispatch-expiry", 1, Activity::new("expired")))).unwrap();
  entered_rx.recv_timeout(Duration::from_secs(1)).unwrap();
  thread::sleep(Duration::from_millis(75));
  release_tx.send(()).unwrap();

  wait_for_snapshot(&client, |snapshot| snapshot.clear_ack_count == 1);
  done_rx.recv_timeout(Duration::from_secs(1)).unwrap();
  client.wait_stopped();
  server.join().unwrap();
}

#[test]
fn public_token_and_absence_retain_use_refreshed_bridge_deadline() {
  let mut config = TransportConfig::new("100000000000000024");
  config.freshness_lease = Duration::from_millis(200);
  let freshness = config.freshness_lease;
  let mut stream = Some(ScriptedStream::new(false, false, None));
  let mut client = DiscordIpc::with_connector(config, move || {
    stream
      .take()
      .map(|stream| Box::new(stream) as Box<dyn IpcStream>)
      .ok_or_else(|| io::Error::new(io::ErrorKind::ConnectionRefused, "script exhausted"))
  })
  .unwrap();

  client.heartbeat("bridge-source", 1).unwrap();
  let publication_receipt = Instant::now();
  retry_busy(|| {
    client.publish_with_silence(
      PresenceSample::new("bridge-source", 1, Activity::new("bridge")),
      SilencePermissionCandidate::new(SilenceIngress::new(44, 1, publication_receipt, true, true))
    )
  })
  .unwrap();
  wait_for_snapshot(&client, |snapshot| snapshot.ack_count == 1);
  let generation = client.current_activity_generation().unwrap();
  let original_deadline = client.current_publication_receipt().unwrap().publication_received_at + freshness;

  thread::sleep(Duration::from_millis(100));
  let bridge_receipt = Instant::now();
  retry_busy(|| client.record_silence_ingress(SilenceIngress::new(44, 2, bridge_receipt, true, true))).unwrap();
  assert!(matches!(
    client.refresh_silence_permission(generation, SilenceIngress::new(44, 2, bridge_receipt, true, true)),
    Ok(EnqueueStatus::Queued)
  ));

  let target = original_deadline + Duration::from_millis(10);
  while Instant::now() < target {
    thread::yield_now();
  }
  assert!(Instant::now() < bridge_receipt + freshness);
  let unresolved_receipt = Instant::now();
  retry_busy(|| client.record_silence_ingress(SilenceIngress::new(44, 3, unresolved_receipt, false, false))).unwrap();
  assert_eq!(client.current_activity_generation(), Some(generation));
  assert!(matches!(
    retry_busy(|| client.retain_existing(RetainExistingObservation::new(
      "bridge-source",
      2,
      generation,
      Instant::now()
    ))),
    Ok(EnqueueStatus::Queued)
  ));
  assert_eq!(client.current_hold_reason(), Some(HoldReason::Absence));
  client.clear().unwrap();
  client.wait_stopped();
}

#[test]
fn delayed_pre_deadline_receipt_cannot_start_post_hold_recovery() {
  let lease = LeaseState::new();
  let queue = Queue::new();
  let freshness = Duration::from_millis(30);
  let receipt = Instant::now();
  lease.heartbeat("delayed-receipt".to_owned(), 1).unwrap();
  lease
    .publish_with_candidate(
      &queue,
      "delayed-receipt".to_owned(),
      1,
      b"activity".to_vec(),
      receipt + freshness,
      Some(SilencePermissionCandidate::new(SilenceIngress::new(
        42, 1, receipt, true, true
      ))),
      freshness
    )
    .unwrap();
  let command = queue.take(None, false).unwrap();
  lease.acknowledge_set(&command);
  thread::sleep(freshness + Duration::from_millis(10));
  assert_eq!(lease.expire(Instant::now()), LeaseExpiry::Held);
  let delayed = receipt + Duration::from_millis(5);
  assert!(matches!(
    lease.record_silence_ingress(
      &queue,
      SilenceIngress::new(42, 2, delayed, true, true),
      Instant::now(),
      freshness
    ),
    Ok(EnqueueStatus::Stale)
  ));
  assert!(lease.current_activity_generation().is_none());
  assert!(matches!(
    queue.take(Some(Duration::from_millis(10)), false),
    Some(Command::Clear)
  ));
}

#[test]
fn unresolved_bridge_ingress_expires_at_fixed_refreshed_deadline() {
  let lease = LeaseState::new();
  let queue = Queue::new();
  let freshness = Duration::from_millis(100);
  let publication_receipt = Instant::now();
  lease.heartbeat("fixed-bridge".to_owned(), 1).unwrap();
  lease
    .publish_with_candidate(
      &queue,
      "fixed-bridge".to_owned(),
      1,
      b"activity".to_vec(),
      publication_receipt + freshness,
      Some(SilencePermissionCandidate::new(SilenceIngress::new(
        45,
        1,
        publication_receipt,
        true,
        true
      ))),
      freshness
    )
    .unwrap();
  let command = queue.take(None, false).unwrap();
  lease.acknowledge_set(&command);
  let generation = lease.current_activity_generation().unwrap();

  thread::sleep(Duration::from_millis(30));
  let bridge_receipt = Instant::now();
  lease
    .record_silence_ingress(
      &queue,
      SilenceIngress::new(45, 2, bridge_receipt, true, true),
      bridge_receipt,
      freshness
    )
    .unwrap();
  assert!(matches!(
    lease.refresh_silence_permission(
      &queue,
      generation,
      SilenceIngress::new(45, 2, bridge_receipt, true, true),
      bridge_receipt,
      freshness
    ),
    Ok(EnqueueStatus::Queued)
  ));
  let original_deadline = publication_receipt + freshness;
  while Instant::now() <= original_deadline {
    thread::yield_now();
  }
  assert!(Instant::now() < bridge_receipt + freshness);
  let unresolved_receipt = Instant::now();
  lease
    .record_silence_ingress(
      &queue,
      SilenceIngress::new(45, 3, unresolved_receipt, false, false),
      unresolved_receipt,
      freshness
    )
    .unwrap();
  assert_eq!(lease.current_activity_generation_with_queue(&queue), Some(generation));
  while Instant::now() <= bridge_receipt + freshness {
    thread::yield_now();
  }
  assert_eq!(lease.current_activity_generation_with_queue(&queue), None);
  assert_eq!(lease.current_hold_reason_with_queue(&queue), None);
  assert!(matches!(
    queue.take(Some(Duration::from_millis(10)), false),
    Some(Command::Clear)
  ));
}

#[test]
fn recovery_public_token_can_retain_genuine_absence_before_ready_republication() {
  let lease = LeaseState::new();
  let queue = Queue::new();
  let freshness = Duration::from_millis(40);
  let receipt = Instant::now();
  lease.heartbeat("public-recovery".to_owned(), 1).unwrap();
  lease
    .publish_with_candidate(
      &queue,
      "public-recovery".to_owned(),
      1,
      b"activity".to_vec(),
      receipt + freshness,
      Some(SilencePermissionCandidate::new(SilenceIngress::new(
        43, 1, receipt, true, true
      ))),
      freshness
    )
    .unwrap();
  let command = queue.take(None, false).unwrap();
  lease.acknowledge_set(&command);
  let generation = lease.current_activity_generation().unwrap();
  thread::sleep(freshness + Duration::from_millis(5));
  assert_eq!(lease.expire(Instant::now()), LeaseExpiry::Held);
  let recovery = Instant::now();
  lease
    .record_silence_ingress(
      &queue,
      SilenceIngress::new(43, 2, recovery, true, true),
      recovery,
      freshness
    )
    .unwrap();
  assert_eq!(lease.current_activity_generation(), Some(generation));
  assert!(matches!(
    lease.retain_existing(
      "public-recovery".to_owned(),
      2,
      generation,
      recovery,
      recovery,
      freshness
    ),
    Ok(EnqueueStatus::Queued)
  ));
  assert_eq!(lease.current_hold_reason(), Some(HoldReason::Absence));
}
