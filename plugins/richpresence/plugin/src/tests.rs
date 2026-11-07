use super::*;
use andromeda_abi::commands::{
  AnCommandCallback, AnCommandInvocationV1, AnCommandSubscription, AnCommandsV1, COMMANDS_NAMESPACE
};
use andromeda_abi::{AnHeader, AnHostV1, AnPluginV1, AnStatus, AnStr, AnUiV1};
use andromeda_ffxiv_api::data_abi::{
  AN_FFXIV_NO_SUBROW, AN_FFXIV_VALUE_SESTRING_BYTES, AN_FFXIV_VALUE_UNSIGNED8, AN_FFXIV_VALUE_UNSIGNED16,
  AnFfxivDataMetadataV1, AnFfxivDataV1, AnFfxivFieldDescriptorV1, AnFfxivFieldValueV1, AnFfxivRowKeyV1,
  AnFfxivSheetPageV1, FFXIV_DATA_NAMESPACE
};
use andromeda_ffxiv_api::presence_state::{OBSERVATION_KIND_READY, OBSERVATION_PROVENANCE_NATIVE_READY};
use core::ffi::c_void;
use core::mem::size_of;
use serde_json::{Value, json};
use std::collections::VecDeque;
use std::fs;
use std::io::{self, Read, Write};
use std::sync::atomic::{AtomicI32, AtomicU32, AtomicU64, AtomicUsize};
use std::sync::mpsc::{Receiver, Sender, channel};

fn publish_policy_to_sink<S: PresenceSink + ?Sized>(
  config: &PluginConfig,
  reducer: &mut PolicyReducer,
  snapshot: &PresenceSnapshot,
  now: i64,
  sink: &mut S,
  publish_gate: &mut PublishGate,
  clear_diagnostics: &mut ClearDiagnostics
) -> String {
  publish_policy_to_sink_with_admission(
    config,
    reducer,
    snapshot,
    now,
    sink,
    publish_gate,
    None,
    None,
    clear_diagnostics
  )
}

#[derive(Default)]
struct FixtureMetadata;

impl MetadataProvider for FixtureMetadata {
  fn world(&mut self, id: u32) -> core::result::Result<WorldInfo, DataClientError> {
    Ok(WorldInfo {
      id,
      name: "Fixture World".to_owned(),
      data_center_id: 1,
      data_center_name: "Fixture DC".to_owned()
    })
  }

  fn territory(&mut self, id: u32) -> core::result::Result<TerritoryInfo, DataClientError> {
    Ok(TerritoryInfo {
      id,
      name: "Fixture Territory".to_owned(),
      place_name: "Fixture Place".to_owned(),
      loading_image_id: 7
    })
  }

  fn class_job(&mut self, id: u32) -> core::result::Result<ClassJobInfo, DataClientError> {
    Ok(ClassJobInfo {
      id,
      name: "Fixture Job".to_owned(),
      abbreviation: "FJ".to_owned()
    })
  }

  fn online_status(&mut self, id: u32) -> core::result::Result<OnlineStatusInfo, DataClientError> {
    Ok(OnlineStatusInfo {
      id,
      name: "Online".to_owned()
    })
  }
}

struct RecordingSink {
  published: Vec<PresenceSample>,
  clears: usize
}

impl RecordingSink {
  fn new() -> Self {
    Self {
      published: Vec::new(),
      clears: 0
    }
  }
}

impl PresenceSink for RecordingSink {
  fn heartbeat(&mut self, _sequence: u64) -> core::result::Result<EnqueueStatus, TransportFailure> {
    Ok(EnqueueStatus::Queued)
  }

  fn publish(&mut self, sample: PresenceSample) -> core::result::Result<EnqueueStatus, TransportFailure> {
    self.published.push(sample);
    Ok(EnqueueStatus::Queued)
  }

  fn clear(&mut self) -> core::result::Result<EnqueueStatus, TransportFailure> {
    self.clears += 1;
    Ok(EnqueueStatus::Queued)
  }
}

struct RevocationStream {
  inbound: VecDeque<u8>,
  frame: Vec<u8>,
  commands: Arc<Mutex<Vec<Value>>>
}

impl RevocationStream {
  fn new(commands: Arc<Mutex<Vec<Value>>>) -> Self {
    Self {
      inbound: VecDeque::new(),
      frame: Vec::new(),
      commands
    }
  }

  fn respond(&mut self, opcode: u32, payload: &[u8]) -> io::Result<()> {
    let request: Value = serde_json::from_slice(payload).unwrap_or(Value::Null);
    let response = if opcode == andromeda_richpresence_transport::OP_HANDSHAKE {
      json!({"evt": "READY", "data": {}, "nonce": Value::Null})
    } else {
      self.commands.lock().unwrap().push(request.clone());
      json!({"evt": Value::Null, "data": {}, "nonce": request["nonce"].clone()})
    };
    let bytes = serde_json::to_vec(&response).map_err(io::Error::other)?;
    let mut encoded = Vec::new();
    andromeda_richpresence_transport::write_frame(
      &mut encoded,
      andromeda_richpresence_transport::OP_FRAME,
      &bytes,
      andromeda_richpresence_transport::HARD_MAX_PAYLOAD_BYTES
    )
    .map_err(io::Error::other)?;
    self.inbound.extend(encoded);
    Ok(())
  }
}

impl Read for RevocationStream {
  fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
    if self.inbound.is_empty() {
      return Err(io::Error::new(io::ErrorKind::WouldBlock, "response pending"));
    }
    let count = bytes.len().min(self.inbound.len());
    for byte in bytes.iter_mut().take(count) {
      *byte = self.inbound.pop_front().unwrap();
    }
    Ok(count)
  }
}

impl Write for RevocationStream {
  fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
    self.frame.extend_from_slice(bytes);
    loop {
      if self.frame.len() < 8 {
        break;
      }
      let length = u32::from_le_bytes(self.frame[4..8].try_into().unwrap()) as usize;
      if self.frame.len() < 8 + length {
        break;
      }
      let opcode = u32::from_le_bytes(self.frame[..4].try_into().unwrap());
      let payload = self.frame[8..8 + length].to_vec();
      self.frame.drain(..8 + length);
      self.respond(opcode, &payload)?;
    }
    Ok(bytes.len())
  }

  fn flush(&mut self) -> io::Result<()> {
    Ok(())
  }
}

struct FailingSink {
  fail_at: &'static str,
  published: usize
}

impl PresenceSink for FailingSink {
  fn heartbeat(&mut self, _sequence: u64) -> core::result::Result<EnqueueStatus, TransportFailure> {
    if self.fail_at == "heartbeat" {
      Err(TransportFailure::Io)
    } else {
      Ok(EnqueueStatus::Queued)
    }
  }

  fn publish(&mut self, _sample: PresenceSample) -> core::result::Result<EnqueueStatus, TransportFailure> {
    if self.fail_at == "publish" {
      Err(TransportFailure::Io)
    } else {
      self.published += 1;
      Ok(EnqueueStatus::Queued)
    }
  }

  fn clear(&mut self) -> core::result::Result<EnqueueStatus, TransportFailure> {
    Ok(EnqueueStatus::Queued)
  }
}

struct SchemaFailureMetadata;

impl MetadataProvider for SchemaFailureMetadata {
  fn world(&mut self, _id: u32) -> core::result::Result<WorldInfo, DataClientError> {
    Err(DataClientError::Schema)
  }

  fn territory(&mut self, _id: u32) -> core::result::Result<TerritoryInfo, DataClientError> {
    Err(DataClientError::Schema)
  }

  fn class_job(&mut self, _id: u32) -> core::result::Result<ClassJobInfo, DataClientError> {
    Err(DataClientError::Schema)
  }

  fn online_status(&mut self, _id: u32) -> core::result::Result<OnlineStatusInfo, DataClientError> {
    Err(DataClientError::Schema)
  }
}

struct MissingRowMetadata;

impl MetadataProvider for MissingRowMetadata {
  fn world(&mut self, _id: u32) -> core::result::Result<WorldInfo, DataClientError> {
    Err(DataClientError::MissingRow)
  }

  fn territory(&mut self, _id: u32) -> core::result::Result<TerritoryInfo, DataClientError> {
    Err(DataClientError::MissingRow)
  }

  fn class_job(&mut self, _id: u32) -> core::result::Result<ClassJobInfo, DataClientError> {
    Err(DataClientError::MissingRow)
  }

  fn online_status(&mut self, _id: u32) -> core::result::Result<OnlineStatusInfo, DataClientError> {
    Err(DataClientError::MissingRow)
  }
}

struct TerritoryMissingRowMetadata;

impl MetadataProvider for TerritoryMissingRowMetadata {
  fn world(&mut self, id: u32) -> core::result::Result<WorldInfo, DataClientError> {
    FixtureMetadata::default().world(id)
  }

  fn territory(&mut self, _id: u32) -> core::result::Result<TerritoryInfo, DataClientError> {
    Err(DataClientError::MissingRow)
  }

  fn class_job(&mut self, id: u32) -> core::result::Result<ClassJobInfo, DataClientError> {
    FixtureMetadata::default().class_job(id)
  }

  fn online_status(&mut self, id: u32) -> core::result::Result<OnlineStatusInfo, DataClientError> {
    FixtureMetadata::default().online_status(id)
  }
}

struct PlaceNameJoinMetadata;

impl MetadataProvider for PlaceNameJoinMetadata {
  fn world(&mut self, id: u32) -> core::result::Result<WorldInfo, DataClientError> {
    FixtureMetadata::default().world(id)
  }

  fn territory(&mut self, _id: u32) -> core::result::Result<TerritoryInfo, DataClientError> {
    Err(DataClientError::MissingJoin)
  }

  fn class_job(&mut self, id: u32) -> core::result::Result<ClassJobInfo, DataClientError> {
    FixtureMetadata::default().class_job(id)
  }

  fn online_status(&mut self, id: u32) -> core::result::Result<OnlineStatusInfo, DataClientError> {
    FixtureMetadata::default().online_status(id)
  }
}

struct TerritoryExceptionMetadata {
  mode: Arc<AtomicI32>
}

impl MetadataProvider for TerritoryExceptionMetadata {
  fn world(&mut self, id: u32) -> core::result::Result<WorldInfo, DataClientError> {
    FixtureMetadata::default().world(id)
  }

  fn territory(&mut self, id: u32) -> core::result::Result<TerritoryInfo, DataClientError> {
    match self.mode.load(Ordering::Acquire) {
      1 | 5 | 6 => Err(DataClientError::MissingRow),
      2 => Err(DataClientError::Status(andromeda_abi::AN_STATUS_NOT_FOUND)),
      3 => Err(DataClientError::MissingJoin),
      4 => Err(DataClientError::Schema),
      _ => FixtureMetadata::default().territory(id)
    }
  }

  fn class_job(&mut self, id: u32) -> core::result::Result<ClassJobInfo, DataClientError> {
    if self.mode.load(Ordering::Acquire) == 5 {
      Err(DataClientError::MissingRow)
    } else {
      FixtureMetadata::default().class_job(id)
    }
  }

  fn online_status(&mut self, id: u32) -> core::result::Result<OnlineStatusInfo, DataClientError> {
    if self.mode.load(Ordering::Acquire) == 6 {
      Err(DataClientError::MissingRow)
    } else {
      FixtureMetadata::default().online_status(id)
    }
  }
}

struct InjectedLog {
  published: Vec<PresenceSample>,
  clears: usize,
  transport: TransportSnapshot
}

struct InjectedSink {
  log: Arc<Mutex<InjectedLog>>
}

impl PresenceSink for InjectedSink {
  fn heartbeat(&mut self, _sequence: u64) -> core::result::Result<EnqueueStatus, TransportFailure> {
    if FAKE_HEARTBEAT_FAIL.load(Ordering::Acquire) {
      return Err(TransportFailure::Io);
    }
    FAKE_HEARTBEATS.fetch_add(1, Ordering::AcqRel);
    let mut log = self.log.lock().unwrap();
    log.transport.stage = TransportStage::Ready;
    log.transport.last_heartbeat = Some(EnqueueStatus::Queued);
    Ok(EnqueueStatus::Queued)
  }

  fn publish(&mut self, sample: PresenceSample) -> core::result::Result<EnqueueStatus, TransportFailure> {
    let mut log = self.log.lock().unwrap();
    log.published.push(sample.clone());
    log.transport.stage = TransportStage::CommandAck;
    log.transport.last_publish = Some(EnqueueStatus::Queued);
    log.transport.last_ack_sequence = Some(sample.sequence);
    log.transport.ack_count += 1;
    Ok(EnqueueStatus::Queued)
  }

  fn current_activity_generation(&self) -> Option<ActivityGeneration> {
    // The injected sink does not speak Discord. The opaque token is only
    // carried through the retain path; this zero token is never passed to the
    // real transport.
    FAKE_ACKED
      .load(Ordering::Acquire)
      .then(|| unsafe { core::mem::zeroed() })
  }

  fn current_hold_reason(&self) -> Option<andromeda_richpresence_transport::HoldReason> {
    FAKE_RETAIN_GENERATION
      .load(Ordering::Acquire)
      .then_some(andromeda_richpresence_transport::HoldReason::Absence)
  }

  fn retain_existing(
    &mut self,
    _observation: RetainExistingObservation
  ) -> core::result::Result<EnqueueStatus, TransportFailure> {
    if FAKE_RETAIN_STALE.load(Ordering::Acquire) {
      return Ok(EnqueueStatus::Stale);
    }
    FAKE_RETAIN_SEQUENCE.store(_observation.sequence, Ordering::Release);
    FAKE_RETAIN_RECEIPT_AGE.store(
      _observation.received_at.elapsed().as_millis().min(u64::MAX as u128) as u64,
      Ordering::Release
    );
    FAKE_RETAIN_GENERATION.store(true, Ordering::Release);
    FAKE_RETAINS.fetch_add(1, Ordering::AcqRel);
    Ok(EnqueueStatus::Queued)
  }

  fn clear(&mut self) -> core::result::Result<EnqueueStatus, TransportFailure> {
    let mut log = self.log.lock().unwrap();
    log.clears += 1;
    log.transport.stage = TransportStage::CommandAck;
    log.transport.ack_count += 1;
    log.transport.clear_ack_count += 1;
    Ok(EnqueueStatus::Queued)
  }

  fn status_snapshot(&self) -> Option<TransportSnapshot> {
    Some(self.log.lock().unwrap().transport)
  }
}

struct AdmissionInjectedSink {
  transport: DiscordIpc,
  log: Arc<Mutex<InjectedLog>>,
  last_generation: Mutex<Option<ActivityGeneration>>,
  commands: Arc<Mutex<Vec<Value>>>
}

impl PresenceSink for AdmissionInjectedSink {
  fn supports_silence_admission(&self) -> bool {
    true
  }

  fn heartbeat(&mut self, sequence: u64) -> core::result::Result<EnqueueStatus, TransportFailure> {
    FAKE_HEARTBEATS.fetch_add(1, Ordering::AcqRel);
    self
      .transport
      .heartbeat(SOURCE, sequence)
      .map_err(|error| classify_transport_error(&error))
  }

  fn publish(&mut self, sample: PresenceSample) -> core::result::Result<EnqueueStatus, TransportFailure> {
    let result = self
      .transport
      .publish(sample.clone())
      .map_err(|error| classify_transport_error(&error));
    if result.is_ok() {
      let mut log = self.log.lock().unwrap();
      log.published.push(sample);
      log.transport.last_ack_sequence = log.published.last().map(|sample| sample.sequence);
      log.transport.ack_count += 1;
      log.transport.stage = TransportStage::CommandAck;
    }
    result
  }

  fn clear(&mut self) -> core::result::Result<EnqueueStatus, TransportFailure> {
    let result = self.transport.clear().map_err(|error| classify_transport_error(&error));
    if result.is_ok() {
      self.last_generation.lock().unwrap().take();
      let mut log = self.log.lock().unwrap();
      log.clears += 1;
      log.transport.clear_ack_count += 1;
    }
    result
  }

  fn current_activity_generation(&self) -> Option<ActivityGeneration> {
    FAKE_ACKED
      .load(Ordering::Acquire)
      .then(|| self.transport.current_activity_generation())
      .flatten()
  }

  fn current_publication_receipt(&self) -> Option<PublicationReceipt> {
    self.transport.current_publication_receipt()
  }

  fn current_hold_reason(&self) -> Option<andromeda_richpresence_transport::HoldReason> {
    self.transport.current_hold_reason()
  }

  fn record_silence_ingress(
    &mut self,
    ingress: SilenceIngress
  ) -> core::result::Result<EnqueueStatus, TransportFailure> {
    self
      .transport
      .record_silence_ingress(ingress)
      .map_err(|error| classify_transport_error(&error))
  }

  fn admit_input(&mut self, ingress: SilenceIngress) -> core::result::Result<InputAdmissionTicket, TransportFailure> {
    self
      .transport
      .admit_input(ingress)
      .map_err(|error| classify_transport_error(&error))
  }

  fn publish_with_admission_and_silence(
    &mut self,
    ticket: InputAdmissionTicket,
    sample: PresenceSample,
    candidate: Option<SilencePermissionCandidate>
  ) -> core::result::Result<EnqueueStatus, TransportFailure> {
    let result = self
      .transport
      .publish_with_admission_and_silence(ticket, sample.clone(), candidate)
      .map_err(|error| classify_transport_error(&error));
    if result.is_ok() {
      let mut log = self.log.lock().unwrap();
      log.published.push(sample);
      log.transport.ack_count += 1;
      log.transport.stage = TransportStage::CommandAck;
    }
    result
  }

  fn refresh_silence_permission(
    &mut self,
    generation: ActivityGeneration,
    ingress: SilenceIngress
  ) -> core::result::Result<EnqueueStatus, TransportFailure> {
    self
      .transport
      .refresh_silence_permission(generation, ingress)
      .map_err(|error| classify_transport_error(&error))
  }

  fn revocation_handle(&self) -> Option<RevocationHandle> {
    Some(self.transport.revocation_handle())
  }

  fn retain_existing(
    &mut self,
    observation: RetainExistingObservation
  ) -> core::result::Result<EnqueueStatus, TransportFailure> {
    if FAKE_RETAIN_STALE.load(Ordering::Acquire) {
      return Ok(EnqueueStatus::Stale);
    }
    FAKE_RETAINS.fetch_add(1, Ordering::AcqRel);
    self
      .transport
      .retain_existing(observation)
      .map_err(|error| classify_transport_error(&error))
  }

  fn status_snapshot(&self) -> Option<TransportSnapshot> {
    let snapshot = self.transport.status_snapshot();
    let generation = self.transport.current_activity_generation();
    let clear_commands = self
      .commands
      .lock()
      .unwrap()
      .iter()
      .filter(|command| command["args"]["activity"].is_null())
      .count();
    if let Ok(mut log) = self.log.lock() {
      log.clears = log.clears.max(clear_commands);
      if generation.is_none() && self.last_generation.lock().unwrap().take().is_some() {
        log.clears += 1;
      } else if let Some(generation) = generation {
        *self.last_generation.lock().unwrap() = Some(generation);
      }
      log.transport = snapshot;
    }
    Some(snapshot)
  }

  fn stop(&mut self) {
    let _ = self.transport.stop();
  }
}

struct MetadataGate {
  block_next: AtomicBool,
  started: Mutex<Option<Sender<()>>>,
  release: Mutex<Option<Receiver<()>>>
}

struct BlockingMetadata {
  inner: FixtureMetadata,
  gate: Arc<MetadataGate>
}

impl MetadataProvider for BlockingMetadata {
  fn world(&mut self, id: u32) -> core::result::Result<WorldInfo, DataClientError> {
    if self.gate.block_next.swap(false, Ordering::AcqRel) {
      if let Some(sender) = self.gate.started.lock().unwrap().take() {
        let _ = sender.send(());
      }
      if let Some(receiver) = self.gate.release.lock().unwrap().take() {
        let _ = receiver.recv_timeout(Duration::from_secs(5));
      }
    }
    self.inner.world(id)
  }

  fn territory(&mut self, id: u32) -> core::result::Result<TerritoryInfo, DataClientError> {
    self.inner.territory(id)
  }

  fn class_job(&mut self, id: u32) -> core::result::Result<ClassJobInfo, DataClientError> {
    self.inner.class_job(id)
  }

