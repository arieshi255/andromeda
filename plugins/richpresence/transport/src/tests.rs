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
    Ok(EnqueueStatus::Stale)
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
    assert!(worker_queue.take(None, true).is_none());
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
  client
    .publish(PresenceSample::new(
      "handshake-source",
      1,
      Activity::new("must-not-send")
    ))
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
    client
      .publish(PresenceSample::new("script-source", 7, Activity::new("scripted")))
      .unwrap(),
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