  fn online_status(&mut self, id: u32) -> core::result::Result<OnlineStatusInfo, DataClientError> {
    self.inner.online_status(id)
  }
}

struct InjectedBackend {
  log: Arc<Mutex<InjectedLog>>,
  gate: Arc<MetadataGate>
}

struct TerritoryExceptionBackend {
  log: Arc<Mutex<InjectedLog>>,
  mode: Arc<AtomicI32>
}

impl WorkerBackend for TerritoryExceptionBackend {
  fn open_metadata(&mut self, _language: u32) -> core::result::Result<Box<dyn MetadataProvider>, MetadataOpenFailure> {
    Ok(Box::new(TerritoryExceptionMetadata {
      mode: Arc::clone(&self.mode)
    }))
  }

  fn open_transport(
    &mut self,
    _config: TransportConfig
  ) -> core::result::Result<Box<dyn PresenceSink>, TransportFailure> {
    Ok(Box::new(InjectedSink {
      log: Arc::clone(&self.log)
    }))
  }
}

impl WorkerBackend for InjectedBackend {
  fn open_metadata(&mut self, _language: u32) -> core::result::Result<Box<dyn MetadataProvider>, MetadataOpenFailure> {
    Ok(Box::new(BlockingMetadata {
      inner: FixtureMetadata::default(),
      gate: Arc::clone(&self.gate)
    }))
  }

  fn open_transport(
    &mut self,
    _config: TransportConfig
  ) -> core::result::Result<Box<dyn PresenceSink>, TransportFailure> {
    Ok(Box::new(InjectedSink {
      log: Arc::clone(&self.log)
    }))
  }
}

struct RevocationBackend {
  gate: Arc<MetadataGate>,
  commands: Arc<Mutex<Vec<Value>>>
}

impl WorkerBackend for RevocationBackend {
  fn open_metadata(&mut self, _language: u32) -> core::result::Result<Box<dyn MetadataProvider>, MetadataOpenFailure> {
    Ok(Box::new(BlockingMetadata {
      inner: FixtureMetadata::default(),
      gate: Arc::clone(&self.gate)
    }))
  }

  fn open_transport(
    &mut self,
    config: TransportConfig
  ) -> core::result::Result<Box<dyn PresenceSink>, TransportFailure> {
    let commands = Arc::clone(&self.commands);
    DiscordIpc::with_connector(config, move || {
      Ok(Box::new(RevocationStream::new(Arc::clone(&commands))) as Box<dyn andromeda_richpresence_transport::IpcStream>)
    })
    .map(|transport| Box::new(OwnedIpcSink { transport }) as Box<dyn PresenceSink>)
    .map_err(|error| classify_transport_error(&error))
  }
}

struct CopiedBackend {
  capability: DataCapability,
  log: Arc<Mutex<InjectedLog>>
}

impl WorkerBackend for CopiedBackend {
  fn open_metadata(&mut self, language: u32) -> core::result::Result<Box<dyn MetadataProvider>, MetadataOpenFailure> {
    DataClient::discover(self.capability, language)
      .map(|client| Box::new(client) as Box<dyn MetadataProvider>)
      .map_err(MetadataOpenFailure::Unavailable)
  }

  fn open_transport(
    &mut self,
    _config: TransportConfig
  ) -> core::result::Result<Box<dyn PresenceSink>, TransportFailure> {
    Ok(Box::new(InjectedSink {
      log: Arc::clone(&self.log)
    }))
  }
}

fn injected_test_backend() -> Box<dyn WorkerBackend> {
  Box::new(InjectedBackend {
    log: Arc::new(Mutex::new(InjectedLog {
      published: Vec::new(),
      clears: 0,
      transport: TransportSnapshot {
        stage: TransportStage::Ready,
        last_ack_sequence: None,
        ack_count: 0,
        lease_expiry_count: 0,
        clear_ack_count: 0,
        last_heartbeat: None,
        last_publish: None
      }
    })),
    gate: Arc::new(MetadataGate {
      block_next: AtomicBool::new(false),
      started: Mutex::new(None),
      release: Mutex::new(None)
    })
  })
}

static FAKE_STATUS: AtomicI32 = AtomicI32::new(AN_OK);
static FAKE_ABSENCE: AtomicBool = AtomicBool::new(false);
static FAKE_SEQUENCE: AtomicU64 = AtomicU64::new(1);
static FAKE_AGE: AtomicU64 = AtomicU64::new(0);
static FAKE_OWNER: AtomicU64 = AtomicU64::new(4);
static FAKE_CONTINUITY: AtomicU64 = AtomicU64::new(2);
static FAKE_NAME_BOB: AtomicBool = AtomicBool::new(false);
static FAKE_HEARTBEATS: AtomicUsize = AtomicUsize::new(0);
static FAKE_RETAINS: AtomicUsize = AtomicUsize::new(0);
static FAKE_ACKED: AtomicBool = AtomicBool::new(true);
static FAKE_HEARTBEAT_FAIL: AtomicBool = AtomicBool::new(false);
static FAKE_RETAIN_STALE: AtomicBool = AtomicBool::new(false);
static FAKE_RETAIN_SEQUENCE: AtomicU64 = AtomicU64::new(0);
static FAKE_RETAIN_RECEIPT_AGE: AtomicU64 = AtomicU64::new(0);
static FAKE_RETAIN_GENERATION: AtomicBool = AtomicBool::new(false);
static FAKE_PANEL_CALLS: AtomicU64 = AtomicU64::new(0);
static FAKE_TITLEBAR_CLOSE: AtomicBool = AtomicBool::new(false);
static FAKE_SAVE_CLICKED: AtomicBool = AtomicBool::new(false);
static FAKE_SAVE_CLICKS: AtomicU64 = AtomicU64::new(0);
static FAKE_COMMAND_CALLBACK: AtomicUsize = AtomicUsize::new(0);
static FAKE_COMMAND_USERDATA: AtomicUsize = AtomicUsize::new(0);
static E2E_LOCK: Mutex<()> = Mutex::new(());

unsafe extern "C" fn fake_snapshot(
  _context: *mut c_void,
  output: *mut AnFfxivPresenceStateV1,
  capacity: u32
) -> AnStatus {
  if output.is_null() || capacity < size_of::<AnFfxivPresenceStateV1>() as u32 {
    return andromeda_abi::AN_STATUS_INVALID_ARGUMENT;
  }
  let mut state = AnFfxivPresenceStateV1::default();
  state.header = AnHeader {
    struct_size: size_of::<AnFfxivPresenceStateV1>() as u32,
    major: PRESENCE_STATE_ABI_MAJOR,
    minor: PRESENCE_STATE_ABI_MINOR
  };
  state.flags = FLAG_PRODUCER_READY | FLAG_STATE_KNOWN | FLAG_CHARACTER_CONTINUITY;
  state.observation_kind = OBSERVATION_KIND_READY;
  state.observation_provenance = OBSERVATION_PROVENANCE_NATIVE_READY;
  state.known = KNOWN_CHARACTER_NAME |
    // The positive fixture has an observed empty FC tag. An absent known bit
    // now correctly remains unknown and cannot satisfy the strict {fc} tag.
    KNOWN_FREE_COMPANY_TAG |
    KNOWN_TERRITORY |
    KNOWN_LEVEL |
    KNOWN_CURRENT_WORLD |
    KNOWN_HOME_WORLD |
    KNOWN_JOB |
    KNOWN_ONLINE_STATUS_ID |
    KNOWN_CONDITIONS |
    KNOWN_ONLINE |
    KNOWN_LOADING;
  state.sample_sequence = FAKE_SEQUENCE.load(Ordering::Acquire);
  state.sample_age_millis = FAKE_AGE.load(Ordering::Acquire);
  state.owner_generation = FAKE_OWNER.load(Ordering::Acquire);
  state.continuity_epoch = FAKE_CONTINUITY.load(Ordering::Acquire);
  if FAKE_NAME_BOB.load(Ordering::Acquire) {
    state.character_name[..3].copy_from_slice(b"Bob");
  } else {
    state.character_name[..5].copy_from_slice(b"Alice");
  }
  state.level = 100;
  state.current_world_id = 1;
  state.home_world_id = 1;
  state.job_id = 1;
  state.online_status_id = 17;
  state.online_state = ONLINE_ONLINE;
  state.loading_state = LOADING_LOADED;
  if FAKE_ABSENCE.load(Ordering::Acquire) {
    state.flags = FLAG_PRODUCER_READY | FLAG_LOCAL_CHARACTER_ABSENT;
    state.observation_kind = OBSERVATION_KIND_LOCAL_CHARACTER_ABSENT;
    state.observation_provenance = OBSERVATION_PROVENANCE_LOGGED_IN_LOCAL_CHARACTER_MISSING;
    state.known = 0;
    state.content_id = 0;
    state.character_name.fill(0);
    state.free_company_tag.fill(0);
    state.current_world_id = 0;
    state.home_world_id = 0;
    state.job_id = 0;
    state.level = 0;
    state.online_status_id = 0;
    state.online_state = 0;
    state.loading_state = 0;
    state.territory_id = 0;
    state.map_id = 0;
    state.party_count = 0;
    state.party_known = 0;
    state.housing_ward = 0;
    state.public_instance_id = 0;
    state.condition_flags.fill(0);
  }
  unsafe { *output = state };
  if FAKE_ABSENCE.load(Ordering::Acquire) {
    AN_STATUS_NOT_READY
  } else {
    FAKE_STATUS.load(Ordering::Acquire)
  }
}

unsafe extern "C" fn positive_snapshot(
  context: *mut c_void,
  output: *mut AnFfxivPresenceStateV1,
  capacity: u32
) -> AnStatus {
  let _ = unsafe { fake_snapshot(context, output, capacity) };
  AN_OK
}

unsafe extern "C" fn fake_data_metadata(
  _context: *mut c_void,
  _generation: u64,
  _metadata: *mut andromeda_ffxiv_api::data_abi::AnFfxivDataMetadataV1,
  _metadata_capacity: u32,
  _bytes: *mut u8,
  _bytes_capacity: u64,
  _count: *mut u32,
  _required: *mut u64
) -> AnStatus {
  andromeda_abi::AN_STATUS_NOT_READY
}

unsafe extern "C" fn fake_data_sheet_names(
  _context: *mut c_void,
  _generation: u64,
  _page: u32,
  _limit: u32,
  _names: *mut andromeda_ffxiv_api::data_abi::AnFfxivSheetNameV1,
  _names_capacity: u32,
  _bytes: *mut u8,
  _bytes_capacity: u64,
  _count: *mut u32,
  _required: *mut u64
) -> AnStatus {
  andromeda_abi::AN_STATUS_NOT_READY
}

unsafe extern "C" fn fake_data_fields(
  _context: *mut c_void,
  _generation: u64,
  _sheet: AnStr,
  _fields: *mut andromeda_ffxiv_api::data_abi::AnFfxivFieldDescriptorV1,
  _field_capacity: u32,
  _bytes: *mut u8,
  _bytes_capacity: u64,
  _count: *mut u32,
  _required: *mut u64
) -> AnStatus {
  andromeda_abi::AN_STATUS_NOT_READY
}

unsafe extern "C" fn fake_data_keys(
  _context: *mut c_void,
  _generation: u64,
  _sheet: AnStr,
  _language: u32,
  _page: u32,
  _offset: u32,
  _limit: u32,
  _keys: *mut andromeda_ffxiv_api::data_abi::AnFfxivRowKeyV1,
  _key_capacity: u32,
  _count: *mut u32
) -> AnStatus {
  andromeda_abi::AN_STATUS_NOT_READY
}

unsafe extern "C" fn fake_data_values(
  _context: *mut c_void,
  _generation: u64,
  _sheet: AnStr,
  _language: u32,
  _row_id: u32,
  _subrow_id: u32,
  _values: *mut andromeda_ffxiv_api::data_abi::AnFfxivFieldValueV1,
  _value_capacity: u32,
  _bytes: *mut u8,
  _bytes_capacity: u64,
  _count: *mut u32,
  _required: *mut u64
) -> AnStatus {
  andromeda_abi::AN_STATUS_NOT_READY
}

unsafe extern "C" fn fake_data_sheet_info(
  _context: *mut c_void,
  _generation: u64,
  _sheet: AnStr,
  _offset: u32,
  _limit: u32,
  _pages: *mut andromeda_ffxiv_api::data_abi::AnFfxivSheetPageV1,
  _page_capacity: u32,
  _languages: *mut u8,
  _language_capacity: u32,
  _page_count: *mut u32,
  _language_count: *mut u32,
  _total_page_count: *mut u32
) -> AnStatus {
  andromeda_abi::AN_STATUS_NOT_READY
}

static FAKE_DATA: AnFfxivDataV1 = AnFfxivDataV1 {
  header: AnHeader {
    struct_size: size_of::<AnFfxivDataV1>() as u32,
    major: 1,
    minor: andromeda_ffxiv_api::data_abi::FFXIV_DATA_MINOR
  },
  metadata: Some(fake_data_metadata),
  sheet_names: Some(fake_data_sheet_names),
  field_descriptors: Some(fake_data_fields),
  row_keys: Some(fake_data_keys),
  row_values: Some(fake_data_values),
  sheet_info: Some(fake_data_sheet_info)
};

// A worker-level copied-table fixture.  Its values deliberately use different
// join IDs so a client that silently substitutes a row cannot pass.
static COPY_MODE: AtomicI32 = AtomicI32::new(0);
static COPY_METADATA_CALLS: AtomicU64 = AtomicU64::new(0);
static COPY_WORLD_ROWS: AtomicU64 = AtomicU64::new(0);
static COPY_DC_ROW: AtomicU32 = AtomicU32::new(0);
static COPY_PLACE_ROW: AtomicU32 = AtomicU32::new(0);
const COPY_MANIFEST: &[u8] = b"f45417d85743fec614c95a398ce802bd437eaa90577c0a44f3a7aeca9259fa8f";

fn copy_mode() -> i32 {
  COPY_MODE.load(Ordering::Acquire)
}

fn copy_sheet(sheet: AnStr) -> &'static str {
  let bytes = unsafe { std::slice::from_raw_parts(sheet.ptr, sheet.len as usize) };
  match bytes {
    b"World" => "World",
    b"WorldDCGroupType" => "WorldDCGroupType",
    b"TerritoryType" => "TerritoryType",
    b"PlaceName" => "PlaceName",
    b"ClassJob" => "ClassJob",
    b"OnlineStatus" => "OnlineStatus",
    _ => ""
  }
}

unsafe extern "C" fn copied_metadata(
  _context: *mut c_void,
  _generation: u64,
  output: *mut AnFfxivDataMetadataV1,
  capacity: u32,
  bytes: *mut u8,
  byte_capacity: u64,
  count: *mut u32,
  required: *mut u64
) -> AnStatus {
  COPY_METADATA_CALLS.fetch_add(1, Ordering::AcqRel);
  if copy_mode() == 2 {
    return andromeda_abi::AN_STATUS_REVOKED;
  }
  if copy_mode() == 5 {
    return andromeda_abi::AN_STATUS_STALE;
  }
  let revision = b"fixture-revision";
  let profile = b"fixture-profile";
  let total = COPY_MANIFEST.len() + revision.len() + profile.len();
  unsafe {
    *count = 1;
    *required = total as u64;
  }
  if output.is_null() || bytes.is_null() || capacity < 1 || byte_capacity < total as u64 {
    return andromeda_abi::AN_STATUS_BUFFER_TOO_SMALL;
  }
  let schema_end = COPY_MANIFEST.len();
  let revision_end = schema_end + revision.len();
  unsafe {
    std::ptr::copy_nonoverlapping(COPY_MANIFEST.as_ptr(), bytes, schema_end);
    std::ptr::copy_nonoverlapping(revision.as_ptr(), bytes.add(schema_end), revision.len());
    std::ptr::copy_nonoverlapping(profile.as_ptr(), bytes.add(revision_end), profile.len());
    *output = AnFfxivDataMetadataV1 {
      generation: 1,
      schema_major: if copy_mode() == 3 { 9 } else { 1 },
      schema_minor: 0,
      flags: 0,
      reserved: 0,
      sheet_count: 6,
      schema_id_offset: 0,
      schema_id_len: schema_end as u64,
      data_revision_offset: schema_end as u64,
      data_revision_len: revision.len() as u64,
      profile_id_offset: revision_end as u64,
      profile_id_len: profile.len() as u64
    };
  }
  AN_OK
}

fn copied_descriptors(sheet: &str) -> &'static [(&'static str, u32, u32)] {
  match sheet {
    "World" => &[
      ("name", 1, AN_FFXIV_VALUE_SESTRING_BYTES),
      ("data_center", 4, AN_FFXIV_VALUE_UNSIGNED8)
    ],
    "WorldDCGroupType" => &[("name", 0, AN_FFXIV_VALUE_SESTRING_BYTES)],
    "TerritoryType" => &[
      ("name", 0, AN_FFXIV_VALUE_SESTRING_BYTES),
      ("place_name", 5, AN_FFXIV_VALUE_UNSIGNED16),
      ("loading_image", 7, AN_FFXIV_VALUE_UNSIGNED8)
    ],
    "PlaceName" => &[("name", 0, AN_FFXIV_VALUE_SESTRING_BYTES)],
    "ClassJob" => &[
      ("name", 0, AN_FFXIV_VALUE_SESTRING_BYTES),
      ("abbreviation", 1, AN_FFXIV_VALUE_SESTRING_BYTES)
    ],
    "OnlineStatus" => &[("name", 6, AN_FFXIV_VALUE_SESTRING_BYTES)],
    _ => &[]
  }
}

unsafe extern "C" fn copied_fields(
  _context: *mut c_void,
  _generation: u64,
  sheet: AnStr,
  fields: *mut AnFfxivFieldDescriptorV1,
  field_capacity: u32,
  bytes: *mut u8,
  byte_capacity: u64,
  count: *mut u32,
  required: *mut u64
) -> AnStatus {
  if copy_mode() == 2 {
    return andromeda_abi::AN_STATUS_REVOKED;
  }
  if copy_mode() == 5 {
    return andromeda_abi::AN_STATUS_STALE;
  }
  let descriptors = copied_descriptors(copy_sheet(sheet));
  let bytes_required: usize = descriptors.iter().map(|(name, _, _)| name.len()).sum();
  unsafe {
    *count = descriptors.len() as u32;
    *required = bytes_required as u64;
  }
  if fields.is_null() ||
    bytes.is_null() ||
    field_capacity < descriptors.len() as u32 ||
    byte_capacity < bytes_required as u64
  {
    return andromeda_abi::AN_STATUS_BUFFER_TOO_SMALL;
  }
  let mut offset = 0usize;
  for (slot, (name, ordinal, kind)) in descriptors.iter().enumerate() {
    unsafe {
      *fields.add(slot) = AnFfxivFieldDescriptorV1 {
        ordinal: *ordinal,
        value_kind: *kind,
        flags: 0,
        reserved: 0,
        name_offset: offset as u64,
        name_len: name.len() as u64
      };
      std::ptr::copy_nonoverlapping(name.as_ptr(), bytes.add(offset), name.len());
    }
    offset += name.len();
  }
  AN_OK
}

unsafe extern "C" fn copied_sheet_info(
  _context: *mut c_void,
  _generation: u64,
  sheet: AnStr,
  _offset: u32,
  _limit: u32,
  pages: *mut AnFfxivSheetPageV1,
  page_capacity: u32,
  languages: *mut u8,
  language_capacity: u32,
  page_count: *mut u32,
  language_count: *mut u32,
  total_page_count: *mut u32
) -> AnStatus {
  if copy_mode() == 2 {
    return andromeda_abi::AN_STATUS_REVOKED;
  }
  if copy_mode() == 5 {
    return andromeda_abi::AN_STATUS_STALE;
  }
  let (start, count) = match copy_sheet(sheet) {
    "OnlineStatus" => (61, 1),
    "WorldDCGroupType" => (21, 1),
    "TerritoryType" => (31, 1),
    "PlaceName" => (41, 1),
    "ClassJob" => (51, 1),
    "World" => (11, 2),
    _ => return andromeda_abi::AN_STATUS_NOT_FOUND
  };
  unsafe {
    *page_count = 1;
    *language_count = 1;
    *total_page_count = 1;
  }
  if pages.is_null() || languages.is_null() || page_capacity < 1 || language_capacity < 1 {
    return andromeda_abi::AN_STATUS_BUFFER_TOO_SMALL;
  }
  unsafe {
    *pages = AnFfxivSheetPageV1 {
      page_start: start,
      page_count: count
    };
    *languages = if copy_mode() == 4 { 7 } else { 2 };
  }
  AN_OK
}

unsafe extern "C" fn copied_keys(
  _context: *mut c_void,
  _generation: u64,
  sheet: AnStr,
  _language: u32,
  _page: u32,
  offset: u32,
  _limit: u32,
  keys: *mut AnFfxivRowKeyV1,
  capacity: u32,
  count: *mut u32
) -> AnStatus {
  if copy_mode() == 2 {
    return andromeda_abi::AN_STATUS_REVOKED;
  }
  if copy_mode() == 5 {
    return andromeda_abi::AN_STATUS_STALE;
  }
  let expected = match copy_sheet(sheet) {
    "World" => 11,
    "WorldDCGroupType" => 21,
    "TerritoryType" => 31,
    "PlaceName" => 41,
    "ClassJob" => 51,
    "OnlineStatus" => 61,
    _ => return andromeda_abi::AN_STATUS_NOT_FOUND
  };
  if copy_mode() == 1 {
    return andromeda_abi::AN_STATUS_NOT_FOUND;
  }
  if offset > 0 {
    unsafe { *count = 0 };
    return andromeda_abi::AN_STATUS_NOT_FOUND;
  }
  if keys.is_null() || capacity < 1 {
    return andromeda_abi::AN_STATUS_BUFFER_TOO_SMALL;
  }
  unsafe {
    *keys = AnFfxivRowKeyV1 {
      row_id: expected,
      subrow_id: AN_FFXIV_NO_SUBROW,
      flags: 0,
      reserved: 0
    };
    *count = if copy_sheet(sheet) == "World" { 2 } else { 1 };
    if copy_sheet(sheet) == "World" {
      *keys.add(1) = AnFfxivRowKeyV1 {
        row_id: 12,
        subrow_id: AN_FFXIV_NO_SUBROW,
        flags: 0,
        reserved: 0
      };
    }
  }
  AN_OK
}

fn copied_text_for(sheet: &str, id: u32, ordinal: u32) -> Option<&'static [u8]> {
  match (sheet, id, ordinal) {
    ("World", 11, 1) => Some(b"Current World"),
    ("World", 12, 1) => Some(b"Home World"),
    ("WorldDCGroupType", 21, 0) => Some(b"Crystal DC"),
    ("TerritoryType", 31, 0) => Some(b"Territory Row"),
    ("PlaceName", 41, 0) => Some(b"Joined Place"),
    ("ClassJob", 51, 0) => Some(b"Joined Job"),
    ("ClassJob", 51, 1) => Some(b"CJB"),
    ("OnlineStatus", 61, 6) => Some(b"Exact Online"),
    _ => None
  }
}

unsafe extern "C" fn copied_values(
  _context: *mut c_void,
  _generation: u64,
  sheet: AnStr,
  _language: u32,
  row_id: u32,
  _subrow_id: u32,
  values: *mut AnFfxivFieldValueV1,
  value_capacity: u32,
  bytes: *mut u8,
  byte_capacity: u64,
  count: *mut u32,
  required: *mut u64
) -> AnStatus {
  let sheet_name = copy_sheet(sheet);
  if sheet_name == "World" {
    COPY_WORLD_ROWS.fetch_or(
      match row_id {
        11 => 1,
        12 => 2,
        _ => 0
      },
      Ordering::AcqRel
    );
  } else if sheet_name == "WorldDCGroupType" {
    COPY_DC_ROW.store(row_id, Ordering::Release);
  } else if sheet_name == "PlaceName" {
    COPY_PLACE_ROW.store(row_id, Ordering::Release);
  }
  if copy_mode() == 6 {
    return andromeda_abi::AN_STATUS_REVOKED;
  }
  if copy_mode() == 2 {
    return andromeda_abi::AN_STATUS_REVOKED;
  }
  let descriptors = copied_descriptors(sheet_name);
  let mut encoded_len = 0usize;
  for (_, ordinal, _) in descriptors {
    if let Some(text) = copied_text_for(sheet_name, row_id, *ordinal) {
      encoded_len += text.len();
    }
  }
  unsafe {
    *count = descriptors.len() as u32;
    *required = encoded_len as u64;
  }
  if values.is_null() ||
    bytes.is_null() ||
    value_capacity < descriptors.len() as u32 ||
    byte_capacity < encoded_len as u64
  {
    return andromeda_abi::AN_STATUS_BUFFER_TOO_SMALL;
  }
  let mut offset = 0usize;
  for (slot, (_, ordinal, kind)) in descriptors.iter().enumerate() {
    let text = copied_text_for(sheet_name, row_id, *ordinal);
    unsafe {
      let is_text = *kind == AN_FFXIV_VALUE_SESTRING_BYTES;
      *values.add(slot) = AnFfxivFieldValueV1 {
        ordinal: *ordinal,
        value_kind: *kind,
        flags: 0,
        reserved: 0,
        value_u64: match (sheet_name, row_id, *ordinal) {
          ("World", 11 | 12, 4) => 21,
          ("TerritoryType", 31, 5) => 41,
          ("TerritoryType", 31, 7) => 7,
          _ => 0
        },
        bytes_offset: if is_text { offset as u64 } else { 0 },
        bytes_len: if is_text { text.map_or(0, |value| value.len() as u64) } else { 0 }
      };
      if let Some(text) = text {
        std::ptr::copy_nonoverlapping(text.as_ptr(), bytes.add(offset), text.len());
        offset += text.len();
      }
    }
  }
  AN_OK
}

static COPIED_DATA: AnFfxivDataV1 = AnFfxivDataV1 {
  header: AnHeader {
    struct_size: size_of::<AnFfxivDataV1>() as u32,
    major: 1,
    minor: andromeda_ffxiv_api::data_abi::FFXIV_DATA_MINOR
  },
  metadata: Some(copied_metadata),
  sheet_names: Some(fake_data_sheet_names),
  field_descriptors: Some(copied_fields),
  row_keys: Some(copied_keys),
  row_values: Some(copied_values),
  sheet_info: Some(copied_sheet_info)
};

static FAKE_PRESENCE: AnFfxivPresenceStateV1Table = AnFfxivPresenceStateV1Table {
  header: AnHeader {
    struct_size: 24,
    major: PRESENCE_STATE_ABI_MAJOR,
    minor: PRESENCE_STATE_ABI_MINOR
  },
  snapshot: Some(fake_snapshot)
};

unsafe extern "C" fn fake_panel(
  frame_token: u64,
  scope_token: u64,
  _id: u64,
  _title: AnStr,
  body: Option<andromeda_abi::AnUiScopeFn>,
  user: *mut c_void
) -> AnStatus {
  FAKE_PANEL_CALLS.fetch_add(1, Ordering::AcqRel);
  body.map_or(AN_OK, |body| unsafe { body(frame_token, scope_token, user) })
}

unsafe extern "C" fn fake_panel_ex(
  frame_token: u64,
  scope_token: u64,
  _id: u64,
  _title: AnStr,
  _options: u32,
  is_open: *mut u8,
  body: Option<andromeda_abi::AnUiScopeFn>,
  user: *mut c_void,
  _on_close: Option<andromeda_abi::AnUiCloseFn>,
  _close_user: *mut c_void
) -> AnStatus {
  if is_open.is_null() {
    return andromeda_abi::AN_STATUS_INVALID_ARGUMENT;
  }
  FAKE_PANEL_CALLS.fetch_add(1, Ordering::AcqRel);
  if unsafe { *is_open } != 0 {
    let status = body.map_or(AN_OK, |body| unsafe { body(frame_token, scope_token, user) });
    if FAKE_TITLEBAR_CLOSE.swap(false, Ordering::AcqRel) {
      unsafe { *is_open = 0 };
    }
    status
  } else {
    AN_OK
  }
}

unsafe extern "C" fn fake_label(_frame_token: u64, _scope_token: u64, _text: AnStr) -> AnStatus {
  AN_OK
}

unsafe extern "C" fn fake_checkbox(
  _frame_token: u64,
  _scope_token: u64,
  _id: u64,
  _text: AnStr,
  value: *mut u8
) -> AnStatus {
  if value.is_null() {
    andromeda_abi::AN_STATUS_INVALID_ARGUMENT
  } else {
    AN_OK
  }
}

unsafe extern "C" fn fake_button(
  _frame_token: u64,
  _scope_token: u64,
  _id: u64,
  text: AnStr,
  clicked: *mut u8
) -> AnStatus {
  if clicked.is_null() {
    return andromeda_abi::AN_STATUS_INVALID_ARGUMENT;
  }
  unsafe { *clicked = 0 };
  let bytes = unsafe { std::slice::from_raw_parts(text.ptr, text.len as usize) };
  if bytes == b"Save settings" && FAKE_SAVE_CLICKED.swap(false, Ordering::AcqRel) {
    unsafe { *clicked = 1 };
    FAKE_SAVE_CLICKS.fetch_add(1, Ordering::AcqRel);
  }
  AN_OK
}

static FAKE_UI: AnUiV1 = AnUiV1 {
  header: AnHeader {
    struct_size: size_of::<AnUiV1>() as u32,
    major: 1,
    minor: 0
  },
  panel: Some(fake_panel),
  label: Some(fake_label),
  button: Some(fake_button),
  checkbox: Some(fake_checkbox),
  slider_f32: None,
  panel_ex: Some(fake_panel_ex),
  input_text: None
};

unsafe extern "C" fn fake_command_register(
  _context: *mut c_void,
  _token: AnStr,
  callback: Option<AnCommandCallback>,
  userdata: *mut c_void,
  output: *mut AnCommandSubscription,
  capacity: u32
) -> AnStatus {
  if output.is_null() || capacity < size_of::<AnCommandSubscription>() as u32 {
    return andromeda_abi::AN_STATUS_INVALID_ARGUMENT;
  }
  FAKE_COMMAND_CALLBACK.store(callback.map_or(0, |callback| callback as usize), Ordering::Release);
  FAKE_COMMAND_USERDATA.store(userdata as usize, Ordering::Release);
  unsafe {
    *output = AnCommandSubscription {
      interface_tag: 1,
      owner_generation: 1,
      session_generation: 1,
      slot: 1,
      generation: 1
    };
  }
  AN_OK
}

unsafe extern "C" fn fake_command_cleanup(
  _context: *mut c_void,
  _handle: AnCommandSubscription,
  _output: *mut andromeda_abi::lifecycle::AnSubscriptionStateV1,
  _capacity: u32
) -> AnStatus {
  AN_OK
}

unsafe extern "C" fn fake_command_release(_context: *mut c_void, _handle: AnCommandSubscription) -> AnStatus {
  AN_OK
}

static FAKE_COMMANDS: AnCommandsV1 = AnCommandsV1 {
  header: AnHeader {
    struct_size: size_of::<AnCommandsV1>() as u32,
    major: 1,
    minor: 0
  },
  register_command: Some(fake_command_register),
  unregister: Some(fake_command_cleanup),
  quiescence: Some(fake_command_cleanup),
  release: Some(fake_command_release)
};

unsafe extern "C" fn fake_query(
  _context: *mut c_void,
  name: AnStr,
  _major: u32,
  _minor: u32,
  _minimum_size: u32,
  output: *mut *const c_void
) -> AnStatus {
  if output.is_null() || name.ptr.is_null() {
    return andromeda_abi::AN_STATUS_INVALID_ARGUMENT;
  }
  let bytes = unsafe { std::slice::from_raw_parts(name.ptr, name.len as usize) };
  if bytes == PRESENCE_STATE_NAMESPACE.as_bytes() {
    unsafe { *output = (&FAKE_PRESENCE as *const AnFfxivPresenceStateV1Table).cast() };
    AN_OK
  } else if bytes == andromeda_abi::UI_IMMEDIATE {
    unsafe { *output = (&FAKE_UI as *const AnUiV1).cast() };
    AN_OK
  } else if bytes == COMMANDS_NAMESPACE.as_bytes() {
    unsafe { *output = (&FAKE_COMMANDS as *const AnCommandsV1).cast() };
    AN_OK
  } else if bytes == FFXIV_DATA_NAMESPACE.as_bytes() {
    unsafe { *output = (&FAKE_DATA as *const AnFfxivDataV1).cast() };
    AN_OK
  } else {
    andromeda_abi::AN_STATUS_NOT_FOUND
  }
}

#[test]
fn maps_authoritative_afk_and_duty_omitted_fc() {
  let mut raw = AnFfxivPresenceStateV1::default();
  raw.flags = FLAG_STATE_KNOWN | FLAG_CHARACTER_CONTINUITY;
  raw.known =
    KNOWN_CHARACTER_NAME | KNOWN_TERRITORY | KNOWN_ONLINE_STATUS_ID | KNOWN_CONDITIONS | KNOWN_ONLINE | KNOWN_LOADING;
  raw.sample_sequence = 4;
  raw.online_status_id = 17;
  raw.character_name[..4].copy_from_slice(b"Test");
  raw.condition_flags[Conditions::BOUND_BY_DUTY_OFFSET] = 1;
  let snapshot = map_state::<FixtureMetadata>(&raw, None, 100).unwrap().snapshot;
  assert_eq!(snapshot.status.afk, Field::known(true));
  assert_eq!(snapshot.player.fc_tag, Field::unknown(UnknownReason::OmittedInDuty));
}

#[test]
fn config_round_trip_is_persistent_and_consent_defaults_off() {
  let path = std::env::temp_dir().join(format!("andromeda-richpresence-{}.json", std::process::id()));
  let mut config = PluginConfig::default();
  config.app_id = "12345678901234567".to_owned();
  config.assets.large_image = Some("large".to_owned());
  config.assets.small_image = Some("small".to_owned());
  save(&path, &config).unwrap();
  let loaded = match load(&path) {
    LoadResult::Loaded(config) => config,
    result => panic!("unexpected config load result: {result:?}")
  };
  assert!(!loaded.policy.consent_granted);
  assert_eq!(loaded.app_id, "12345678901234567");
  let _ = fs::remove_file(path);
}

#[test]
fn shared_language_ids_reject_legacy_traditional_chinese() {
  assert_eq!(parse_language("English"), Some(2));
  assert_eq!(parse_language("none"), Some(0));
  assert_eq!(parse_language("traditionalchinese"), None);
  assert_eq!(parse_language("8"), None);
}

#[test]
fn future_config_is_reported_without_replacement() {
  let path = std::env::temp_dir().join(format!("andromeda-richpresence-future-{}.json", std::process::id()));
  let original = br#"{"version":99,"app_id":"12345678901234567"}"#;
  fs::write(&path, original).unwrap();
  assert_eq!(load(&path), LoadResult::FutureVersion(99));
  assert_eq!(fs::read(&path).unwrap(), original);
  let _ = fs::remove_file(path);
}

#[test]
fn settings_controls_survive_source_clear_and_incomplete_toggle_is_reported() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|error| error.into_inner());
  let path = std::env::temp_dir().join(format!("andromeda-richpresence-controls-{}.json", std::process::id()));
  let mut config = PluginConfig::default();
  config.game_path = "initial-game".to_owned();
  save(&path, &config).unwrap();
  assert!(!String::from_utf8_lossy(&fs::read(&path).unwrap()).contains("game_path"));

  let mut saved = config.clone();
  saved.game_path = "persisted-game".to_owned();
  saved.policy.detail_template = "saved".to_owned();
  let mailbox = Arc::new(Mailbox::new());
  let ui = Arc::new(UiSync::new(config.clone()));
  mailbox.request_control(ControlRequest::Save(saved.clone()));
  // This models an exported NOT_READY frame arriving before the worker has
  // consumed the settings request. It fences source state only.
  mailbox.request_clear_with(ClearCause::FrameInvalid);
  let worker_path = path.clone();
  let worker_mailbox = Arc::clone(&mailbox);
  let worker_ui = Arc::clone(&ui);
  let worker =
    thread::spawn(move || worker_loop(worker_mailbox, worker_ui, injected_test_backend(), Some(worker_path)));
  wait_until(|| matches!(load(&path), LoadResult::Loaded(value) if value.policy.detail_template == "saved"));
  assert!(matches!(load(&path), LoadResult::Loaded(value) if value.game_path.is_empty()));
  mailbox.stopped.store(true, Ordering::Release);
  mailbox.request_clear_with(ClearCause::FrameInvalid);
  worker.join().unwrap();

  let before_toggle = match load(&path) {
    LoadResult::Loaded(value) => value,
    result => panic!("unexpected config load result: {result:?}")
  };
  let before_view = view_status(&before_toggle, true, 0, "Ready");
  assert!(!before_view.publishing);
  assert!(before_view.status.contains("consent disabled"));

  let mailbox = Arc::new(Mailbox::new());
  let ui = Arc::new(UiSync::new(before_toggle.clone()));
  mailbox.request_control(ControlRequest::TogglePublishing);
  mailbox.request_clear_with(ClearCause::FrameInvalid);
  let worker_path = path.clone();
  let worker_mailbox = Arc::clone(&mailbox);
  let worker_ui = Arc::clone(&ui);
  let worker =
    thread::spawn(move || worker_loop(worker_mailbox, worker_ui, injected_test_backend(), Some(worker_path)));
  wait_until(|| matches!(load(&path), LoadResult::Loaded(value) if value.policy.consent_granted));
  mailbox.stopped.store(true, Ordering::Release);
  mailbox.request_clear_with(ClearCause::FrameInvalid);
  worker.join().unwrap();

  let after_toggle = match load(&path) {
    LoadResult::Loaded(value) => value,
    result => panic!("unexpected config load result: {result:?}")
  };
  assert!(after_toggle.policy.consent_granted);
  let after_view = view_status(&after_toggle, true, 0, "Publishing enabled");
  assert!(after_view.publishing);
  assert!(after_view.status.contains("publishing not ready"));
  let _ = fs::remove_file(path);
}

#[test]
fn unusable_disk_config_clears_until_valid_reload() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|error| error.into_inner());
  let config_path = std::env::temp_dir().join(format!(
    "andromeda-richpresence-config-usability-{}.json",
    std::process::id()
  ));
  let mut config = PluginConfig::default();
  config.app_id = "12345678901234567".to_owned();
  config.policy.consent_granted = true;
  config.policy.snapshot_max_age_seconds = 60;
  config.policy.detail_template = "{playername}".to_owned();
  save(&config_path, &config).unwrap();
  let log = Arc::new(Mutex::new(InjectedLog {
    published: Vec::new(),
    clears: 0,
    transport: TransportSnapshot {
      stage: TransportStage::Ready,
      last_ack_sequence: None,
      ack_count: 0,
      lease_expiry_count: 0,
      clear_ack_count: 0,
      last_heartbeat: None,
      last_publish: None
    }
  }));
  let gate = Arc::new(MetadataGate {
    block_next: AtomicBool::new(false),
    started: Mutex::new(None),
    release: Mutex::new(None)
  });
  let mailbox = Arc::new(Mailbox::new());
  let ui = Arc::new(UiSync::new(config.clone()));
  let mut raw = AnFfxivPresenceStateV1::default();
  unsafe {
    positive_snapshot(
      core::ptr::null_mut(),
      &mut raw,
      size_of::<AnFfxivPresenceStateV1>() as u32
    );
  }
  raw.sample_sequence = 20;
  mailbox.try_state(OwnedState {
    value: raw,
    received_at: Instant::now(),
    captured_at: unix_seconds(),
    clear_epoch: mailbox.clear_epoch.load(Ordering::Acquire)
  });
  let worker_mailbox = Arc::clone(&mailbox);
  let worker_ui = Arc::clone(&ui);
  let worker_log = Arc::clone(&log);
  let worker_gate = Arc::clone(&gate);
  let worker_path = config_path.clone();
  let worker = thread::spawn(move || {
    worker_loop(
      worker_mailbox,
      worker_ui,
      Box::new(InjectedBackend {
        log: worker_log,
        gate: worker_gate
      }),
      Some(worker_path)
    )
  });
  wait_until(|| log.lock().unwrap().published.len() == 1);

  let mut invalid = serde_json::to_value(&config).unwrap();
  invalid["language"] = serde_json::Value::String("traditionalchinese".to_owned());
  fs::write(&config_path, serde_json::to_vec(&invalid).unwrap()).unwrap();
  wait_until(|| {
    ui.try_read()
      .is_some_and(|snapshot| snapshot.view.status.contains("Configuration invalid"))
  });
  let published_before_invalid = log.lock().unwrap().published.len();
  raw.sample_sequence = 21;
  raw.sample_age_millis = 0;
  mailbox.try_state(OwnedState {
    value: raw,
    received_at: Instant::now(),
    captured_at: unix_seconds(),
    clear_epoch: mailbox.clear_epoch.load(Ordering::Acquire)
  });
  thread::sleep(Duration::from_millis(150));
  assert_eq!(log.lock().unwrap().published.len(), published_before_invalid);

  let future = br#"{"version":99,"app_id":"12345678901234567"}"#;
  fs::write(&config_path, future).unwrap();
  wait_until(|| {
    ui.try_read()
      .is_some_and(|snapshot| snapshot.view.status.contains("Configuration version 99"))
  });
  assert_eq!(fs::read(&config_path).unwrap(), future);
  raw.sample_sequence = 22;
  mailbox.try_state(OwnedState {
    value: raw,
    received_at: Instant::now(),
    captured_at: unix_seconds(),
    clear_epoch: mailbox.clear_epoch.load(Ordering::Acquire)
  });
  thread::sleep(Duration::from_millis(150));
  assert_eq!(log.lock().unwrap().published.len(), published_before_invalid);

  save(&config_path, &config).unwrap();
  wait_until(|| {
    ui.try_read()
      .is_some_and(|snapshot| snapshot.view.status.contains("Configuration reloaded"))
  });
  raw.sample_sequence = 23;
  mailbox.try_state(OwnedState {
    value: raw,
    received_at: Instant::now(),
    captured_at: unix_seconds(),
    clear_epoch: mailbox.clear_epoch.load(Ordering::Acquire)
  });
  wait_until(|| log.lock().unwrap().published.len() == published_before_invalid + 1);
  assert!(log.lock().unwrap().clears > 0);
  mailbox.stopped.store(true, Ordering::Release);
  mailbox.request_clear_with(ClearCause::FrameInvalid);
  worker.join().unwrap();
  let _ = fs::remove_file(config_path);
  println!("PHASE_C_WORKER_CONFIG_USABILITY: invalid and future reloads cleared, valid reload republished");
}

#[test]
fn policy_fixture_accepts_positive_state_then_clears_stale() {
  FAKE_STATUS.store(AN_OK, Ordering::Release);
  let mut raw = AnFfxivPresenceStateV1::default();
  assert_eq!(
    unsafe {
      positive_snapshot(
        core::ptr::null_mut(),
        &mut raw,
        size_of::<AnFfxivPresenceStateV1>() as u32
      )
    },
    AN_OK
  );
  raw.sample_sequence = 10;
  raw.online_status_id = 10;
  let mut metadata = FixtureMetadata::default();
  let snapshot = map_state(&raw, Some(&mut metadata), 100).unwrap().snapshot;
  let mut config = PluginConfig::default();
  config.policy.consent_granted = true;
  config.policy.detail_template = "{playername}".to_owned();
  config.policy.state_template = "Lv {level}".to_owned();
  config.policy.small_image_text_template = "job".to_owned();
  config.policy.large_image_text_template = "zone".to_owned();
  config.policy.show_job_icon = false;
  let mut reducer = PolicyReducer::new();
  let mut sink = RecordingSink::new();
  config.app_id = "12345678901234567".to_owned();
  let mut publish_gate = PublishGate::default();
  let mut clear_diagnostics = ClearDiagnostics::default();
  publish_policy_to_sink(
    &config,
    &mut reducer,
    &snapshot,
    100,
    &mut sink,
    &mut publish_gate,
    &mut clear_diagnostics
  );
  assert_eq!(sink.published.len(), 1);
  assert_eq!(sink.published[0].sequence, 10);
  assert_eq!(sink.published[0].activity.details.as_deref(), Some("Alice"));
  assert_eq!(sink.published[0].activity.state.as_deref(), Some("Lv 100"));
  let mut stale = snapshot.clone();
  stale.captured_at = Field::known(0);
  publish_policy_to_sink(
    &config,
    &mut reducer,
    &stale,
    100,
    &mut sink,
    &mut publish_gate,
    &mut clear_diagnostics
  );
  assert_eq!(sink.clears, 1);
  assert_eq!(clear_diagnostics.latest, Some(ClearCause::PolicyClear));
  assert_eq!(clear_diagnostics.event_count, 1);
}

#[test]
fn diagnostics_classify_config_and_metadata_without_sensitive_values() {
  let mut invalid = PluginConfig::default();
  invalid.app_id = "not-an-application-id".to_owned();
  let status = view_status(&invalid, true, 0, "ready");
  assert!(status.status.contains("config invalid"));
  assert!(status.status.contains("publishing not ready"));
  assert!(!status.status.contains(&invalid.app_id));

  let mut raw = AnFfxivPresenceStateV1::default();
  unsafe {
    positive_snapshot(
      core::ptr::null_mut(),
      &mut raw,
      size_of::<AnFfxivPresenceStateV1>() as u32
    );
  }
  let mut schema = SchemaFailureMetadata;
  assert!(matches!(
    map_state(&raw, Some(&mut schema), 100),
    Err(error) if error.class == MetadataErrorClass::Schema && error.stage == MetadataStage::CurrentWorld
  ));
  let mut missing = MissingRowMetadata;
  assert!(matches!(
    map_state(&raw, Some(&mut missing), 100),
    Err(error) if error.class == MetadataErrorClass::MissingRow && error.stage == MetadataStage::CurrentWorld
  ));
}

#[test]
fn clear_diagnostics_capture_metadata_stage_and_preserve_event_history() {
  FAKE_ACKED.store(true, Ordering::Release);
  let mut raw = AnFfxivPresenceStateV1::default();
  unsafe {
    positive_snapshot(
      core::ptr::null_mut(),
      &mut raw,
      size_of::<AnFfxivPresenceStateV1>() as u32
    );
  }
  let mut fixture = FixtureMetadata;
  let mapped = map_state(&raw, Some(&mut fixture), 100).unwrap().snapshot;
  let mut config = PluginConfig::default();
  config.app_id = "12345678901234567".to_owned();
  config.policy.consent_granted = true;
  let log = Arc::new(Mutex::new(InjectedLog {
    published: Vec::new(),
    clears: 0,
    transport: TransportSnapshot {
      stage: TransportStage::Ready,
      last_ack_sequence: None,
      ack_count: 0,
      lease_expiry_count: 0,
      clear_ack_count: 0,
      last_heartbeat: None,
      last_publish: None
    }
  }));
  let mut transport: Option<Box<dyn PresenceSink>> = Some(Box::new(InjectedSink { log: Arc::clone(&log) }));
  let mut reducer = PolicyReducer::new();
  let mut gate = PublishGate::default();
  let mut diagnostics = ClearDiagnostics::default();
  diagnostics.set_input(raw.sample_sequence, 4, false);
  publish_policy_to_sink(
    &config,
    &mut reducer,
    &mapped,
    100,
    transport.as_mut().unwrap().as_mut(),
    &mut gate,
    &mut diagnostics
  );
  assert_eq!(log.lock().unwrap().published.len(), 1);

  let mut missing_territory = TerritoryMissingRowMetadata;
  let territory_error = match map_state(&raw, Some(&mut missing_territory), 100) {
    Err(error) => error,
    Ok(_) => panic!("territory failure fixture unexpectedly mapped")
  };
  assert_eq!(territory_error.stage, MetadataStage::Territory);
  assert_eq!(territory_error.class, MetadataErrorClass::MissingRow);
  diagnostics.set_input(41, 17, false);
  diagnostics.set_metadata(territory_error);
  clear_transport(&mut transport, &mut gate, ClearCause::MetadataError, &mut diagnostics);
  assert_eq!(log.lock().unwrap().clears, 1);
  let first_status = diagnostics.status();
  assert!(first_status.contains("sequence: 41"));
  assert!(first_status.contains("stage: territory"));
  assert!(first_status.contains("class: missing-row"));

  raw.sample_sequence = 42;
  let mut fixture = FixtureMetadata;
  let recovered = map_state(&raw, Some(&mut fixture), 100).unwrap().snapshot;
  diagnostics.set_input(42, 2, false);
  publish_policy_to_sink(
    &config,
    &mut reducer,
    &recovered,
    101,
    transport.as_mut().unwrap().as_mut(),
    &mut gate,
    &mut diagnostics
  );
  assert_eq!(log.lock().unwrap().published.len(), 2);
  assert!(diagnostics.status().contains("sequence: 41"));
  assert!(!diagnostics.status().contains("sequence: 42"));

  let mut missing_join = PlaceNameJoinMetadata;
  let join_error = match map_state(&raw, Some(&mut missing_join), 100) {
    Err(error) => error,
    Ok(_) => panic!("place-name join failure fixture unexpectedly mapped")
  };
  assert_eq!(join_error.stage, MetadataStage::PlaceNameJoin);
  assert_eq!(join_error.class, MetadataErrorClass::MissingJoin);
  diagnostics.set_input(43, 9, false);
  diagnostics.set_metadata(join_error);
  clear_transport(&mut transport, &mut gate, ClearCause::MetadataError, &mut diagnostics);
  assert_eq!(log.lock().unwrap().clears, 2);
  let second_status = diagnostics.status();
  assert!(second_status.contains("sequence: 43"));
  assert!(second_status.contains("stage: place-name-join"));
  assert!(second_status.contains("class: missing-join"));
  assert_eq!(diagnostics.event_count, 2);
}

#[test]
fn held_territory_missing_row_is_the_only_deferred_metadata_failure() {
  let mut raw = AnFfxivPresenceStateV1::default();
  unsafe {
    positive_snapshot(
      core::ptr::null_mut(),
      &mut raw,
      size_of::<AnFfxivPresenceStateV1>() as u32
    );
  }
  let mut territory = TerritoryExceptionMetadata {
    mode: Arc::new(AtomicI32::new(1))
  };
  let territory_error = match map_state(&raw, Some(&mut territory), 100) {
    Err(error) => error,
    Ok(_) => panic!("missing TerritoryType row unexpectedly mapped")
  };
  assert_eq!(territory_error.stage, MetadataStage::Territory);
  assert_eq!(territory_error.class, MetadataErrorClass::MissingRow);
  assert!(territory_error.is_typed_territory_row_missing());

  let mut generic_not_found = TerritoryExceptionMetadata {
    mode: Arc::new(AtomicI32::new(2))
  };
  let generic_error = match map_state(&raw, Some(&mut generic_not_found), 100) {
    Err(error) => error,
    Ok(_) => panic!("generic NOT_FOUND unexpectedly mapped")
  };
  assert_eq!(generic_error.class, MetadataErrorClass::MissingRow);
  assert!(!generic_error.is_typed_territory_row_missing());

  let mut join = TerritoryExceptionMetadata {
    mode: Arc::new(AtomicI32::new(3))
  };
  let join_error = match map_state(&raw, Some(&mut join), 100) {
    Err(error) => error,
    Ok(_) => panic!("PlaceName join failure unexpectedly mapped")
  };
  assert_eq!(join_error.stage, MetadataStage::PlaceNameJoin);
  assert!(!join_error.is_typed_territory_row_missing());

  let mut schema = TerritoryExceptionMetadata {
    mode: Arc::new(AtomicI32::new(4))
  };
  let schema_error = match map_state(&raw, Some(&mut schema), 100) {
    Err(error) => error,
    Ok(_) => panic!("schema failure unexpectedly mapped")
  };
  assert_eq!(schema_error.class, MetadataErrorClass::Schema);
  assert!(!schema_error.is_typed_territory_row_missing());

  let mut combined = TerritoryExceptionMetadata {
    mode: Arc::new(AtomicI32::new(5))
  };
  let combined_error = match map_state(&raw, Some(&mut combined), 100) {
    Err(error) => error,
    Ok(_) => panic!("combined territory/job failure unexpectedly mapped")
  };
  assert_eq!(combined_error.stage, MetadataStage::ClassJob);
  assert_eq!(combined_error.class, MetadataErrorClass::MissingRow);
  assert!(!combined_error.is_typed_territory_row_missing());

  let mut combined_status = TerritoryExceptionMetadata {
    mode: Arc::new(AtomicI32::new(6))
  };
  let combined_status_error = match map_state(&raw, Some(&mut combined_status), 100) {
    Err(error) => error,
    Ok(_) => panic!("combined territory/status failure unexpectedly mapped")
  };
  assert_eq!(combined_status_error.stage, MetadataStage::OnlineStatus);
  assert!(!combined_status_error.is_typed_territory_row_missing());
}

#[test]
fn held_territory_missing_row_defers_without_transport_work_then_recovers_to_finite_lease() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|error| error.into_inner());
  FAKE_ACKED.store(true, Ordering::Release);
  FAKE_ABSENCE.store(false, Ordering::Release);
  FAKE_STATUS.store(AN_OK, Ordering::Release);
  let mode = Arc::new(AtomicI32::new(0));
  let log = Arc::new(Mutex::new(InjectedLog {
    published: Vec::new(),
    clears: 0,
    transport: TransportSnapshot {
      stage: TransportStage::Ready,
      last_ack_sequence: None,
      ack_count: 0,
      lease_expiry_count: 0,
      clear_ack_count: 0,
      last_heartbeat: None,
      last_publish: None
    }
  }));
  let config_path = std::env::temp_dir().join(format!(
    "andromeda-richpresence-territory-defer-{}.json",
    std::process::id()
  ));
  let mut config = PluginConfig::default();
  config.app_id = "12345678901234567".to_owned();
  config.policy.consent_granted = true;
  config.policy.snapshot_max_age_seconds = 60;
  save(&config_path, &config).unwrap();

  let mailbox = Arc::new(Mailbox::new());
  let ui = Arc::new(UiSync::new(config));
  let mut ready = AnFfxivPresenceStateV1::default();
  FAKE_SEQUENCE.store(1, Ordering::Release);
  unsafe {
    positive_snapshot(
      core::ptr::null_mut(),
      &mut ready,
      size_of::<AnFfxivPresenceStateV1>() as u32
    );
  }
  mailbox.try_state(OwnedState {
    value: ready,
    received_at: Instant::now(),
    captured_at: unix_seconds(),
    clear_epoch: mailbox.clear_epoch.load(Ordering::Acquire)
  });
  let worker_mailbox = Arc::clone(&mailbox);
  let worker_ui = Arc::clone(&ui);
  let worker_log = Arc::clone(&log);
  let worker_mode = Arc::clone(&mode);
  let worker_config_path = config_path.clone();
  let worker = thread::spawn(move || {
    worker_loop(
      worker_mailbox,
      worker_ui,
      Box::new(TerritoryExceptionBackend {
        log: worker_log,
        mode: worker_mode
      }),
      Some(worker_config_path)
    )
  });
  wait_until(|| log.lock().unwrap().published.len() == 1);

  FAKE_ABSENCE.store(true, Ordering::Release);
  FAKE_SEQUENCE.store(2, Ordering::Release);
  let mut absence = AnFfxivPresenceStateV1::default();
  unsafe {
    fake_snapshot(
      core::ptr::null_mut(),
      &mut absence,
      size_of::<AnFfxivPresenceStateV1>() as u32
    );
  }
  mailbox.hold_epoch.fetch_add(1, Ordering::AcqRel);
  mailbox.try_state(OwnedState {
    value: absence,
    received_at: Instant::now(),
    captured_at: unix_seconds(),
    clear_epoch: mailbox.clear_epoch.load(Ordering::Acquire)
  });
  wait_until(|| {
    ui.try_read()
      .is_some_and(|snapshot| snapshot.view.status.contains("retained existing activity"))
  });
  FAKE_ABSENCE.store(false, Ordering::Release);

  mode.store(1, Ordering::Release);
  let mut missing = ready;
  missing.sample_sequence = 3;
  mailbox.try_state(OwnedState {
    value: missing,
    received_at: Instant::now(),
    captured_at: unix_seconds(),
    clear_epoch: mailbox.clear_epoch.load(Ordering::Acquire)
  });
  wait_until(|| {
    ui.try_read()
      .is_some_and(|snapshot| snapshot.view.status.contains("held territory missing-row deferred"))
  });
  let before_silence = {
    let log = log.lock().unwrap();
    (
      log.published.len(),
      log.clears,
      FAKE_HEARTBEATS.load(Ordering::Acquire),
      FAKE_RETAINS.load(Ordering::Acquire)
    )
  };
  thread::sleep(Duration::from_millis(2_200));
  let after_silence = {
    let log = log.lock().unwrap();
    (
      log.published.len(),
      log.clears,
      FAKE_HEARTBEATS.load(Ordering::Acquire),
      FAKE_RETAINS.load(Ordering::Acquire)
    )
  };
  assert_eq!(before_silence, after_silence, "defer must not renew or touch transport");

  mode.store(0, Ordering::Release);
  let mut recovered = ready;
  recovered.sample_sequence = 4;
  mailbox.try_state(OwnedState {
    value: recovered,
    received_at: Instant::now(),
    captured_at: unix_seconds(),
    clear_epoch: mailbox.clear_epoch.load(Ordering::Acquire)
  });
  wait_until(|| log.lock().unwrap().published.len() == 2);
  assert!(FAKE_HEARTBEATS.load(Ordering::Acquire) > before_silence.2);
  wait_until(|| log.lock().unwrap().clears == before_silence.1 + 1);

  mailbox.stopped.store(true, Ordering::Release);
  mailbox.request_clear_with(ClearCause::Stop);
  worker.join().unwrap();
  let _ = fs::remove_file(config_path);
}

#[test]
fn held_territory_defer_guard_rejects_missing_authorization_and_privacy_fences() {
  FAKE_ACKED.store(true, Ordering::Release);
  let mut raw = AnFfxivPresenceStateV1::default();
  unsafe {
    positive_snapshot(
      core::ptr::null_mut(),
      &mut raw,
      size_of::<AnFfxivPresenceStateV1>() as u32
    );
  }
  let source = SourceIdentity {
    owner_generation: raw.owner_generation,
    continuity_epoch: raw.continuity_epoch
  };
  let mut config = PluginConfig::default();
  config.app_id = "12345678901234567".to_owned();
  config.policy.consent_granted = true;
  let mut metadata = FixtureMetadata;
  let snapshot = map_state(&raw, Some(&mut metadata), 100).unwrap().snapshot;
  let log = Arc::new(Mutex::new(InjectedLog {
    published: Vec::new(),
    clears: 0,
    transport: TransportSnapshot {
      stage: TransportStage::Ready,
      last_ack_sequence: None,
      ack_count: 0,
      lease_expiry_count: 0,
      clear_ack_count: 0,
      last_heartbeat: None,
      last_publish: None
    }
  }));
  let mut sink = InjectedSink { log };
  let mut reducer = PolicyReducer::new();
  let mut gate = PublishGate::default();
  let mut diagnostics = ClearDiagnostics::default();
  publish_policy_to_sink(
    &config,
    &mut reducer,
    &snapshot,
    100,
    &mut sink,
    &mut gate,
    &mut diagnostics
  );
  gate.published_source = Some(source.clone());
  gate.authorize_hold(sink.current_activity_generation().unwrap());
  let mailbox = Mailbox::new();
  let expected_hold_epoch = mailbox.hold_epoch.load(Ordering::Acquire);
  let owned = OwnedState {
    value: raw,
    received_at: Instant::now(),
    captured_at: unix_seconds(),
    clear_epoch: mailbox.clear_epoch.load(Ordering::Acquire)
  };
  let common = |gate: &PublishGate, config: &PluginConfig, owned: &OwnedState| {
    hold::can_defer_territory_missing_row(
      config,
      true,
      owned,
      expected_hold_epoch,
      &mailbox,
      &source,
      gate,
      Some(&sink),
      Some(andromeda_richpresence_transport::HoldReason::Absence),
      true
    )
  };
  assert!(common(&gate, &config, &owned));

  let mut no_hold = gate.clone();
  no_hold.held_generation = None;
  assert!(!common(&no_hold, &config, &owned));
  let mut wrong_source = gate.clone();
  wrong_source.published_source = Some(SourceIdentity {
    owner_generation: source.owner_generation + 1,
    continuity_epoch: source.continuity_epoch
  });
  assert!(!common(&wrong_source, &config, &owned));
  let mut changed_config = config.clone();
  changed_config.policy.consent_granted = false;
  assert!(!common(&gate, &changed_config, &owned));
  assert!(!hold::can_defer_territory_missing_row(
    &config,
    true,
    &owned,
    mailbox.hold_epoch.load(Ordering::Acquire),
    &mailbox,
    &source,
    &gate,
    Some(&sink),
    Some(andromeda_richpresence_transport::HoldReason::Absence),
    false
  ));
  mailbox.hold_epoch.fetch_add(1, Ordering::AcqRel);
  assert!(!common(&gate, &config, &owned));
  mailbox.request_clear_with(ClearCause::FrameNotReady);
  assert!(!common(&gate, &config, &owned));
  FAKE_ACKED.store(false, Ordering::Release);
  assert!(!common(&gate, &config, &owned));
  FAKE_ACKED.store(true, Ordering::Release);
  let mut privacy = config.clone();
  privacy.policy.hide_entirely_when_afk = true;
  let fresh_mailbox = Mailbox::new();
  let fresh_owned = OwnedState {
    clear_epoch: fresh_mailbox.clear_epoch.load(Ordering::Acquire),
    ..owned
  };
  assert!(!hold::can_defer_territory_missing_row(
    &privacy,
    true,
    &fresh_owned,
    fresh_mailbox.hold_epoch.load(Ordering::Acquire),
    &fresh_mailbox,
    &source,
    &gate,
    Some(&sink),
    Some(andromeda_richpresence_transport::HoldReason::Absence),
    true
  ));
}

#[test]
fn failed_enqueue_does_not_record_activity_and_ack_is_not_clear_delivery() {
  let mut raw = AnFfxivPresenceStateV1::default();
  unsafe {
    positive_snapshot(
      core::ptr::null_mut(),
      &mut raw,
      size_of::<AnFfxivPresenceStateV1>() as u32
    );
  }
  let mut metadata = FixtureMetadata::default();
  let snapshot = map_state(&raw, Some(&mut metadata), 100).unwrap().snapshot;
  let mut config = PluginConfig::default();
  config.app_id = "12345678901234567".to_owned();
  config.policy.consent_granted = true;

  let mut heartbeat_failure = FailingSink {
    fail_at: "heartbeat",
    published: 0
  };
  let mut reducer = PolicyReducer::new();
  let mut gate = PublishGate::default();
  let mut clear_diagnostics = ClearDiagnostics::default();
  let diagnostic = publish_policy_to_sink(
    &config,
    &mut reducer,
    &snapshot,
    100,
    &mut heartbeat_failure,
    &mut gate,
    &mut clear_diagnostics
  );
  assert!(diagnostic.contains("heartbeat failed"));
  assert_eq!(heartbeat_failure.published, 0);
  assert!(gate.last_activity.is_none());
  assert_eq!(gate.last_attempted_sequence, None);

  let mut publish_failure = FailingSink {
    fail_at: "publish",
    published: 0
  };
  let mut reducer = PolicyReducer::new();
  let mut gate = PublishGate::default();
  let diagnostic = publish_policy_to_sink(
    &config,
    &mut reducer,
    &snapshot,
    100,
    &mut publish_failure,
    &mut gate,
    &mut clear_diagnostics
  );
  assert!(diagnostic.contains("publish failed"));
  assert_eq!(publish_failure.published, 0);
  assert!(gate.last_activity.is_none());

  let ack = TransportSnapshot {
    stage: TransportStage::CommandAck,
    last_ack_sequence: Some(snapshot.sequence),
    ack_count: 2,
    lease_expiry_count: 0,
    clear_ack_count: 0,
    last_heartbeat: Some(EnqueueStatus::Queued),
    last_publish: Some(EnqueueStatus::Queued)
  };
  let ack_text = transport_snapshot_diagnostic(ack, None);
  assert!(ack_text.contains("prior activity ACK sequence"));
  assert!(ack_text.contains("current last attempted sequence: none"));
  assert!(ack_text.contains("clear delivery not inferred"));
}

#[test]
fn optional_native_fields_and_all_cutscene_flags_are_not_fabricated() {
  let mut raw = AnFfxivPresenceStateV1::default();
  raw.flags = FLAG_STATE_KNOWN | FLAG_CHARACTER_CONTINUITY;
  raw.known = KNOWN_CHARACTER_NAME | KNOWN_TERRITORY | KNOWN_ONLINE | KNOWN_LOADING | KNOWN_CONDITIONS;
  raw.online_state = ONLINE_ONLINE;
  raw.character_name[..4].copy_from_slice(b"Test");
  raw.condition_flags[Conditions::OCCUPIED_IN_CUT_SCENE_EVENT_OFFSET] = 1;
  let snapshot = map_state::<FixtureMetadata>(&raw, None, 100).unwrap().snapshot;
  assert_eq!(snapshot.status.watching_cutscene, Field::known(true));
  assert!(matches!(snapshot.player.ward, Field::Unknown(_)));
  assert!(matches!(snapshot.player.instance, Field::Unknown(_)));
}

#[test]
fn snapshot_header_requires_supported_size_and_version() {
  let mut value = AnFfxivPresenceStateV1::default();
  assert!(!valid_snapshot_header(&value));
  value.header = AnHeader {
    struct_size: size_of::<AnFfxivPresenceStateV1>() as u32,
    major: PRESENCE_STATE_ABI_MAJOR,
    minor: PRESENCE_STATE_ABI_MINOR
  };
  assert!(valid_snapshot_header(&value));
  value.header.major = PRESENCE_STATE_ABI_MAJOR + 1;
  assert!(!valid_snapshot_header(&value));
}

#[test]
fn only_raw_loaded_territory_state_enters_game_mode() {
  FAKE_STATUS.store(AN_OK, Ordering::Release);
  let mut raw = AnFfxivPresenceStateV1::default();
  assert_eq!(
    unsafe {
      positive_snapshot(
        core::ptr::null_mut(),
        &mut raw,
        size_of::<AnFfxivPresenceStateV1>() as u32
      )
    },
    AN_OK
  );
  let config = PluginConfig::default();
  for loading_state in [0, 1, 3] {
    raw.loading_state = loading_state;
    let mut metadata = FixtureMetadata::default();
    let snapshot = map_state(&raw, Some(&mut metadata), 100).unwrap().snapshot;
    assert!(matches!(snapshot.mode, Field::Unknown(_)));
    let mut reducer = PolicyReducer::new();
    assert!(matches!(
      reducer.reduce(&config.policy, &snapshot, 100),
      Policy::Clear(_)
    ));
  }
  raw.loading_state = LOADING_LOADED;
  let mut metadata = FixtureMetadata::default();
  let snapshot = map_state(&raw, Some(&mut metadata), 100).unwrap().snapshot;
  assert_eq!(snapshot.mode, Field::known(SessionMode::InGame));
}

#[test]
fn worker_activity_reports_fake_ready_set_ack_without_claiming_clear_delivery() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|error| error.into_inner());
  let config_path = std::env::temp_dir().join(format!(
    "andromeda-richpresence-worker-status-{}.json",
    std::process::id()
  ));
  let mut config = PluginConfig::default();
  config.app_id = "12345678901234567".to_owned();
  config.game_path = "fixture-game".to_owned();
  config.policy.consent_granted = true;
  save(&config_path, &config).unwrap();

  let log = Arc::new(Mutex::new(InjectedLog {
    published: Vec::new(),
    clears: 0,
    transport: TransportSnapshot {
      stage: TransportStage::Ready,
      last_ack_sequence: None,
      ack_count: 0,
      lease_expiry_count: 0,
      clear_ack_count: 0,
      last_heartbeat: None,
      last_publish: None
    }
  }));
  let gate = Arc::new(MetadataGate {
    block_next: AtomicBool::new(false),
    started: Mutex::new(None),
    release: Mutex::new(None)
  });
  let mailbox = Arc::new(Mailbox::new());
  let ui = Arc::new(UiSync::new(config.clone()));
  let mut raw = AnFfxivPresenceStateV1::default();
  assert_eq!(
    unsafe {
      positive_snapshot(
        core::ptr::null_mut(),
        &mut raw,
        size_of::<AnFfxivPresenceStateV1>() as u32
      )
    },
    AN_OK
  );
  raw.sample_sequence = 42;
  mailbox.try_state(OwnedState {
    value: raw,
    received_at: Instant::now(),
    captured_at: unix_seconds(),
    clear_epoch: mailbox.clear_epoch.load(Ordering::Acquire)
  });

  let worker_mailbox = Arc::clone(&mailbox);
  let worker_ui = Arc::clone(&ui);
  let worker_log = Arc::clone(&log);
  let worker_gate = Arc::clone(&gate);
  let worker_path = config_path.clone();
  let worker = thread::spawn(move || {
    worker_loop(
      worker_mailbox,
      worker_ui,
      Box::new(InjectedBackend {
        log: worker_log,
        gate: worker_gate
      }),
      Some(worker_path)
    )
  });

  wait_until(|| {
    ui.try_read()
      .is_some_and(|snapshot| snapshot.view.status.contains("transport stage: command-ack"))
  });
  let status = ui.try_read().unwrap().view.status;
  assert!(status.contains("policy activity"));
  assert!(status.contains("prior activity ACK sequence: 42"));
  assert!(status.contains("current last attempted sequence: 42"));
  assert!(status.contains("clear delivery not inferred"));
  assert!(!status.contains(&config.app_id));
  assert!(!status.contains("fixture-game"));
  assert!(!status.contains("Alice"));

  mailbox.stopped.store(true, Ordering::Release);
  mailbox.request_clear_with(ClearCause::FrameInvalid);
  worker.join().unwrap();
  let _ = fs::remove_file(config_path);
}

#[test]
fn worker_stop_returns_before_blocked_lookup_drains() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|error| error.into_inner());
  let config_path = std::env::temp_dir().join(format!("andromeda-richpresence-stop-drain-{}.json", std::process::id()));
  let mut config = PluginConfig::default();
  config.app_id = "12345678901234567".to_owned();
  config.policy.consent_granted = true;
  config.policy.snapshot_max_age_seconds = 60;
  save(&config_path, &config).unwrap();

  let log = Arc::new(Mutex::new(InjectedLog {
    published: Vec::new(),
    clears: 0,
    transport: TransportSnapshot {
      stage: TransportStage::Ready,
      last_ack_sequence: None,
      ack_count: 0,
      lease_expiry_count: 0,
      clear_ack_count: 0,
      last_heartbeat: None,
      last_publish: None
    }
  }));
  let gate = Arc::new(MetadataGate {
    block_next: AtomicBool::new(false),
    started: Mutex::new(None),
    release: Mutex::new(None)
  });
  let mailbox = Arc::new(Mailbox::new());
  let ui = Arc::new(UiSync::new(config));
  let mut raw = AnFfxivPresenceStateV1::default();
  unsafe {
    positive_snapshot(
      core::ptr::null_mut(),
      &mut raw,
      size_of::<AnFfxivPresenceStateV1>() as u32
    );
  }
  raw.sample_sequence = 1;
  mailbox.try_state(OwnedState {
    value: raw,
    received_at: Instant::now(),
    captured_at: unix_seconds(),
    clear_epoch: mailbox.clear_epoch.load(Ordering::Acquire)
  });
  let completed = Arc::new(AtomicBool::new(false));
  let worker_mailbox = Arc::clone(&mailbox);
  let worker_ui = Arc::clone(&ui);
  let worker_log = Arc::clone(&log);
  let worker_gate = Arc::clone(&gate);
  let worker_completed = Arc::clone(&completed);
  let worker_path = config_path.clone();
  let thread = thread::spawn(move || {
    worker_loop(
      worker_mailbox,
      worker_ui,
      Box::new(InjectedBackend {
        log: worker_log,
        gate: worker_gate
      }),
      Some(worker_path)
    );
    worker_completed.store(true, Ordering::Release);
  });
  let mut handle = WorkerHandle {
    mailbox: Arc::clone(&mailbox),
    ui: Arc::clone(&ui),
    thread: Some(thread)
  };
  wait_until(|| log.lock().unwrap().published.len() == 1);

  let (started_tx, started_rx) = channel();
  let (release_tx, release_rx) = channel();
  *gate.started.lock().unwrap() = Some(started_tx);
  *gate.release.lock().unwrap() = Some(release_rx);
  gate.block_next.store(true, Ordering::Release);
  raw.sample_sequence = 2;
  mailbox.try_state(OwnedState {
    value: raw,
    received_at: Instant::now(),
    captured_at: unix_seconds(),
    clear_epoch: mailbox.clear_epoch.load(Ordering::Acquire)
  });
  started_rx.recv_timeout(Duration::from_secs(2)).unwrap();

  let stop_started = Instant::now();
  handle.stop();
  assert!(stop_started.elapsed() < Duration::from_millis(250));
  assert!(
    !completed.load(Ordering::Acquire),
    "blocked worker must drain asynchronously"
  );
  release_tx.send(()).unwrap();
  wait_until(|| completed.load(Ordering::Acquire));
  let log = log.lock().unwrap();
  assert_eq!(log.published.len(), 1, "stop must fence late publication");
  assert!(log.clears > 0, "drain must clear the retained transport");
  drop(log);
  let _ = fs::remove_file(config_path);
}

#[test]
fn accepted_controls_fence_blocked_fresh_lookup_before_release() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|error| error.into_inner());
  for save_request in [false, true] {
    let config_path = std::env::temp_dir().join(format!(
      "andromeda-richpresence-control-fence-{}-{}.json",
      std::process::id(),
      save_request as u8
    ));
    let mut config = PluginConfig::default();
    config.app_id = "12345678901234567".to_owned();
    config.policy.consent_granted = true;
    config.policy.snapshot_max_age_seconds = 60;
    save(&config_path, &config).unwrap();
    let log = Arc::new(Mutex::new(InjectedLog {
      published: Vec::new(),
      clears: 0,
      transport: TransportSnapshot {
        stage: TransportStage::Ready,
        last_ack_sequence: None,
        ack_count: 0,
        lease_expiry_count: 0,
        clear_ack_count: 0,
        last_heartbeat: None,
        last_publish: None
      }
    }));
    let gate = Arc::new(MetadataGate {
      block_next: AtomicBool::new(false),
      started: Mutex::new(None),
      release: Mutex::new(None)
    });
    let mailbox = Arc::new(Mailbox::new());
    let ui = Arc::new(UiSync::new(config.clone()));
    let mut raw = AnFfxivPresenceStateV1::default();
    unsafe {
      positive_snapshot(
        core::ptr::null_mut(),
        &mut raw,
        size_of::<AnFfxivPresenceStateV1>() as u32
      );
    }
    raw.sample_sequence = 10;
    mailbox.try_state(OwnedState {
      value: raw,
      received_at: Instant::now(),
      captured_at: unix_seconds(),
      clear_epoch: mailbox.clear_epoch.load(Ordering::Acquire)
    });
    let worker_mailbox = Arc::clone(&mailbox);
    let worker_ui = Arc::clone(&ui);
    let worker_log = Arc::clone(&log);
    let worker_gate = Arc::clone(&gate);
    let worker_path = config_path.clone();
    let worker = thread::spawn(move || {
      worker_loop(
        worker_mailbox,
        worker_ui,
        Box::new(InjectedBackend {
          log: worker_log,
          gate: worker_gate
        }),
        Some(worker_path)
      )
    });
    wait_until(|| log.lock().unwrap().published.len() == 1);
    let published_before = log.lock().unwrap().published.len();
    let clears_before = log.lock().unwrap().clears;

    let (started_tx, started_rx) = channel();
    let (release_tx, release_rx) = channel();
    *gate.started.lock().unwrap() = Some(started_tx);
    *gate.release.lock().unwrap() = Some(release_rx);
    gate.block_next.store(true, Ordering::Release);
    raw.sample_sequence = 11;
    raw.sample_age_millis = 0;
    mailbox.try_state(OwnedState {
      value: raw,
      received_at: Instant::now(),
      captured_at: unix_seconds(),
      clear_epoch: mailbox.clear_epoch.load(Ordering::Acquire)
    });
    started_rx.recv_timeout(Duration::from_secs(2)).unwrap();

    // The worker receiver is contended. Sending through the production mailbox
    // must still admit the opt-out without waiting or dropping it.
    let receiver_guard = mailbox.control_receiver.lock().unwrap();
    let admission_started = Instant::now();
    if save_request {
      let mut disabled = config.clone();
      disabled.policy.consent_granted = false;
      assert!(mailbox.request_control(ControlRequest::Save(disabled)));
    } else {
      assert!(mailbox.request_control(ControlRequest::TogglePublishing));
    }
    assert!(admission_started.elapsed() < Duration::from_millis(250));
    release_tx.send(()).unwrap();
    wait_until(|| log.lock().unwrap().clears > clears_before);
    drop(receiver_guard);
    wait_until(|| matches!(load(&config_path), LoadResult::Loaded(value) if !value.policy.consent_granted));
    raw.sample_sequence = 12;
    mailbox.try_state(OwnedState {
      value: raw,
      received_at: Instant::now(),
      captured_at: unix_seconds(),
      clear_epoch: mailbox.clear_epoch.load(Ordering::Acquire)
    });
    wait_until(|| ui.try_read().is_some_and(|snapshot| snapshot.view.last_sequence >= 12));
    let log = log.lock().unwrap();
    assert_eq!(
      log.published.len(),
      published_before,
      "control must fence the fresh blocked result"
    );
    drop(log);
    mailbox.stopped.store(true, Ordering::Release);
    mailbox.request_clear_with(ClearCause::FrameInvalid);
    worker.join().unwrap();
    let _ = fs::remove_file(config_path);
  }
  println!("PHASE_C_WORKER_CONTROL_FENCE: contended toggle and consent-off save delivered without publication");
}

#[test]
fn changed_disk_config_fences_blocked_fresh_lookup_before_reload() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|error| error.into_inner());
  for future_version in [false, true] {
    let config_path = std::env::temp_dir().join(format!(
      "andromeda-richpresence-blocked-reload-{}-{}.json",
      std::process::id(),
      future_version as u8
    ));
    let mut config = PluginConfig::default();
    config.app_id = "12345678901234567".to_owned();
    config.policy.consent_granted = true;
    config.policy.snapshot_max_age_seconds = 60;
    config.policy.detail_template = "{playername}".to_owned();
    save(&config_path, &config).unwrap();
    let accepted_stamp = file_stamp(&config_path).unwrap();
    let log = Arc::new(Mutex::new(InjectedLog {
      published: Vec::new(),
      clears: 0,
      transport: TransportSnapshot {
        stage: TransportStage::Ready,
        last_ack_sequence: None,
        ack_count: 0,
        lease_expiry_count: 0,
        clear_ack_count: 0,
        last_heartbeat: None,
        last_publish: None
      }
    }));
    let gate = Arc::new(MetadataGate {
      block_next: AtomicBool::new(false),
      started: Mutex::new(None),
      release: Mutex::new(None)
    });
    let mailbox = Arc::new(Mailbox::new());
    let ui = Arc::new(UiSync::new(config.clone()));
    let mut raw = AnFfxivPresenceStateV1::default();
    unsafe {
      positive_snapshot(
        core::ptr::null_mut(),
        &mut raw,
        size_of::<AnFfxivPresenceStateV1>() as u32
      );
    }
    raw.sample_sequence = 10;
    mailbox.try_state(OwnedState {
      value: raw,
      received_at: Instant::now(),
      captured_at: unix_seconds(),
      clear_epoch: mailbox.clear_epoch.load(Ordering::Acquire)
    });
    let worker_mailbox = Arc::clone(&mailbox);
    let worker_ui = Arc::clone(&ui);
    let worker_log = Arc::clone(&log);
    let worker_gate = Arc::clone(&gate);
    let worker_path = config_path.clone();
    let worker = thread::spawn(move || {
      worker_loop(
        worker_mailbox,
        worker_ui,
        Box::new(InjectedBackend {
          log: worker_log,
          gate: worker_gate
        }),
        Some(worker_path)
      )
    });
    wait_until(|| log.lock().unwrap().published.len() == 1);
    let clears_before = log.lock().unwrap().clears;
    let (started_tx, started_rx) = channel();
    let (release_tx, release_rx) = channel();
    *gate.started.lock().unwrap() = Some(started_tx);
    *gate.release.lock().unwrap() = Some(release_rx);
    gate.block_next.store(true, Ordering::Release);
    raw.sample_sequence = 11;
    raw.sample_age_millis = 0;
    raw.character_name.fill(0);
    raw.character_name[..3].copy_from_slice(b"Bob");
    mailbox.try_state(OwnedState {
      value: raw,
      received_at: Instant::now(),
      captured_at: unix_seconds(),
      clear_epoch: mailbox.clear_epoch.load(Ordering::Acquire)
    });
    started_rx.recv_timeout(Duration::from_secs(2)).unwrap();

    if future_version {
      fs::write(&config_path, br#"{"version":99,"app_id":"12345678901234567"}"#).unwrap();
    } else {
      let mut disabled = config.clone();
      disabled.policy.consent_granted = false;
      save(&config_path, &disabled).unwrap();
    }
    if file_stamp(&config_path) == Some(accepted_stamp) {
      fs::File::open(&config_path)
        .unwrap()
        .set_times(fs::FileTimes::new().set_modified(SystemTime::now() + Duration::from_secs(60)))
        .unwrap();
    }
    assert_ne!(file_stamp(&config_path), Some(accepted_stamp));
    release_tx.send(()).unwrap();
    wait_until(|| log.lock().unwrap().clears > clears_before);
    assert_eq!(
      log.lock().unwrap().published.len(),
      1,
      "changed config must discard the blocked fresh result"
    );
    wait_until(|| {
      ui.try_read().is_some_and(|snapshot| {
        if future_version {
          snapshot.view.status.contains("Configuration version 99")
        } else {
          !snapshot.config.policy.consent_granted
        }
      })
    });
    assert_eq!(log.lock().unwrap().published.len(), 1);
    save(&config_path, &config).unwrap();
    wait_until(|| {
      ui.try_read()
        .is_some_and(|snapshot| snapshot.config.policy.consent_granted)
    });
    raw.sample_sequence = 12;
    mailbox.try_state(OwnedState {
      value: raw,
      received_at: Instant::now(),
      captured_at: unix_seconds(),
      clear_epoch: mailbox.clear_epoch.load(Ordering::Acquire)
    });
    wait_until(|| log.lock().unwrap().published.len() == 2);
    mailbox.stopped.store(true, Ordering::Release);
    mailbox.request_clear_with(ClearCause::FrameInvalid);
    worker.join().unwrap();
    let _ = fs::remove_file(config_path);
  }
  println!(
    "PHASE_C_WORKER_BLOCKED_RELOAD: changed consent and future config fenced before reload, valid config recovered"
  );
}

#[test]
fn worker_copied_table_publishes_all_joined_values_and_fails_closed() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|error| error.into_inner());
  let run = |mode: i32, consent: bool| {
    COPY_MODE.store(mode, Ordering::Release);
    let log = Arc::new(Mutex::new(InjectedLog {
      published: Vec::new(),
      clears: 0,
      transport: TransportSnapshot {
        stage: TransportStage::Ready,
        last_ack_sequence: None,
        ack_count: 0,
        lease_expiry_count: 0,
        clear_ack_count: 0,
        last_heartbeat: None,
        last_publish: None
      }
    }));
    let config_path = std::env::temp_dir().join(format!(
      "andromeda-richpresence-copied-{}-{}.json",
      std::process::id(),
      mode
    ));
    let mut config = PluginConfig::default();
    config.app_id = "12345678901234567".to_owned();
    config.language = "English".to_owned();
    config.policy.consent_granted = consent;
    config.policy.snapshot_max_age_seconds = 60;
    config.policy.show_afk = false;
    config.policy.abbreviate_job = true;
    config.policy.detail_template = if mode == 3 {
      "{playername}".to_owned()
    } else {
      "{world}|{homeworld}|{dc}|{location}|{status}".to_owned()
    };
    config.policy.state_template = if mode == 3 { "safe" } else { "{job}" }.to_owned();
    save(&config_path, &config).unwrap();

    let mailbox = Arc::new(Mailbox::new());
    let ui = Arc::new(UiSync::new(config));
    let mut raw = AnFfxivPresenceStateV1::default();
    unsafe {
      positive_snapshot(
        core::ptr::null_mut(),
        &mut raw,
        size_of::<AnFfxivPresenceStateV1>() as u32
      )
    };
    raw.sample_sequence = 100 + mode as u64;
    raw.current_world_id = 11;
    raw.home_world_id = 12;
    raw.territory_id = 31;
    raw.job_id = 51;
    raw.online_status_id = 61;
    COPY_METADATA_CALLS.store(0, Ordering::Release);
    COPY_WORLD_ROWS.store(0, Ordering::Release);
    COPY_DC_ROW.store(0, Ordering::Release);
    COPY_PLACE_ROW.store(0, Ordering::Release);
    mailbox.try_state(OwnedState {
      value: raw,
      received_at: Instant::now(),
      captured_at: unix_seconds(),
      clear_epoch: mailbox.clear_epoch.load(Ordering::Acquire)
    });
    let worker_mailbox = Arc::clone(&mailbox);
    let worker_ui = Arc::clone(&ui);
    let worker_log = Arc::clone(&log);
    let capability = DataCapability::from_table(&COPIED_DATA, &COPY_MODE as *const _ as usize).unwrap();
    let worker_config_path = config_path.clone();
    let worker = thread::spawn(move || {
      worker_loop(
        worker_mailbox,
        worker_ui,
        Box::new(CopiedBackend {
          capability,
          log: worker_log
        }),
        Some(worker_config_path)
      )
    });
    wait_until(|| {
      let log = log.lock().unwrap();
      if mode == 0 && consent {
        !log.published.is_empty()
      } else if !consent {
        ui.try_read()
          .is_some_and(|snapshot| snapshot.view.status.contains("metadata unavailable"))
      } else {
        log.published.is_empty() &&
          (log.clears > 0 ||
            ui.try_read()
              .is_some_and(|snapshot| snapshot.view.status.contains("metadata")))
      }
    });
    let result = log.lock().unwrap();
    if mode == 0 && consent {
      assert_eq!(result.published.len(), 1);
      let activity = &result.published[0].activity;
      assert_eq!(
        activity.details.as_deref(),
        Some("Current World|Home World|Crystal DC|Joined Place|Exact Online")
      );
      assert_eq!(activity.state.as_deref(), Some("CJB"));
      assert_eq!(
        activity
          .assets
          .as_ref()
          .and_then(|assets| assets.large_image.as_deref()),
        Some("li_7")
      );
      assert!(COPY_METADATA_CALLS.load(Ordering::Acquire) > 0);
      assert_eq!(COPY_WORLD_ROWS.load(Ordering::Acquire), 3);
      assert_eq!(COPY_DC_ROW.load(Ordering::Acquire), 21);
      assert_eq!(COPY_PLACE_ROW.load(Ordering::Acquire), 41);
      assert_ne!(raw.current_world_id, raw.home_world_id);
      assert_ne!(COPY_DC_ROW.load(Ordering::Acquire), u32::from(raw.current_world_id));
      assert_ne!(COPY_DC_ROW.load(Ordering::Acquire), u32::from(raw.home_world_id));
      assert_ne!(COPY_PLACE_ROW.load(Ordering::Acquire), raw.territory_id);
      println!("PHASE_C_WORKER_POSITIVE_BODY: sparse ordinals, distinct joins, exact abbreviation/status");
    } else {
      assert!(
        result.published.is_empty(),
        "mode {mode} must never publish partial metadata"
      );
      if !consent {
        assert_eq!(COPY_METADATA_CALLS.load(Ordering::Acquire), 0);
      }
    }
    drop(result);
    mailbox.stopped.store(true, Ordering::Release);
    mailbox.request_clear_with(ClearCause::FrameInvalid);
    worker.join().unwrap();
    let _ = fs::remove_file(config_path);
  };

  run(0, true);
  // Consent-off must not even activate the copied table, while absent rows,
  // revoked/stale callbacks, schema, and language all clear without fallback.
  run(0, false);
  // Mutation guard: disabling only row-values after valid discovery must also
  // prevent publication, proving the positive body observes copied values.
  for mode in [1, 2, 3, 4, 5, 6] {
    run(mode, true);
  }
  COPY_MODE.store(0, Ordering::Release);
}

#[test]
fn exported_plugin_uses_fake_presence_callback_and_revocation_clears() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|error| error.into_inner());
  FAKE_STATUS.store(AN_OK, Ordering::Release);
  let host = AnHostV1 {
    header: AnHeader {
      struct_size: size_of::<AnHostV1>() as u32,
      major: 1,
      minor: 0
    },
    session_context: core::ptr::null_mut(),
    log: None,
    query_interface: Some(fake_query)
  };
  let mut descriptor = AnPluginV1::default();
  let status = unsafe {
    andromeda_plugin_entry(
      1,
      (&host as *const AnHostV1).cast::<AnHeader>(),
      (&mut descriptor as *mut AnPluginV1).cast::<c_void>(),
      size_of::<AnPluginV1>() as u32
    )
  };
  assert_eq!(status, AN_OK);
  let start = descriptor.start.unwrap();
  let frame = descriptor.frame.unwrap();
  let stop = descriptor.stop.unwrap();
  assert_eq!(unsafe { start(descriptor.plugin_context, &host) }, AN_OK);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 1, 1) }, AN_OK);
  FAKE_STATUS.store(AN_STATUS_REVOKED, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 2, 2) }, AN_OK);
  assert_eq!(unsafe { stop(descriptor.plugin_context, 0) }, AN_OK);
}

#[test]
fn worker_clear_transition_is_idempotent_and_rearms_after_fresh_publish() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|error| error.into_inner());
  let config_path = std::env::temp_dir().join(format!(
    "andromeda-richpresence-clear-transition-{}.json",
    std::process::id()
  ));
  let mut config = PluginConfig::default();
  config.app_id = "12345678901234567".to_owned();
  config.policy.consent_granted = true;
  config.policy.snapshot_max_age_seconds = 60;
  config.policy.detail_template = "{playername}".to_owned();
  save(&config_path, &config).unwrap();

  let log = Arc::new(Mutex::new(InjectedLog {
    published: Vec::new(),
    clears: 0,
    transport: TransportSnapshot {
      stage: TransportStage::Ready,
      last_ack_sequence: None,
      ack_count: 0,
      lease_expiry_count: 0,
      clear_ack_count: 0,
      last_heartbeat: None,
      last_publish: None
    }
  }));
  let gate = Arc::new(MetadataGate {
    block_next: AtomicBool::new(false),
    started: Mutex::new(None),
    release: Mutex::new(None)
  });
  let mailbox = Arc::new(Mailbox::new());
  let ui = Arc::new(UiSync::new(config.clone()));
  let mut raw = AnFfxivPresenceStateV1::default();
  FAKE_STATUS.store(AN_OK, Ordering::Release);
  unsafe {
    positive_snapshot(
      core::ptr::null_mut(),
      &mut raw,
      size_of::<AnFfxivPresenceStateV1>() as u32
    );
  }
  raw.sample_sequence = 1;
  mailbox.try_state(OwnedState {
    value: raw,
    received_at: Instant::now(),
    captured_at: unix_seconds(),
    clear_epoch: mailbox.clear_epoch.load(Ordering::Acquire)
  });
  let worker_mailbox = Arc::clone(&mailbox);
  let worker_ui = Arc::clone(&ui);
  let worker_log = Arc::clone(&log);
  let worker_gate = Arc::clone(&gate);
  let worker_path = config_path.clone();
  let worker = thread::spawn(move || {
    worker_loop(
      worker_mailbox,
      worker_ui,
      Box::new(InjectedBackend {
        log: worker_log,
        gate: worker_gate
      }),
      Some(worker_path)
    )
  });

  wait_until(|| log.lock().unwrap().published.len() == 1);
  let clears_after_publish = log.lock().unwrap().clears;

  // No new input crosses the two-second lease.  The first expiry is the only
  // plugin clear; several additional worker ticks must remain quiet.
  thread::sleep(TRANSPORT_LEASE + Duration::from_millis(150));
  wait_until(|| log.lock().unwrap().clears == clears_after_publish + 1);
  thread::sleep(Duration::from_millis(150));
  assert_eq!(log.lock().unwrap().clears, clears_after_publish + 1);

  // A later accepted sequence re-arms the active -> cleared transition.
  raw.sample_sequence = 2;
  mailbox.try_state(OwnedState {
    value: raw,
    received_at: Instant::now(),
    captured_at: unix_seconds(),
    clear_epoch: mailbox.clear_epoch.load(Ordering::Acquire)
  });
  wait_until(|| log.lock().unwrap().published.len() == 2);
  assert_eq!(log.lock().unwrap().clears, clears_after_publish + 1);
  wait_until(|| {
    ui.try_read().is_some_and(|snapshot| {
      snapshot.view.status.contains("last clear:") &&
        snapshot.view.status.contains("cause: input-lease") &&
        snapshot.view.status.contains("event count: 1")
    })
  });

  // Keep supplying fresh sequenced snapshots for longer than the lease.  This
  // proves the lease is refreshed by input, rather than merely hiding clear
  // calls after the first expiry.
  let steady_start = Instant::now();
  let mut sequence = 3;
  while steady_start.elapsed() <= TRANSPORT_LEASE + Duration::from_millis(150) {
    raw.sample_sequence = sequence;
    mailbox.try_state(OwnedState {
      value: raw,
      received_at: Instant::now(),
      captured_at: unix_seconds(),
      clear_epoch: mailbox.clear_epoch.load(Ordering::Acquire)
    });
    sequence += 1;
    thread::sleep(Duration::from_millis(100));
  }
  wait_until(|| log.lock().unwrap().published.len() >= 3);
  let steady_log = log.lock().unwrap();
  assert!(
    steady_log.published.len() >= 3,
    "fresh snapshots must publish positively"
  );
  assert_eq!(steady_log.clears, clears_after_publish + 1);
  drop(steady_log);

  // Consent-off remains an immediate, single clear transition after the
  // rearmed publication; idle ticks must not repeat it.
  assert!(mailbox.request_control(ControlRequest::TogglePublishing));
  wait_until(|| log.lock().unwrap().clears == clears_after_publish + 2);
  thread::sleep(Duration::from_millis(150));
  assert_eq!(log.lock().unwrap().clears, clears_after_publish + 2);

  mailbox.stopped.store(true, Ordering::Release);
  mailbox.request_clear_with(ClearCause::FrameInvalid);
  worker.join().unwrap();
  let _ = fs::remove_file(config_path);
  println!(
    "RICH_PRESENCE_CLEAR_STORM_WORKER_BODY: accepted activity, one lease clear, fresh recovery, steady publication, consent-off one clear"
  );
}

#[test]
fn prp_reopens_after_save_closes_settings() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|error| error.into_inner());
  COMMAND_OPEN_SETTINGS.store(false, Ordering::Release);
  FAKE_PANEL_CALLS.store(0, Ordering::Release);
  FAKE_TITLEBAR_CLOSE.store(false, Ordering::Release);
  FAKE_SAVE_CLICKED.store(false, Ordering::Release);
  FAKE_SAVE_CLICKS.store(0, Ordering::Release);
  FAKE_STATUS.store(AN_OK, Ordering::Release);

  let host = AnHostV1 {
    header: AnHeader {
      struct_size: size_of::<AnHostV1>() as u32,
      major: 1,
      minor: 0
    },
    session_context: core::ptr::null_mut(),
    log: None,
    query_interface: Some(fake_query)
  };
  let mut descriptor = AnPluginV1::default();
  assert_eq!(
    unsafe {
      andromeda_plugin_entry(
        1,
        (&host as *const AnHostV1).cast::<AnHeader>(),
        (&mut descriptor as *mut AnPluginV1).cast::<c_void>(),
        size_of::<AnPluginV1>() as u32
      )
    },
    AN_OK
  );
  let start = descriptor.start.unwrap();
  let frame = descriptor.frame.unwrap();
  let stop = descriptor.stop.unwrap();
  assert_eq!(unsafe { start(descriptor.plugin_context, &host) }, AN_OK);

  let callback_raw = FAKE_COMMAND_CALLBACK.load(Ordering::Acquire);
  assert_ne!(callback_raw, 0, "start must register the /prp callback");
  let callback: AnCommandCallback = unsafe { core::mem::transmute(callback_raw) };
  let token = b"prp";
  let invocation = AnCommandInvocationV1 {
    header: AnHeader {
      struct_size: size_of::<AnCommandInvocationV1>() as u32,
      major: 1,
      minor: 0
    },
    reserved: 0,
    token: AnStr {
      ptr: token.as_ptr(),
      len: token.len() as u64
    },
    arguments: AnStr::default()
  };
  let userdata = FAKE_COMMAND_USERDATA.load(Ordering::Acquire) as *mut c_void;

  // `/prp` opens the settings surface on the next frame.
  assert_eq!(unsafe { callback(userdata, &invocation) }, AN_OK);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 1, 1) }, AN_OK);

  // The fake host now clicks the real Save settings button while the surface
  // is open. Save must close the surface during this frame.
  FAKE_SAVE_CLICKED.store(true, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 2, 2) }, AN_OK);
  assert_eq!(
    FAKE_PANEL_CALLS.load(Ordering::Acquire),
    2,
    "the open frame and the save frame must both draw settings"
  );
  assert_eq!(FAKE_SAVE_CLICKS.load(Ordering::Acquire), 1);

  // A following frame without a command observes the saved closed state.
  assert_eq!(unsafe { frame(descriptor.plugin_context, 3, 3) }, AN_OK);
  assert_eq!(FAKE_PANEL_CALLS.load(Ordering::Acquire), 2);

  // A later command must reopen the same settings surface after Save closed it.
  assert_eq!(unsafe { callback(userdata, &invocation) }, AN_OK);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 4, 4) }, AN_OK);
  assert_eq!(FAKE_PANEL_CALLS.load(Ordering::Acquire), 3);

  // A host title-bar close is also synchronized through panel_ex, so the next
  // command can reopen rather than inheriting stale host window state.
  FAKE_TITLEBAR_CLOSE.store(true, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 5, 5) }, AN_OK);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 6, 6) }, AN_OK);
  assert_eq!(FAKE_PANEL_CALLS.load(Ordering::Acquire), 4);
  assert_eq!(unsafe { callback(userdata, &invocation) }, AN_OK);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 7, 7) }, AN_OK);
  assert_eq!(FAKE_PANEL_CALLS.load(Ordering::Acquire), 5);

  assert_eq!(unsafe { stop(descriptor.plugin_context, 0) }, AN_OK);
}

#[test]
fn exported_frame_worker_metadata_sink_pipeline_dedupes_and_durably_clears() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|error| error.into_inner());
  FAKE_STATUS.store(AN_OK, Ordering::Release);
  FAKE_SEQUENCE.store(1, Ordering::Release);
  FAKE_AGE.store(0, Ordering::Release);
  FAKE_OWNER.store(10, Ordering::Release);
  FAKE_CONTINUITY.store(20, Ordering::Release);

  let log = Arc::new(Mutex::new(InjectedLog {
    published: Vec::new(),
    clears: 0,
    transport: TransportSnapshot {
      stage: TransportStage::Ready,
      last_ack_sequence: None,
      ack_count: 0,
      lease_expiry_count: 0,
      clear_ack_count: 0,
      last_heartbeat: None,
      last_publish: None
    }
  }));
  let (started_tx, started_rx) = channel();
  let (release_tx, release_rx) = channel();
  let gate = Arc::new(MetadataGate {
    block_next: AtomicBool::new(false),
    started: Mutex::new(Some(started_tx)),
    release: Mutex::new(Some(release_rx))
  });

  let config_path = std::env::temp_dir().join(format!(
    "andromeda-richpresence-e2e-{}-{}.json",
    std::process::id(),
    FAKE_SEQUENCE.load(Ordering::Acquire)
  ));
  let mut config = PluginConfig::default();
  config.app_id = "12345678901234567".to_owned();
  config.game_path = "fixture-game".to_owned();
  config.policy.consent_granted = true;
  config.policy.snapshot_max_age_seconds = 1;
  config.policy.detail_template = "{playername}".to_owned();
  config.policy.state_template = "Lv {level}".to_owned();
  save(&config_path, &config).unwrap();
  install_test_worker_setup(TestWorkerSetup {
    legacy_policy: true,
    config_path: config_path.clone(),
    backend: Box::new(InjectedBackend {
      log: Arc::clone(&log),
      gate: Arc::clone(&gate)
    })
  });

  let host = AnHostV1 {
    header: AnHeader {
      struct_size: size_of::<AnHostV1>() as u32,
      major: 1,
      minor: 0
    },
    session_context: core::ptr::null_mut(),
    log: None,
    query_interface: Some(fake_query)
  };
  let mut descriptor = AnPluginV1::default();
  assert_eq!(
    unsafe {
      andromeda_plugin_entry(
        1,
        (&host as *const AnHostV1).cast::<AnHeader>(),
        (&mut descriptor as *mut AnPluginV1).cast::<c_void>(),
        size_of::<AnPluginV1>() as u32
      )
    },
    AN_OK
  );
  let start = descriptor.start.unwrap();
  let frame = descriptor.frame.unwrap();
  let stop = descriptor.stop.unwrap();
  assert_eq!(unsafe { start(descriptor.plugin_context, &host) }, AN_OK);

  // This is the real exported ABI callback. It queues the fixed-size native
  // value; the worker then opens injected metadata, maps it, and records the
  // resulting transport payload.
  assert_eq!(unsafe { frame(descriptor.plugin_context, 1, 1) }, AN_OK);
  wait_until(|| log.lock().unwrap().published.len() == 1);
  {
    let log = log.lock().unwrap();
    assert_eq!(log.published[0].activity.details.as_deref(), Some("Alice"));
    assert!(log.published[0].activity.state.is_some());
    assert_eq!(
      log.published[0]
        .activity
        .assets
        .as_ref()
        .and_then(|assets| assets.large_image.as_deref()),
      Some("li_7")
    );
  }

  // Repeated native frames with the same mapped activity are not resent
  // immediately; the publish gate retains its one-second keepalive policy.
  FAKE_SEQUENCE.store(2, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 2, 2) }, AN_OK);
  std::thread::sleep(Duration::from_millis(100));
  assert_eq!(log.lock().unwrap().published.len(), 1);

  // Metadata time counts against sample freshness. The sample is captured
  // before the blocking metadata operation and must clear rather than being
  // re-timestamped after the operation completes.
  gate.block_next.store(true, Ordering::Release);
  FAKE_SEQUENCE.store(3, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 3, 3) }, AN_OK);
  started_rx.recv_timeout(Duration::from_secs(2)).unwrap();
  std::thread::sleep(Duration::from_millis(2_200));
  let clears_before_metadata_expiry = log.lock().unwrap().clears;
  release_tx.send(()).unwrap();
  wait_until(|| log.lock().unwrap().clears > clears_before_metadata_expiry);
  assert_eq!(log.lock().unwrap().published.len(), 1);

  // Block metadata I/O again, then revoke readiness. The queued sample must
  // be rejected after mapping rather than published after the clear epoch.
  let (started_tx, started_rx) = channel();
  let (release_tx, release_rx) = channel();
  *gate.started.lock().unwrap() = Some(started_tx);
  *gate.release.lock().unwrap() = Some(release_rx);
  gate.block_next.store(true, Ordering::Release);
  FAKE_SEQUENCE.store(4, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 4, 4) }, AN_OK);
  started_rx.recv_timeout(Duration::from_secs(2)).unwrap();
  let clears_before_epoch = log.lock().unwrap().clears;
  FAKE_STATUS.store(AN_STATUS_NOT_READY, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 5, 5) }, AN_OK);
  release_tx.send(()).unwrap();
  thread::sleep(Duration::from_millis(150));
  assert_eq!(
    log.lock().unwrap().clears,
    clears_before_epoch,
    "NOT_READY after an already-cleared transition must not enqueue a duplicate clear"
  );
  assert_eq!(log.lock().unwrap().published.len(), 1);

  // An old sample age clears even when its sequence is otherwise fresh.
  FAKE_STATUS.store(AN_OK, Ordering::Release);
  FAKE_AGE.store(60_000, Ordering::Release);
  FAKE_SEQUENCE.store(6, Ordering::Release);
  let clears_before_stale = log.lock().unwrap().clears;
  assert_eq!(unsafe { frame(descriptor.plugin_context, 6, 6) }, AN_OK);
  thread::sleep(Duration::from_millis(150));
  assert_eq!(log.lock().unwrap().clears, clears_before_stale);
  let clears_after_stale = log.lock().unwrap().clears;

  // Revocation also crosses the exported callback boundary and leaves the
  // worker with no publishable state.
  FAKE_AGE.store(0, Ordering::Release);
  FAKE_STATUS.store(AN_STATUS_REVOKED, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 7, 7) }, AN_OK);
  thread::sleep(Duration::from_millis(150));
  assert_eq!(log.lock().unwrap().clears, clears_after_stale);
  assert_eq!(unsafe { stop(descriptor.plugin_context, 0) }, AN_OK);
  let _ = fs::remove_file(config_path);
}

#[path = "silence_tests.rs"]
mod silence_tests;
#[path = "upstream_overlap_tests.rs"]
mod upstream_overlap_tests;
#[path = "upstream_tests.rs"]
mod upstream_tests;

fn wait_until(mut predicate: impl FnMut() -> bool) {
  let deadline = Instant::now() + Duration::from_secs(3);
  while Instant::now() < deadline {
    if predicate() {
      return;
    }
    std::thread::sleep(Duration::from_millis(10));
  }
  assert!(predicate(), "timed out waiting for worker state");
}

#[test]
fn revocation_handle_reclaims_constructed_transport_without_joining() {
  let commands = Arc::new(Mutex::new(Vec::new()));
  let connector_commands = Arc::clone(&commands);
  let mut config = TransportConfig::new("12345678901234567");
  config.io_timeout = Duration::from_secs(1);
  config.reconnect_initial = Duration::from_millis(5);
  let mut transport = DiscordIpc::with_connector(config, move || {
    Ok(Box::new(RevocationStream::new(Arc::clone(&connector_commands)))
      as Box<dyn andromeda_richpresence_transport::IpcStream>)
  })
  .unwrap();
  transport.heartbeat(SOURCE, 1).unwrap();
  transport
    .publish(PresenceSample::new(
      SOURCE,
      1,
      andromeda_richpresence_transport::Activity::new("held")
    ))
    .unwrap();
  wait_until(|| transport.status_snapshot().ack_count > 0);
  assert!(transport.current_activity_generation().is_some());
  let handle = transport.revocation_handle();
  assert!(handle.clear().is_ok());
  wait_until(|| transport.status_snapshot().clear_ack_count > 0);
  assert!(
    commands
      .lock()
      .unwrap()
      .iter()
      .any(|command| { command["cmd"] == "SET_ACTIVITY" && command["args"]["activity"].is_null() })
  );
  transport.stop();
  transport.wait_stopped();
}

#[test]
fn constructed_transport_ticketed_silence_recovers_and_holds_again() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|error| error.into_inner());
  let commands = Arc::new(Mutex::new(Vec::new()));
  let connector_commands = Arc::clone(&commands);
  let mut config = TransportConfig::new("12345678901234567");
  config.freshness_lease = Duration::from_secs(2);
  let transport = DiscordIpc::with_connector(config, move || {
    Ok(Box::new(RevocationStream::new(Arc::clone(&connector_commands)))
      as Box<dyn andromeda_richpresence_transport::IpcStream>)
  })
  .unwrap();
  let mut transport = transport;
  let first_received = Instant::now();
  let first_unresolved = SilenceIngress::new(1, 1, first_received, false, false);
  let first_ticket = transport.admit_input(first_unresolved).unwrap();
  transport.heartbeat(SOURCE, 1).unwrap();
  let first_validated = SilenceIngress::new(1, 1, first_received, true, true);
  transport.record_silence_ingress(first_validated).unwrap();
  transport
    .publish_with_admission_and_silence(
      first_ticket,
      PresenceSample::new(
        SOURCE,
        1,
        andromeda_richpresence_transport::Activity::new("same activity")
      ),
      Some(SilencePermissionCandidate::new(first_validated))
    )
    .unwrap();
  wait_until(|| {
    commands
      .lock()
      .unwrap()
      .iter()
      .any(|command| command["args"]["activity"].is_object())
  });
  assert!(transport.current_activity_generation().is_some());
  let initial_command_count = commands.lock().unwrap().len();
  wait_until(|| transport.current_hold_reason() == Some(andromeda_richpresence_transport::HoldReason::Silence));
  assert_eq!(commands.lock().unwrap().len(), initial_command_count);

  let recovery_received = Instant::now();
  let recovery_unresolved = SilenceIngress::new(1, 2, recovery_received, false, false);
  let recovery_ticket = transport.admit_input(recovery_unresolved).unwrap();
  let recovery_validated = SilenceIngress::new(1, 2, recovery_received, true, true);
  transport.record_silence_ingress(recovery_validated).unwrap();
  transport.heartbeat(SOURCE, 2).unwrap();
  transport
    .publish_with_admission_and_silence(
      recovery_ticket,
      PresenceSample::new(
        SOURCE,
        2,
        andromeda_richpresence_transport::Activity::new("same activity")
      ),
      Some(SilencePermissionCandidate::new(recovery_validated))
    )
    .unwrap();
  wait_until(|| commands.lock().unwrap().len() == initial_command_count + 1);
  assert_eq!(transport.current_hold_reason(), None);
  wait_until(|| transport.current_hold_reason() == Some(andromeda_richpresence_transport::HoldReason::Silence));
  assert_eq!(commands.lock().unwrap().len(), initial_command_count + 1);
  transport.stop();
  transport.wait_stopped();
}

#[test]
fn worker_hard_clear_revokes_constructed_held_transport_while_metadata_is_blocked() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|error| error.into_inner());
  let config_path = std::env::temp_dir().join(format!("andromeda-richpresence-revocation-{}.json", std::process::id()));
  let mut config = PluginConfig::default();
  config.app_id = "12345678901234567".to_owned();
  config.policy.consent_granted = true;
  config.policy.detail_template = "{playername}".to_owned();
  save(&config_path, &config).unwrap();
  let commands = Arc::new(Mutex::new(Vec::new()));
  let (started_tx, started_rx) = channel();
  let (release_tx, release_rx) = channel();
  let gate = Arc::new(MetadataGate {
    block_next: AtomicBool::new(false),
    started: Mutex::new(None),
    release: Mutex::new(None)
  });
  let mailbox = Arc::new(Mailbox::new());
  let ui = Arc::new(UiSync::new(config.clone()));
  let worker_mailbox = Arc::clone(&mailbox);
  let worker_ui = Arc::clone(&ui);
  let worker_config_path = config_path.clone();
  let worker = thread::spawn({
    let gate = Arc::clone(&gate);
    let commands = Arc::clone(&commands);
    move || {
      worker_loop(
        worker_mailbox,
        worker_ui,
        Box::new(RevocationBackend { gate, commands }),
        Some(worker_config_path)
      );
    }
  });
  let mut handle = WorkerHandle {
    mailbox: Arc::clone(&mailbox),
    ui: Arc::clone(&ui),
    thread: Some(worker)
  };

  let mut first = AnFfxivPresenceStateV1::default();
  FAKE_ABSENCE.store(false, Ordering::Release);
  FAKE_SEQUENCE.store(1, Ordering::Release);
  unsafe {
    fake_snapshot(
      core::ptr::null_mut(),
      &mut first,
      size_of::<AnFfxivPresenceStateV1>() as u32
    )
  };
  mailbox.try_state(OwnedState {
    value: first,
    received_at: Instant::now(),
    captured_at: unix_seconds(),
    clear_epoch: mailbox.clear_epoch.load(Ordering::Acquire)
  });
  wait_until(|| {
    commands
      .lock()
      .unwrap()
      .iter()
      .any(|command| command["args"]["activity"].is_object())
  });

  // Establish the real transport's ACKed activity generation and enter the
  // indefinite hold through a valid absence observation. The UI status is
  // updated only after retain_existing succeeds and the hold is authorized.
  FAKE_ABSENCE.store(true, Ordering::Release);
  FAKE_SEQUENCE.store(2, Ordering::Release);
  let mut absence = AnFfxivPresenceStateV1::default();
  unsafe {
    fake_snapshot(
      core::ptr::null_mut(),
      &mut absence,
      size_of::<AnFfxivPresenceStateV1>() as u32
    )
  };
  mailbox.hold_epoch.fetch_add(1, Ordering::AcqRel);
  mailbox.try_state(OwnedState {
    value: absence,
    received_at: Instant::now(),
    captured_at: unix_seconds(),
    clear_epoch: mailbox.clear_epoch.load(Ordering::Acquire)
  });
  wait_until(|| {
    ui.try_read()
      .is_some_and(|snapshot| snapshot.view.status.contains("retained existing activity"))
  });
  assert_eq!(
    commands
      .lock()
      .unwrap()
      .iter()
      .filter(|command| command["args"]["activity"].is_object())
      .count(),
    1
  );
  FAKE_ABSENCE.store(false, Ordering::Release);

  // First exercise config control while the real transport is in the
  // indefinite held state. The worker is blocked in metadata, so Save must
  // revoke the held activity before the lookup returns.
  *gate.started.lock().unwrap() = Some(started_tx);
  *gate.release.lock().unwrap() = Some(release_rx);
  gate.block_next.store(true, Ordering::Release);
  let mut second = first;
  second.sample_sequence = 3;
  mailbox.try_state(OwnedState {
    value: second,
    received_at: Instant::now(),
    captured_at: unix_seconds(),
    clear_epoch: mailbox.clear_epoch.load(Ordering::Acquire)
  });
  started_rx.recv_timeout(Duration::from_secs(2)).unwrap();

  assert!(mailbox.request_control(ControlRequest::Save(config.clone())));
  wait_until(|| {
    commands
      .lock()
      .unwrap()
      .iter()
      .filter(|command| command["args"]["activity"].is_null())
      .count() >=
      1
  });
  release_tx.send(()).unwrap();
  wait_until(|| {
    ui.try_read()
      .is_some_and(|snapshot| snapshot.view.status.contains("Configuration saved"))
  });

  // Re-establish a fresh ACKed generation and valid retained absence, then
  // separately exercise an explicit hard NOT_READY clear during a second
  // blocked metadata lookup.
  let mut recovered = first;
  recovered.sample_sequence = 4;
  mailbox.try_state(OwnedState {
    value: recovered,
    received_at: Instant::now(),
    captured_at: unix_seconds(),
    clear_epoch: mailbox.clear_epoch.load(Ordering::Acquire)
  });
  wait_until(|| {
    commands
      .lock()
      .unwrap()
      .iter()
      .filter(|command| command["args"]["activity"].is_object())
      .count() ==
      2
  });
  FAKE_ABSENCE.store(true, Ordering::Release);
  FAKE_SEQUENCE.store(5, Ordering::Release);
  let mut second_absence = AnFfxivPresenceStateV1::default();
  unsafe {
    fake_snapshot(
      core::ptr::null_mut(),
      &mut second_absence,
      size_of::<AnFfxivPresenceStateV1>() as u32
    )
  };
  mailbox.hold_epoch.fetch_add(1, Ordering::AcqRel);
  mailbox.try_state(OwnedState {
    value: second_absence,
    received_at: Instant::now(),
    captured_at: unix_seconds(),
    clear_epoch: mailbox.clear_epoch.load(Ordering::Acquire)
  });
  wait_until(|| {
    ui.try_read()
      .is_some_and(|snapshot| snapshot.view.status.contains("retained existing activity"))
  });
  FAKE_ABSENCE.store(false, Ordering::Release);

  let (started_tx, started_rx) = channel();
  let (release_tx, release_rx) = channel();
  *gate.started.lock().unwrap() = Some(started_tx);
  *gate.release.lock().unwrap() = Some(release_rx);
  gate.block_next.store(true, Ordering::Release);
  let mut third = first;
  third.sample_sequence = 6;
  mailbox.try_state(OwnedState {
    value: third,
    received_at: Instant::now(),
    captured_at: unix_seconds(),
    clear_epoch: mailbox.clear_epoch.load(Ordering::Acquire)
  });
  started_rx.recv_timeout(Duration::from_secs(2)).unwrap();

  let sets_before_clear = commands
    .lock()
    .unwrap()
    .iter()
    .filter(|command| command["args"]["activity"].is_object())
    .count();
  mailbox.request_clear_with(ClearCause::FrameNotReady);
  wait_until(|| {
    commands
      .lock()
      .unwrap()
      .iter()
      .filter(|command| command["args"]["activity"].is_null())
      .count() >=
      2
  });
  assert_eq!(
    commands
      .lock()
      .unwrap()
      .iter()
      .filter(|command| command["args"]["activity"].is_object())
      .count(),
    2
  );
  handle.stop();
  release_tx.send(()).unwrap();
  thread::sleep(Duration::from_millis(100));
  assert_eq!(
    commands
      .lock()
      .unwrap()
      .iter()
      .filter(|command| command["args"]["activity"].is_object())
      .count(),
    sets_before_clear
  );
  let _ = fs::remove_file(&config_path);
}

#[test]
fn exported_absence_one_shot_handoff_survives_state_contention() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|error| error.into_inner());
  FAKE_STATUS.store(AN_OK, Ordering::Release);
  FAKE_ABSENCE.store(false, Ordering::Release);
  FAKE_SEQUENCE.store(1, Ordering::Release);
  FAKE_AGE.store(0, Ordering::Release);
  FAKE_RETAINS.store(0, Ordering::Release);
  FAKE_ACKED.store(true, Ordering::Release);
  FAKE_RETAIN_STALE.store(false, Ordering::Release);
  FAKE_RETAIN_GENERATION.store(false, Ordering::Release);

  let log = Arc::new(Mutex::new(InjectedLog {
    published: Vec::new(),
    clears: 0,
    transport: TransportSnapshot {
      stage: TransportStage::Ready,
      last_ack_sequence: None,
      ack_count: 0,
      lease_expiry_count: 0,
      clear_ack_count: 0,
      last_heartbeat: None,
      last_publish: None
    }
  }));
  let config_path = std::env::temp_dir().join(format!("andromeda-richpresence-one-shot-{}.json", std::process::id()));
  let mut config = PluginConfig::default();
  config.app_id = "12345678901234567".to_owned();
  config.policy.consent_granted = true;
  config.policy.snapshot_max_age_seconds = 60;
  config.policy.detail_template = "{playername}".to_owned();
  save(&config_path, &config).unwrap();
  install_test_worker_setup(TestWorkerSetup {
    legacy_policy: true,
    config_path: config_path.clone(),
    backend: Box::new(InjectedBackend {
      log: Arc::clone(&log),
      gate: Arc::new(MetadataGate {
        block_next: AtomicBool::new(false),
        started: Mutex::new(None),
        release: Mutex::new(None)
      })
    })
  });

  let host = AnHostV1 {
    header: AnHeader {
      struct_size: size_of::<AnHostV1>() as u32,
      major: 1,
      minor: 0
    },
    session_context: core::ptr::null_mut(),
    log: None,
    query_interface: Some(fake_query)
  };
  let mut descriptor = AnPluginV1::default();
  assert_eq!(
    unsafe {
      andromeda_plugin_entry(
        1,
        (&host as *const AnHostV1).cast::<AnHeader>(),
        (&mut descriptor as *mut AnPluginV1).cast::<c_void>(),
        size_of::<AnPluginV1>() as u32
      )
    },
    AN_OK
  );
  let start = descriptor.start.unwrap();
  let frame = descriptor.frame.unwrap();
  let stop = descriptor.stop.unwrap();
  assert_eq!(unsafe { start(descriptor.plugin_context, &host) }, AN_OK);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 1, 1) }, AN_OK);
  wait_until(|| log.lock().unwrap().published.len() == 1);

  let mailbox = unsafe {
    (&*descriptor.plugin_context.cast::<RichPresencePlugin>())
      .worker
      .as_ref()
      .unwrap()
      .mailbox
      .clone()
  };
  let absence_lock = mailbox.absence_receiver.lock().unwrap();
  let retains_before = FAKE_RETAINS.load(Ordering::Acquire);
  FAKE_ABSENCE.store(true, Ordering::Release);
  FAKE_SEQUENCE.store(2, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 2, 2) }, AN_OK);
  drop(absence_lock);
  wait_until(|| FAKE_RETAINS.load(Ordering::Acquire) > retains_before);
  let clears_before_silence = log.lock().unwrap().clears;
  thread::sleep(TRANSPORT_LEASE + Duration::from_millis(150));
  assert_eq!(log.lock().unwrap().clears, clears_before_silence);
  assert_eq!(log.lock().unwrap().published.len(), 1);

  assert_eq!(unsafe { stop(descriptor.plugin_context, 0) }, AN_OK);
  let _ = fs::remove_file(config_path);
  FAKE_ABSENCE.store(false, Ordering::Release);
  FAKE_STATUS.store(AN_OK, Ordering::Release);
  FAKE_ACKED.store(true, Ordering::Release);
}

#[test]
fn pending_absence_handoff_is_fenced_by_clear_before_worker_take() {
  let mailbox = Mailbox::new();
  let state_lock = mailbox.state.lock().unwrap();
  let clear_epoch = mailbox.clear_epoch.load(Ordering::Acquire);
  assert!(mailbox.try_absence(OwnedState {
    value: AnFfxivPresenceStateV1::default(),
    received_at: Instant::now(),
    captured_at: 0,
    clear_epoch
  }));
  mailbox.request_clear_with(ClearCause::FrameNotReady);
  drop(state_lock);
  let pending = mailbox.take_state().unwrap();
  assert_eq!(pending.state.clear_epoch, clear_epoch);
  assert_ne!(pending.state.clear_epoch, mailbox.clear_epoch.load(Ordering::Acquire));
  assert!(pending.hold_epoch <= mailbox.hold_epoch.load(Ordering::Acquire));
}

#[test]
fn exported_absence_hold_retains_only_prior_activity_and_fences_ready_work() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|error| error.into_inner());
  FAKE_STATUS.store(AN_OK, Ordering::Release);
  FAKE_ABSENCE.store(true, Ordering::Release);
  FAKE_SEQUENCE.store(1, Ordering::Release);
  FAKE_AGE.store(0, Ordering::Release);
  FAKE_HEARTBEATS.store(0, Ordering::Release);
  FAKE_RETAINS.store(0, Ordering::Release);
  FAKE_ACKED.store(true, Ordering::Release);
  FAKE_HEARTBEAT_FAIL.store(false, Ordering::Release);
  FAKE_RETAIN_STALE.store(false, Ordering::Release);
  FAKE_RETAIN_SEQUENCE.store(0, Ordering::Release);
  FAKE_RETAIN_RECEIPT_AGE.store(0, Ordering::Release);
  FAKE_RETAIN_GENERATION.store(false, Ordering::Release);

  let log = Arc::new(Mutex::new(InjectedLog {
    published: Vec::new(),
    clears: 0,
    transport: TransportSnapshot {
      stage: TransportStage::Ready,
      last_ack_sequence: None,
      ack_count: 0,
      lease_expiry_count: 0,
      clear_ack_count: 0,
      last_heartbeat: None,
      last_publish: None
    }
  }));
  let (started_tx, started_rx) = channel();
  let (release_tx, release_rx) = channel();
  let gate = Arc::new(MetadataGate {
    block_next: AtomicBool::new(false),
    started: Mutex::new(Some(started_tx)),
    release: Mutex::new(Some(release_rx))
  });
  let config_path = std::env::temp_dir().join(format!("andromeda-richpresence-zone-hold-{}.json", std::process::id()));
  let mut config = PluginConfig::default();
  config.app_id = "12345678901234567".to_owned();
  config.policy.consent_granted = true;
  config.policy.snapshot_max_age_seconds = 60;
  config.policy.detail_template = "{playername}".to_owned();
  save(&config_path, &config).unwrap();
  install_test_worker_setup(TestWorkerSetup {
    legacy_policy: true,
    config_path: config_path.clone(),
    backend: Box::new(InjectedBackend {
      log: Arc::clone(&log),
      gate: Arc::clone(&gate)
    })
  });

  let host = AnHostV1 {
    header: AnHeader {
      struct_size: size_of::<AnHostV1>() as u32,
      major: 1,
      minor: 0
    },
    session_context: core::ptr::null_mut(),
    log: None,
    query_interface: Some(fake_query)
  };
  let mut descriptor = AnPluginV1::default();
  assert_eq!(
    unsafe {
      andromeda_plugin_entry(
        1,
        (&host as *const AnHostV1).cast::<AnHeader>(),
        (&mut descriptor as *mut AnPluginV1).cast::<c_void>(),
        size_of::<AnPluginV1>() as u32
      )
    },
    AN_OK
  );
  let start = descriptor.start.unwrap();
  let frame = descriptor.frame.unwrap();
  let stop = descriptor.stop.unwrap();
  assert_eq!(unsafe { start(descriptor.plugin_context, &host) }, AN_OK);

  // Startup absence is never an activity source.
  assert_eq!(unsafe { frame(descriptor.plugin_context, 1, 1) }, AN_OK);
  thread::sleep(Duration::from_millis(150));
  assert_eq!(log.lock().unwrap().published.len(), 0);
  assert_eq!(FAKE_RETAINS.load(Ordering::Acquire), 0);

  // Establish the authorized activity, then pause a fresh ready lookup.
  FAKE_ABSENCE.store(false, Ordering::Release);
  FAKE_SEQUENCE.store(2, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 2, 2) }, AN_OK);
  wait_until(|| log.lock().unwrap().published.len() == 1);
  gate.block_next.store(true, Ordering::Release);
  FAKE_SEQUENCE.store(3, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 3, 3) }, AN_OK);
  started_rx.recv_timeout(Duration::from_secs(2)).unwrap();

  // The callback's absence fence arrives while metadata is blocked, and its
  // new owner/continuity cannot renew the old source's activity.
  FAKE_ABSENCE.store(true, Ordering::Release);
  FAKE_OWNER.store(11, Ordering::Release);
  FAKE_CONTINUITY.store(21, Ordering::Release);
  FAKE_SEQUENCE.store(4, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 4, 4) }, AN_OK);
  release_tx.send(()).unwrap();
  wait_until(|| log.lock().unwrap().clears == 1);
  assert_eq!(FAKE_RETAINS.load(Ordering::Acquire), 0);
  assert_eq!(log.lock().unwrap().published.len(), 1);

  // A real ready sample from the new source recovers and authorizes a new
  // hold generation.
  FAKE_ABSENCE.store(false, Ordering::Release);
  FAKE_SEQUENCE.store(5, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 5, 5) }, AN_OK);
  wait_until(|| log.lock().unwrap().published.len() == 2);

  // A changed publishable detail during blocked metadata must not publish
  // after a same-source absence fence.
  let (started_tx, started_rx) = channel();
  let (release_tx, release_rx) = channel();
  *gate.started.lock().unwrap() = Some(started_tx);
  *gate.release.lock().unwrap() = Some(release_rx);
  gate.block_next.store(true, Ordering::Release);
  FAKE_NAME_BOB.store(true, Ordering::Release);
  FAKE_SEQUENCE.store(6, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 6, 6) }, AN_OK);
  started_rx.recv_timeout(Duration::from_secs(2)).unwrap();
  FAKE_ABSENCE.store(true, Ordering::Release);
  FAKE_SEQUENCE.store(7, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 7, 7) }, AN_OK);
  release_tx.send(()).unwrap();
  wait_until(|| FAKE_RETAINS.load(Ordering::Acquire) > 0);
  assert_eq!(log.lock().unwrap().published.len(), 2);
  FAKE_NAME_BOB.store(false, Ordering::Release);

  // A pending, not-yet-ACKed SET cannot be held through repeated
  // missing-player observations; the latched clear prevents a delayed
  // handshake from sending it or enqueueing a clear storm.
  let retains_before_pending_clear = FAKE_RETAINS.load(Ordering::Acquire);
  FAKE_ACKED.store(false, Ordering::Release);
  FAKE_ABSENCE.store(false, Ordering::Release);
  FAKE_NAME_BOB.store(true, Ordering::Release);
  FAKE_SEQUENCE.store(8, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 8, 8) }, AN_OK);
  wait_until(|| log.lock().unwrap().published.len() == 3);
  FAKE_NAME_BOB.store(false, Ordering::Release);
  FAKE_ABSENCE.store(true, Ordering::Release);
  for sequence in 9..=11 {
    FAKE_SEQUENCE.store(sequence, Ordering::Release);
    assert_eq!(unsafe { frame(descriptor.plugin_context, sequence, sequence) }, AN_OK);
    thread::sleep(Duration::from_millis(100));
  }
  wait_until(|| log.lock().unwrap().clears == 2);
  assert_eq!(FAKE_RETAINS.load(Ordering::Acquire), retains_before_pending_clear);
  assert_eq!(log.lock().unwrap().published.len(), 3);

  FAKE_ACKED.store(true, Ordering::Release);
  FAKE_ABSENCE.store(false, Ordering::Release);
  FAKE_SEQUENCE.store(12, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 12, 12) }, AN_OK);
  wait_until(|| log.lock().unwrap().published.len() == 4);

  // After recovery has re-armed publication, a later failed hold clears once
  // again and does not retain the prior activity.
  let retains_before_failed_hold = FAKE_RETAINS.load(Ordering::Acquire);
  FAKE_ACKED.store(false, Ordering::Release);
  FAKE_ABSENCE.store(true, Ordering::Release);
  FAKE_SEQUENCE.store(13, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 13, 13) }, AN_OK);
  wait_until(|| log.lock().unwrap().clears == 3);
  assert_eq!(FAKE_RETAINS.load(Ordering::Acquire), retains_before_failed_hold);
  FAKE_ACKED.store(true, Ordering::Release);
  FAKE_ABSENCE.store(false, Ordering::Release);
  FAKE_SEQUENCE.store(14, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 14, 14) }, AN_OK);
  wait_until(|| log.lock().unwrap().published.len() == 5);

  // An absence at the transport watchdog boundary is never made fresh by
  // checked-subtraction fallback; it clears without a retain.
  let retains_before_old_marker = FAKE_RETAINS.load(Ordering::Acquire);
  FAKE_AGE.store(2_000, Ordering::Release);
  FAKE_ABSENCE.store(true, Ordering::Release);
  FAKE_SEQUENCE.store(15, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 15, 15) }, AN_OK);
  wait_until(|| log.lock().unwrap().clears == 4);
  assert_eq!(FAKE_RETAINS.load(Ordering::Acquire), retains_before_old_marker);

  FAKE_AGE.store(0, Ordering::Release);
  FAKE_ABSENCE.store(false, Ordering::Release);
  FAKE_SEQUENCE.store(16, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 16, 16) }, AN_OK);
  wait_until(|| log.lock().unwrap().published.len() == 6);

  let heartbeats_before_hold = FAKE_HEARTBEATS.load(Ordering::Acquire);
  let retains_before_hold = FAKE_RETAINS.load(Ordering::Acquire);
  FAKE_ABSENCE.store(true, Ordering::Release);
  FAKE_SEQUENCE.store(17, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 17, 17) }, AN_OK);
  wait_until(|| FAKE_RETAINS.load(Ordering::Acquire) > retains_before_hold);
  assert_eq!(FAKE_RETAIN_SEQUENCE.load(Ordering::Acquire), 17);
  assert!(FAKE_RETAIN_GENERATION.load(Ordering::Acquire));
  assert!(FAKE_RETAIN_RECEIPT_AGE.load(Ordering::Acquire) < 2_000);

  // The worker has taken N when N+1 arrives. Coalescing must discard N
  // without clearing the already held activity, then renew from N+1.
  let (taken, resume) = hold::install_after_take_pause();
  let clears_before_supersession = log.lock().unwrap().clears;
  let retains_before_supersession = FAKE_RETAINS.load(Ordering::Acquire);
  FAKE_SEQUENCE.store(18, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 18, 18) }, AN_OK);
  taken.recv_timeout(Duration::from_secs(2)).unwrap();
  FAKE_SEQUENCE.store(19, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 19, 19) }, AN_OK);
  resume.send(()).unwrap();
  wait_until(|| FAKE_RETAINS.load(Ordering::Acquire) > retains_before_supersession);
  assert_eq!(FAKE_RETAIN_SEQUENCE.load(Ordering::Acquire), 19);
  assert_eq!(log.lock().unwrap().clears, clears_before_supersession);
  assert_eq!(log.lock().unwrap().published.len(), 6);

  // Fresh absence observations can hold beyond two seconds without SET,
  // heartbeat, or clear traffic.
  let retain_before = FAKE_RETAINS.load(Ordering::Acquire);
  for sequence in 20..=45 {
    FAKE_SEQUENCE.store(sequence, Ordering::Release);
    assert_eq!(unsafe { frame(descriptor.plugin_context, sequence, sequence) }, AN_OK);
    thread::sleep(Duration::from_millis(100));
  }
  assert!(FAKE_RETAINS.load(Ordering::Acquire) > retain_before);
  assert_eq!(log.lock().unwrap().published.len(), 6);
  assert_eq!(log.lock().unwrap().clears, 4);
  assert_eq!(FAKE_HEARTBEATS.load(Ordering::Acquire), heartbeats_before_hold);

  // A duplicate valid absence is a no-op: it neither re-arms nor clears the
  // already authorized indefinite hold.
  let retains_before_duplicate = FAKE_RETAINS.load(Ordering::Acquire);
  let clears_before_duplicate = log.lock().unwrap().clears;
  FAKE_SEQUENCE.store(45, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 45, 45) }, AN_OK);
  thread::sleep(Duration::from_millis(150));
  assert_eq!(FAKE_RETAINS.load(Ordering::Acquire), retains_before_duplicate);
  assert_eq!(log.lock().unwrap().clears, clears_before_duplicate);

  // Callback silence beyond two seconds does not expire an authorized hold.
  let clears_before_silent_hold = log.lock().unwrap().clears;
  thread::sleep(TRANSPORT_LEASE + Duration::from_millis(150));
  assert_eq!(log.lock().unwrap().clears, clears_before_silent_hold);

  // An unchanged ready recovery forces a fresh publication and exits the
  // indefinite hold, restoring the ordinary finite input lease.
  FAKE_ABSENCE.store(false, Ordering::Release);
  FAKE_SEQUENCE.store(46, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 46, 46) }, AN_OK);
  wait_until(|| log.lock().unwrap().published.len() == 7);

  // A changed-detail recovery also forces a fresh publication.
  FAKE_ABSENCE.store(true, Ordering::Release);
  FAKE_SEQUENCE.store(47, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 47, 47) }, AN_OK);
  wait_until(|| FAKE_RETAIN_SEQUENCE.load(Ordering::Acquire) == 47);
  FAKE_NAME_BOB.store(true, Ordering::Release);
  FAKE_ABSENCE.store(false, Ordering::Release);
  FAKE_SEQUENCE.store(48, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 48, 48) }, AN_OK);
  wait_until(|| log.lock().unwrap().published.len() == 8);
  assert_eq!(
    log
      .lock()
      .unwrap()
      .published
      .last()
      .unwrap()
      .activity
      .details
      .as_deref(),
    Some("Bob")
  );
  FAKE_NAME_BOB.store(false, Ordering::Release);

  let clears_before_silence = log.lock().unwrap().clears;
  thread::sleep(TRANSPORT_LEASE + Duration::from_millis(150));
  wait_until(|| log.lock().unwrap().clears == clears_before_silence + 1);
  thread::sleep(Duration::from_millis(150));
  assert_eq!(log.lock().unwrap().clears, clears_before_silence + 1);

  // A hard NOT_READY takes precedence over the hold and cannot be followed
  // by a stale absence resurrection.
  FAKE_STATUS.store(AN_OK, Ordering::Release);
  FAKE_SEQUENCE.store(49, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 49, 49) }, AN_OK);
  wait_until(|| log.lock().unwrap().published.len() == 9);
  FAKE_STATUS.store(AN_STATUS_NOT_READY, Ordering::Release);
  FAKE_SEQUENCE.store(50, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 50, 50) }, AN_OK);
  wait_until(|| log.lock().unwrap().clears == clears_before_silence + 2);
  let retains_after_clear = FAKE_RETAINS.load(Ordering::Acquire);
  FAKE_ABSENCE.store(true, Ordering::Release);
  FAKE_SEQUENCE.store(51, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 51, 51) }, AN_OK);
  thread::sleep(Duration::from_millis(150));
  assert_eq!(FAKE_RETAINS.load(Ordering::Acquire), retains_after_clear);
  assert_eq!(log.lock().unwrap().published.len(), 9);

  // A new producer's ready sample fails to publish. Its later absence must
  // not acquire the previous producer's acknowledged activity or token.
  FAKE_STATUS.store(AN_OK, Ordering::Release);
  FAKE_ABSENCE.store(false, Ordering::Release);
  FAKE_SEQUENCE.store(52, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 52, 52) }, AN_OK);
  wait_until(|| log.lock().unwrap().published.len() == 10);
  FAKE_OWNER.store(12, Ordering::Release);
  FAKE_CONTINUITY.store(22, Ordering::Release);
  FAKE_HEARTBEAT_FAIL.store(true, Ordering::Release);
  FAKE_SEQUENCE.store(53, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 53, 53) }, AN_OK);
  wait_until(|| log.lock().unwrap().clears == clears_before_silence + 2);
  assert_eq!(log.lock().unwrap().published.len(), 10);
  FAKE_HEARTBEAT_FAIL.store(false, Ordering::Release);
  let retains_before_changed_source = FAKE_RETAINS.load(Ordering::Acquire);
  FAKE_ABSENCE.store(true, Ordering::Release);
  FAKE_SEQUENCE.store(54, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 54, 54) }, AN_OK);
  thread::sleep(Duration::from_millis(100));
  assert_eq!(FAKE_RETAINS.load(Ordering::Acquire), retains_before_changed_source);
  // The failed B heartbeat leaves a fresh attempted-publication fence, so
  // absence may enqueue one additional clear; it must not retain A.
  assert_eq!(log.lock().unwrap().clears, clears_before_silence + 3);
  FAKE_ABSENCE.store(false, Ordering::Release);
  FAKE_SEQUENCE.store(55, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 55, 55) }, AN_OK);
  wait_until(|| log.lock().unwrap().published.len() == 11);

  // A genuine retain rejection clears once, rather than holding through a
  // stale transport observation or flooding repeated null commands.
  FAKE_RETAIN_STALE.store(true, Ordering::Release);
  FAKE_ABSENCE.store(true, Ordering::Release);
  FAKE_SEQUENCE.store(56, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 56, 56) }, AN_OK);
  wait_until(|| log.lock().unwrap().clears == clears_before_silence + 4);
  FAKE_SEQUENCE.store(57, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 57, 57) }, AN_OK);
  thread::sleep(Duration::from_millis(100));
  assert_eq!(log.lock().unwrap().clears, clears_before_silence + 4);
  FAKE_RETAIN_STALE.store(false, Ordering::Release);

  // The configured one-second freshness limit applies to time spent waiting
  // after the callback, not just to the producer's initial age field.
  config.policy.snapshot_max_age_seconds = 1;
  save(&config_path, &config).unwrap();
  FAKE_ABSENCE.store(false, Ordering::Release);
  FAKE_SEQUENCE.store(58, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 58, 58) }, AN_OK);
  wait_until(|| log.lock().unwrap().published.len() == 12);
  let (taken, resume) = hold::install_after_take_pause();
  let retains_before_delayed_age = FAKE_RETAINS.load(Ordering::Acquire);
  let clears_before_delayed_age = log.lock().unwrap().clears;
  FAKE_ABSENCE.store(true, Ordering::Release);
  FAKE_SEQUENCE.store(59, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 59, 59) }, AN_OK);
  taken.recv_timeout(Duration::from_secs(2)).unwrap();
  thread::sleep(Duration::from_millis(1_150));
  resume.send(()).unwrap();
  wait_until(|| log.lock().unwrap().clears > clears_before_delayed_age);
  assert_eq!(FAKE_RETAINS.load(Ordering::Acquire), retains_before_delayed_age);

  assert_eq!(unsafe { stop(descriptor.plugin_context, 0) }, AN_OK);
  let _ = fs::remove_file(config_path);
  FAKE_ABSENCE.store(false, Ordering::Release);
  FAKE_STATUS.store(AN_OK, Ordering::Release);
  FAKE_AGE.store(0, Ordering::Release);
  FAKE_ACKED.store(true, Ordering::Release);
  FAKE_HEARTBEAT_FAIL.store(false, Ordering::Release);
  FAKE_RETAIN_STALE.store(false, Ordering::Release);
  FAKE_OWNER.store(4, Ordering::Release);
  FAKE_CONTINUITY.store(2, Ordering::Release);
  FAKE_NAME_BOB.store(false, Ordering::Release);
  println!(
    "PHASE_C_ZONE_HOLD_BODY: startup absence suppressed, ready publication fenced/coalesced, ACKed activity retained without SET/heartbeat, silence and hard clear sticky"
  );
}
