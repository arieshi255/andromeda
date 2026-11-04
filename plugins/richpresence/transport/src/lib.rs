//! Bounded Discord Rich Presence IPC transport.
//!
//! This implementation is an independent, game-neutral transport lane.  It
//! follows the framing and commands used by Bronya-Rand/Dalamud.RichPresence
//! and the Discord RPC protocol documented by Lachee/discord-rpc-csharp.
//!
//! Producer heartbeats and sequence-checked samples only validate and replace
//! a single bounded pending command.  All pipe I/O, handshakes, reconnects,
//! and response reads happen on the worker thread; callers such as plugin
//! callbacks never wait on Discord or on a full queue.

use std::any::Any;
use std::collections::HashMap;
use std::fmt;
use std::io::{self, Read, Write};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock, TryLockError, Weak};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};

mod status;
use status::{AliveGuard, TransportStatus};
pub use status::{TransportFailureStage, TransportSnapshot, TransportStage};

/// Discord IPC handshake opcode.
pub const OP_HANDSHAKE: u32 = 0;
/// Discord IPC command opcode.
pub const OP_FRAME: u32 = 1;
/// Discord IPC ping opcode.
pub const OP_PING: u32 = 3;
/// Discord IPC pong opcode.
pub const OP_PONG: u32 = 4;
/// Maximum frame body accepted by this crate, before configuration applies.
pub const HARD_MAX_PAYLOAD_BYTES: usize = 16 * 1024;
const MAX_SOURCE_BYTES: usize = 256;
const MAX_ACTIVITY_FIELD_UTF16_UNITS: usize = 128;
const QUEUE_IDLE_POLL: Duration = Duration::from_millis(25);

/// A stream connected to a Discord IPC endpoint.
pub trait IpcStream: Read + Write + Send {
  fn as_any_mut(&mut self) -> &mut dyn Any;
}

impl<T: Read + Write + Send + 'static> IpcStream for T {
  fn as_any_mut(&mut self) -> &mut dyn Any {
    self
  }
}

/// Creates one IPC stream.  A connector is called again after a failed I/O
/// operation, with bounded backoff controlled by [`TransportConfig`].
pub trait IpcConnector: Send + 'static {
  fn connect(&mut self) -> io::Result<Box<dyn IpcStream>>;
}

impl<F> IpcConnector for F
where
  F: FnMut() -> io::Result<Box<dyn IpcStream>> + Send + 'static
{
  fn connect(&mut self) -> io::Result<Box<dyn IpcStream>> {
    self()
  }
}

/// Configuration for the worker and Discord IPC framing.
#[derive(Clone, Debug)]
pub struct TransportConfig {
  pub client_id: String,
  pub pipe_index: u8,
  pub max_payload_bytes: usize,
  pub io_timeout: Duration,
  pub reconnect_initial: Duration,
  pub reconnect_max: Duration,
  pub freshness_lease: Duration,
  /// DiscordRpcClient-style desired presence: retain/replay until explicit
  /// replacement, clear or stop, without an observation-age watchdog.
  pub persistent_presence: bool
}

impl TransportConfig {
  pub fn new(client_id: impl Into<String>) -> Self {
    Self {
      client_id: client_id.into(),
      ..Self::default()
    }
  }

  fn validate(&self) -> Result<(), TransportError> {
    if !is_valid_application_id(&self.client_id) {
      return Err(TransportError::InvalidConfig(
        "client_id must be a numeric Discord application ID"
      ));
    }
    if self.max_payload_bytes == 0 || self.max_payload_bytes > HARD_MAX_PAYLOAD_BYTES {
      return Err(TransportError::InvalidConfig(
        "max_payload_bytes is outside the bounded range"
      ));
    }
    if self.io_timeout.is_zero() ||
      self.reconnect_initial.is_zero() ||
      self.reconnect_max.is_zero() ||
      self.freshness_lease.is_zero()
    {
      return Err(TransportError::InvalidConfig("timeouts must be non-zero"));
    }
    if self.reconnect_initial > self.reconnect_max {
      return Err(TransportError::InvalidConfig("reconnect_initial exceeds reconnect_max"));
    }
    Ok(())
  }
}

impl Default for TransportConfig {
  fn default() -> Self {
    Self {
      client_id: String::new(),
      pipe_index: 0,
      max_payload_bytes: HARD_MAX_PAYLOAD_BYTES,
      io_timeout: Duration::from_secs(3),
      reconnect_initial: Duration::from_millis(100),
      reconnect_max: Duration::from_secs(5),
      freshness_lease: Duration::from_secs(2),
      persistent_presence: false
    }
  }
}

/// Activity timestamps in Unix seconds.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Timestamps {
  pub start: Option<i64>,
  pub end: Option<i64>
}

/// Activity image keys and optional hover text.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Assets {
  pub large_image: Option<String>,
  pub large_text: Option<String>,
  pub small_image: Option<String>,
  pub small_text: Option<String>
}

/// Discord party size shown alongside a presence.  The identifier is sent
/// only in the SET_ACTIVITY JSON payload; its Debug representation is
/// deliberately redacted.
#[derive(Clone, Eq, PartialEq)]
pub struct Party {
  pub id: String,
  pub size: u32,
  pub max: u32
}

impl Party {
  pub fn new(id: impl Into<String>, size: u32, max: u32) -> Self {
    Self {
      id: id.into(),
      size,
      max
    }
  }

  fn validate(&self) -> Result<(), TransportError> {
    if self.id.trim().is_empty() ||
      utf16_units(&self.id) > MAX_ACTIVITY_FIELD_UTF16_UNITS ||
      self.id.chars().any(char::is_control)
    {
      return Err(TransportError::InvalidActivity(
        "party id is empty, oversized, or contains control characters"
      ));
    }
    if self.size == 0 || self.max == 0 || self.size > self.max {
      return Err(TransportError::InvalidActivity(
        "party size must be non-zero and no greater than max"
      ));
    }
    Ok(())
  }
}

impl fmt::Debug for Party {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("Party")
      .field("id", &"<redacted>")
      .field("size", &self.size)
      .field("max", &self.max)
      .finish()
  }
}

/// The bounded subset of Discord's activity object needed by a presence
/// plugin.  Unknown Discord fields are intentionally not accepted here.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Activity {
  pub state: Option<String>,
  pub details: Option<String>,
  pub timestamps: Option<Timestamps>,
  pub assets: Option<Assets>,
  pub party: Option<Party>,
  pub instance: Option<bool>
}

impl Activity {
  pub fn new(details: impl Into<String>) -> Self {
    Self {
      details: Some(details.into()),
      ..Self::default()
    }
  }

  pub fn state(mut self, value: impl Into<String>) -> Self {
    self.state = Some(value.into());
    self
  }

  pub fn timestamps(mut self, value: Timestamps) -> Self {
    self.timestamps = Some(value);
    self
  }

  pub fn assets(mut self, value: Assets) -> Self {
    self.assets = Some(value);
    self
  }

  pub fn party(mut self, value: Party) -> Self {
    self.party = Some(value);
    self
  }

  pub fn instance(mut self, value: bool) -> Self {
    self.instance = Some(value);
    self
  }

  fn to_value(&self) -> Value {
    let mut object = Map::new();
    if let Some(value) = &self.state {
      object.insert("state".to_owned(), Value::String(value.clone()));
    }
    if let Some(value) = &self.details {
      object.insert("details".to_owned(), Value::String(value.clone()));
    }
    if let Some(value) = &self.timestamps {
      let mut timestamps = Map::new();
      if let Some(start) = value.start {
        timestamps.insert("start".to_owned(), json!(start));
      }
      if let Some(end) = value.end {
        timestamps.insert("end".to_owned(), json!(end));
      }
      object.insert("timestamps".to_owned(), Value::Object(timestamps));
    }
    if let Some(value) = &self.assets {
      let mut assets = Map::new();
      if let Some(text) = &value.large_image {
        assets.insert("large_image".to_owned(), Value::String(text.clone()));
      }
      if let Some(text) = &value.large_text {
        assets.insert("large_text".to_owned(), Value::String(text.clone()));
      }
      if let Some(text) = &value.small_image {
        assets.insert("small_image".to_owned(), Value::String(text.clone()));
      }
      if let Some(text) = &value.small_text {
        assets.insert("small_text".to_owned(), Value::String(text.clone()));
      }
      object.insert("assets".to_owned(), Value::Object(assets));
    }
    if let Some(value) = &self.party {
      object.insert(
        "party".to_owned(),
        json!({"id": value.id, "size": [value.size, value.max]})
      );
    }
    if let Some(instance) = self.instance {
      object.insert("instance".to_owned(), Value::Bool(instance));
    }
    Value::Object(object)
  }

  fn text_size(&self) -> usize {
    let mut size = 0usize;
    for value in [&self.state, &self.details] {
      size = size.saturating_add(value.as_ref().map_or(0, String::len));
    }
    if let Some(assets) = &self.assets {
      for value in [
        &assets.large_image,
        &assets.large_text,
        &assets.small_image,
        &assets.small_text
      ] {
        size = size.saturating_add(value.as_ref().map_or(0, String::len));
      }
    }
    if let Some(party) = &self.party {
      size = size.saturating_add(party.id.len());
    }
    size
  }

  fn validate(&self) -> Result<(), TransportError> {
    for value in [&self.state, &self.details] {
      if value
        .as_ref()
        .is_some_and(|text| utf16_units(text) > MAX_ACTIVITY_FIELD_UTF16_UNITS)
      {
        return Err(TransportError::InvalidActivity(
          "activity text field exceeds 128 characters"
        ));
      }
    }
    if let Some(assets) = &self.assets {
      for value in [
        &assets.large_image,
        &assets.large_text,
        &assets.small_image,
        &assets.small_text
      ] {
        if value
          .as_ref()
          .is_some_and(|text| utf16_units(text) > MAX_ACTIVITY_FIELD_UTF16_UNITS)
        {
          return Err(TransportError::InvalidActivity(
            "activity asset field exceeds 128 characters"
          ));
        }
      }
    }
    if let Some(party) = &self.party {
      party.validate()?;
    }
    Ok(())
  }
}

fn utf16_units(value: &str) -> usize {
  value.encode_utf16().count()
}

/// A producer-owned activity sample.  The source identifies the producer
/// stream and the sequence must advance for every sample.  A sample is only
/// accepted after [`DiscordIpc::heartbeat`] for the same source and sequence.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PresenceSample {
  pub source: String,
  pub sequence: u64,
  pub activity: Activity
}

impl PresenceSample {
  pub fn new(source: impl Into<String>, sequence: u64, activity: Activity) -> Self {
    Self {
      source: source.into(),
      sequence,
      activity
    }
  }
}

/// A generation-scoped authorization for retaining an already published
/// activity.  The token changes on every publication, clear, and lease
/// invalidation, so an observation from an older activity cannot renew a new
/// one.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ActivityGeneration {
  instance: u64,
  generation: u64
}

/// Transport-issued receipt for the publication that owns a candidate.
///
/// The lifecycle ticket is a monotonic transport revocation fence.  Phase 2
/// should retain this receipt alongside the external ingress fence and must
/// not treat a stale ticket as an authorized hold.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PublicationReceipt {
  pub generation: ActivityGeneration,
  pub publication_received_at: Instant,
  pub lifecycle_ticket: u64,
  pub admission_ticket: InputAdmissionTicket,
  pub silence_attached: bool
}

impl PublicationReceipt {
  pub fn generation(&self) -> ActivityGeneration {
    self.generation
  }
}

/// Opaque authorization issued before an input is mapped or processed.  A
/// ticket binds the input's lifecycle, revision, original receipt, transport
/// instance, and revocation epoch.  Publication consumes it and validates the
/// binding again immediately before enqueue and immediately before commit.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InputAdmissionTicket {
  instance: u64,
  serial: u64,
  ingress: Option<SilenceIngress>,
  revocation_epoch: u64
}

/// Why the currently held activity is retained.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HoldReason {
  Absence,
  Silence
}

/// The externally shared lifecycle and ingress fence supplied by the plugin.
/// `revision` must advance for every callback observed by the ingress layer;
/// `lifecycle` changes on logout/config/consent/epoch revocation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SilenceIngress {
  pub lifecycle: u64,
  pub revision: u64,
  pub received_at: Instant,
  pub resolved: bool,
  pub policy_verified: bool
}

impl SilenceIngress {
  pub fn new(lifecycle: u64, revision: u64, received_at: Instant, resolved: bool, policy_verified: bool) -> Self {
    Self {
      lifecycle,
      revision,
      received_at,
      resolved,
      policy_verified
    }
  }
}

/// Candidate permission attached atomically to one real publication.  It is
/// not a timeout authorization by itself: the publication must be ACKed before
/// its immutable publication-plus-lease deadline.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SilencePermissionCandidate {
  pub ingress: SilenceIngress,
  /// The policy decision is repeated on the candidate so callers cannot
  /// accidentally turn a merely well-formed ingress record into permission.
  pub policy_verified: bool
}

impl SilencePermissionCandidate {
  pub fn new(ingress: SilenceIngress) -> Self {
    Self {
      policy_verified: ingress.policy_verified,
      ingress
    }
  }

  pub fn policy_verified(mut self, verified: bool) -> Self {
    self.policy_verified = verified;
    self
  }
}

/// A fresh, provenance-bearing observation that the current activity may be
/// retained without publishing it again.
///
/// `received_at` is the monotonic receipt time captured by the producer.  The
/// transport rejects future receipts and receipts older than its configured
/// two-second freshness bound.  The first accepted observation enters an
/// indefinite held state; later observations remain freshness-checked but do
/// not require the old finite lease deadline.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RetainExistingObservation {
  pub source: String,
  pub sequence: u64,
  pub generation: ActivityGeneration,
  pub received_at: Instant
}

impl RetainExistingObservation {
  pub fn new(source: impl Into<String>, sequence: u64, generation: ActivityGeneration, received_at: Instant) -> Self {
    Self {
      source: source.into(),
      sequence,
      generation,
      received_at
    }
  }
}

/// Result of a non-blocking enqueue attempt.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EnqueueStatus {
  Queued,
  Replaced,
  Busy,
  Stale,
  Stopped
}

/// Errors that prevent a command from being queued or a protocol exchange
/// from completing.  Worker I/O errors are retained as worker state and cause
/// reconnect; they do not cross the plugin callback boundary.
#[derive(Debug)]
pub enum TransportError {
  InvalidConfig(&'static str),
  Lifecycle(&'static str),
  InvalidActivity(&'static str),
  PayloadTooLarge { actual: usize, maximum: usize },
  InvalidJson(String),
  Io(io::Error),
  Protocol(String),
  WorkerSpawn(io::Error),
  WorkerAlreadyRunning
}

impl fmt::Display for TransportError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::InvalidConfig(message) => write!(formatter, "invalid transport config: {message}"),
      Self::Lifecycle(message) => write!(formatter, "invalid presence lifecycle: {message}"),
      Self::InvalidActivity(message) => write!(formatter, "invalid activity: {message}"),
      Self::PayloadTooLarge { actual, maximum } => {
        write!(formatter, "IPC payload is {actual} bytes, maximum is {maximum}")
      }
      Self::InvalidJson(message) => write!(formatter, "invalid JSON payload: {message}"),
      Self::Io(error) => write!(formatter, "IPC I/O error: {error}"),
      Self::Protocol(message) => write!(formatter, "Discord IPC protocol error: {message}"),
      Self::WorkerSpawn(error) => write!(formatter, "unable to start IPC worker: {error}"),
      Self::WorkerAlreadyRunning => write!(formatter, "another transport worker is still stopping")
    }
  }
}

impl std::error::Error for TransportError {}

impl From<io::Error> for TransportError {
  fn from(error: io::Error) -> Self {
    Self::Io(error)
  }
}

/// A non-blocking command producer backed by one dedicated transport worker.
pub struct DiscordIpc {
  queue: Arc<Queue>,
  lease: Arc<LeaseState>,
  status: Arc<TransportStatus>,
  worker: Option<JoinHandle<()>>,
  worker_alive: Arc<AtomicBool>,
  max_payload_bytes: usize,
  freshness_lease: Duration
}

static NEXT_TRANSPORT_INSTANCE: AtomicU64 = AtomicU64::new(1);

/// Compatibility name for callers that prefer the feature name.
pub type RichPresenceTransport = DiscordIpc;

/// A cloneable, callback-safe revocation capability for a transport.
///
/// This handle records unresolved ingress or revokes lease state and queues a
/// durable clear request. It performs no IPC and never joins or waits for the
/// worker. It is intended to
/// be copied into a worker-owned lifecycle handle so plugin shutdown can
/// revoke presence even while the transport worker is blocked in I/O.
#[derive(Clone)]
pub struct RevocationHandle {
  queue: Arc<Queue>,
  lease: Arc<LeaseState>,
  freshness_lease: Duration
}

impl RevocationHandle {
  pub fn persistent_presence(&self) -> bool {
    self.lease.persistent_presence
  }

  /// Records unresolved callback ingress before snapshot/mapping work. This
  /// shares the transport's nonblocking admission and revocation fences; it
  /// does not perform IPC or authorize a silence hold.
  pub fn admit_input(&self, ingress: SilenceIngress) -> Result<InputAdmissionTicket, TransportError> {
    if ingress.resolved || ingress.policy_verified || self.queue.is_stopped() {
      return Err(TransportError::Lifecycle(
        "callback admission must be unresolved and live"
      ));
    }
    // No IPC command was queued. The worker's capped idle wait observes the
    // changed absolute deadline; waking it for every render frame would race
    // the callback for the lease mutex without improving admission safety.
    self
      .lease
      .admit_input(&self.queue, ingress, Instant::now(), self.freshness_lease)
  }

  /// Revokes the current activity and requests a durable null clear.
  pub fn clear(&self) -> Result<EnqueueStatus, TransportError> {
    self.lease.clear();
    self.queue.request_clear();
    Ok(self.queue.try_replace(Command::Clear))
  }
}

impl DiscordIpc {
  /// Creates a worker using the platform Discord IPC endpoint.
  pub fn new(config: TransportConfig) -> Result<Self, TransportError> {
    config.validate()?;
    Self::with_connector(config.clone(), SystemConnector::new(config))
  }

  /// Creates a worker with an injected connector.  This is useful for a
  /// deterministic fake server and keeps the protocol testable without a
  /// running Discord client.
  pub fn with_connector<C: IpcConnector>(config: TransportConfig, connector: C) -> Result<Self, TransportError> {
    config.validate()?;
    let worker_alive = acquire_worker(&config)?;
    let max_payload_bytes = config.max_payload_bytes;
    let freshness_lease = config.freshness_lease;
    let queue = Arc::new(Queue::new());
    let mut lease_state = LeaseState::with_instance(NEXT_TRANSPORT_INSTANCE.fetch_add(1, Ordering::Relaxed));
    lease_state.persistent_presence = config.persistent_presence;
    let lease = Arc::new(lease_state);
    let status = Arc::new(TransportStatus::new());
    let worker_queue = Arc::clone(&queue);
    let worker_lease = Arc::clone(&lease);
    let worker_status = Arc::clone(&status);
    let worker_alive_for_thread = Arc::clone(&worker_alive);
    let worker = thread::Builder::new()
      .name("andromeda-richpresence-ipc".to_owned())
      .spawn(move || {
        let _exit_guard = WorkerExitGuard {
          queue: Arc::clone(&worker_queue),
          lease: Arc::clone(&worker_lease)
        };
        let _alive_guard = AliveGuard {
          alive: worker_alive_for_thread,
          status: Arc::clone(&worker_status)
        };
        worker_loop(config, connector, worker_queue, worker_lease, worker_status);
      })
      .map_err(|error| {
        worker_alive.store(false, Ordering::Release);
        TransportError::WorkerSpawn(error)
      })?;
    Ok(Self {
      queue,
      lease,
      status,
      worker: Some(worker),
      worker_alive,
      max_payload_bytes,
      freshness_lease
    })
  }

  /// Records producer liveness.  The sequence must advance and the next
  /// sample must use this same source and sequence.  Heartbeat alone never
  /// keeps an activity alive.
  pub fn heartbeat(&self, source: impl Into<String>, sequence: u64) -> Result<EnqueueStatus, TransportError> {
    if self.queue.is_stopped() {
      self.status.record_heartbeat(EnqueueStatus::Stopped);
      return Ok(EnqueueStatus::Stopped);
    }
    let source = validate_source(source.into())?;
    let status = self.lease.heartbeat_with_queue(&self.queue, source, sequence)?;
    self.queue.notify();
    self.status.record_heartbeat(status);
    Ok(status)
  }

  /// Publishes one sample after the matching producer heartbeat.  A newer
  /// sample replaces an older queued sample; stale source/sequence pairs are
  /// rejected and cannot resurrect an expired activity.
  pub fn publish(&self, sample: PresenceSample) -> Result<EnqueueStatus, TransportError> {
    self.publish_inner(sample, None)
  }

  /// Publishes a sample and atomically attaches a silence candidate to the
  /// actual queued publication.  A candidate which is stale, unresolved, or
  /// not policy-verified is deliberately ignored; the publication remains an
  /// ordinary finite-lease publication and cannot activate silence hold.
  pub fn publish_with_silence(
    &self,
    sample: PresenceSample,
    candidate: SilencePermissionCandidate
  ) -> Result<EnqueueStatus, TransportError> {
    self.publish_inner(sample, Some(candidate))
  }

  /// Issues an opaque admission before the caller maps or otherwise processes
  /// an input.  A same-revision completion may upgrade resolution/policy
  /// later, but must preserve the original receipt carried by this ticket.
  pub fn admit_input(&self, ingress: SilenceIngress) -> Result<InputAdmissionTicket, TransportError> {
    if self.queue.is_stopped() {
      return Err(TransportError::Lifecycle("transport is stopped"));
    }
    self
      .lease
      .admit_input(&self.queue, ingress, Instant::now(), self.freshness_lease)
  }

  /// A plugin-control update (e.g. initial menu presence), not a native
  /// observation. The ticket still rejects intervening explicit revocation.
  pub fn admit_presence_update(&self) -> Result<InputAdmissionTicket, TransportError> {
    self
      .lease
      .admit_input_compat(&self.queue, None, Instant::now(), self.freshness_lease)
  }

  /// Publishes using an admission obtained before input mapping.  This is the
  /// explicit Phase 2 path; the legacy convenience methods below obtain the
  /// same ticket before any mapping work for compatibility.
  pub fn publish_with_admission(
    &self,
    ticket: InputAdmissionTicket,
    sample: PresenceSample
  ) -> Result<EnqueueStatus, TransportError> {
    self.publish_with_admission_and_silence(ticket, sample, None)
  }

  /// Publishes using a pre-mapping admission and an optional policy candidate.
  /// The ticket and candidate ingress must describe the same lifecycle,
  /// revision, and original receipt.
  pub fn publish_with_admission_and_silence(
    &self,
    ticket: InputAdmissionTicket,
    sample: PresenceSample,
    candidate: Option<SilencePermissionCandidate>
  ) -> Result<EnqueueStatus, TransportError> {
    self.publish_inner_with_ticket(ticket, sample, candidate)
  }

  fn publish_inner(
    &self,
    sample: PresenceSample,
    candidate: Option<SilencePermissionCandidate>
  ) -> Result<EnqueueStatus, TransportError> {
    // Preserve the existing convenience API while keeping admission before
    // validation, serialization, and payload mapping.  Candidate ingress is
    // recorded at this point, not after the mapped payload is ready.
    let ticket = self.lease.admit_input_compat(
      &self.queue,
      candidate.as_ref().map(|candidate| candidate.ingress),
      Instant::now(),
      self.freshness_lease
    )?;
    self.publish_inner_with_ticket(ticket, sample, candidate)
  }

  fn publish_inner_with_ticket(
    &self,
    ticket: InputAdmissionTicket,
    sample: PresenceSample,
    candidate: Option<SilencePermissionCandidate>
  ) -> Result<EnqueueStatus, TransportError> {
    let source = validate_source(sample.source)?;
    sample.activity.validate()?;
    let input_size = sample.activity.text_size();
    if input_size > HARD_MAX_PAYLOAD_BYTES {
      return Err(TransportError::PayloadTooLarge {
        actual: input_size,
        maximum: HARD_MAX_PAYLOAD_BYTES
      });
    }
    let activity = serde_json::to_vec(&sample.activity.to_value())
      .map_err(|error| TransportError::InvalidJson(error.to_string()))?;
    let probe = build_command_payload(std::process::id(), &activity, "andromeda-probe", false)?;
    if probe.len() > self.max_payload_bytes || probe.len() > HARD_MAX_PAYLOAD_BYTES {
      return Err(TransportError::PayloadTooLarge {
        actual: probe.len(),
        maximum: self.max_payload_bytes.min(HARD_MAX_PAYLOAD_BYTES)
      });
    }
    let result = self.lease.publish_with_candidate_admitted(
      &self.queue,
      ticket,
      source,
      sample.sequence,
      probe,
      Instant::now() + self.freshness_lease,
      candidate,
      self.freshness_lease
    );
    if let Ok(status) = result {
      self.status.record_publish(status);
    }
    result
  }

  /// Returns the generation token for the currently desired activity.
  ///
  /// A token is useful only as input to [`Self::retain_existing`].  The
  /// retain operation still requires a Discord ACK for that exact activity;
  /// this accessor never authorizes an unacknowledged or expired SET.
  pub fn current_activity_generation(&self) -> Option<ActivityGeneration> {
    self.lease.current_activity_generation_with_queue(&self.queue)
  }

  /// Returns the transport-issued receipt and candidate attachment outcome for
  /// the current publication, including unACKed publications.
  pub fn current_publication_receipt(&self) -> Option<PublicationReceipt> {
    self.lease.current_publication_receipt_with_queue(&self.queue)
  }

  /// Returns the authoritative reason for an active transport hold.
  pub fn current_hold_reason(&self) -> Option<HoldReason> {
    self.lease.current_hold_reason_with_queue(&self.queue)
  }

  /// Records an ingress callback before applying resolution or policy
  /// filters.  Every newer revision fences the previous silence candidate.
  /// The first newer callback after a silence hold enters one bounded recovery
  /// window; later callbacks do not extend that window.
  pub fn record_silence_ingress(&self, ingress: SilenceIngress) -> Result<EnqueueStatus, TransportError> {
    if self.queue.is_stopped() {
      return Ok(EnqueueStatus::Stopped);
    }
    let result = self
      .lease
      .record_silence_ingress(&self.queue, ingress, Instant::now(), self.freshness_lease);
    if result.is_ok() {
      self.queue.notify();
    }
    result
  }

  /// Refreshes the permission attached to one exact, already ACKed
  /// publication.  This is the transport operation for a deduplicated ready
  /// input; it never sends a SET and requires a newer ingress revision.
  pub fn refresh_silence_permission(
    &self,
    generation: ActivityGeneration,
    ingress: SilenceIngress
  ) -> Result<EnqueueStatus, TransportError> {
    if self.queue.is_stopped() {
      return Ok(EnqueueStatus::Stopped);
    }
    let result =
      self
        .lease
        .refresh_silence_permission(&self.queue, generation, ingress, Instant::now(), self.freshness_lease);
    if result.is_ok() {
      self.queue.notify();
    }
    result
  }

  /// Returns a cloneable lifecycle-only revocation handle.  The handle is
  /// independent of the `DiscordIpc` join handle and performs no I/O.
  pub fn revocation_handle(&self) -> RevocationHandle {
    RevocationHandle {
      queue: Arc::clone(&self.queue),
      lease: Arc::clone(&self.lease),
      freshness_lease: self.freshness_lease
    }
  }

  /// Enters or advances the indefinite held state for one fresh
  /// absence/hold observation.  This operation never queues or replays a SET
  /// and never cancels a pending hard clear.  Heartbeats remain liveness-only.
  pub fn retain_existing(&self, observation: RetainExistingObservation) -> Result<EnqueueStatus, TransportError> {
    if self.queue.is_stopped() {
      self.status.record_retain(EnqueueStatus::Stopped);
      return Ok(EnqueueStatus::Stopped);
    }
    let source = validate_source(observation.source)?;
    let result = self.lease.retain_existing_with_queue(
      &self.queue,
      source,
      observation.sequence,
      observation.generation,
      observation.received_at,
      Instant::now(),
      self.freshness_lease
    );
    if let Ok(status) = result {
      self.status.record_retain(status);
      self.queue.notify();
    }
    result
  }

  /// Returns the latest bounded worker state without waiting on a mutex, IPC,
  /// or the command queue.  Atomic fields may reflect adjacent worker events
  /// when called concurrently; every value is nevertheless from the worker's
  /// bounded state and never includes raw error details.
  pub fn status_snapshot(&self) -> TransportSnapshot {
    self.status.snapshot()
  }

  /// Explicitly clears presence.  This is also the command used by lease
  /// expiry and worker stop; it discards the current desired activity first.
  pub fn clear(&self) -> Result<EnqueueStatus, TransportError> {
    self.revocation_handle().clear()
  }

  /// Requests a non-blocking graceful stop.  The worker sends one best-effort
  /// clear on its existing connection and then exits without reconnecting.
  /// This method is safe to call from a render/plugin callback.
  pub fn stop(&self) -> bool {
    self.lease.clear();
    self.queue.stop()
  }

  /// Returns whether the worker has fully exited.
  pub fn is_stopped(&self) -> bool {
    !self.worker_alive.load(Ordering::Acquire)
  }

  /// Performs an explicit blocking join after [`Self::stop`].  Lifecycle
  /// owners may call this away from render/plugin callbacks to reclaim the
  /// thread handle deterministically; [`Drop`] never calls it.
  pub fn wait_stopped(&mut self) {
    self.stop();
    if let Some(worker) = self.worker.take() {
      let _ = worker.join();
    }
  }
}

impl Drop for DiscordIpc {
  fn drop(&mut self) {
    self.stop();
    if let Some(worker) = self.worker.take() {
      if worker.is_finished() {
        let _ = worker.join();
      }
      // An active handle is deliberately detached: Drop must not block a
      // render callback.  The registry prevents a replacement worker from
      // overlapping until this bounded worker has exited.
    }
  }
}

enum Command {
  Set {
    source: String,
    sequence: u64,
    generation: ActivityGeneration,
    payload: Vec<u8>
  },
  Clear
}

struct ActiveSample {
  source: String,
  sequence: u64,
  payload: Vec<u8>
}

struct LeaseSnapshot {
  generation: ActivityGeneration,
  owner_source: Option<String>,
  source: Option<String>,
  heartbeat_sequence: Option<u64>,
  heartbeat_at: Option<Instant>,
  deadline: Option<Instant>,
  sample_sequence: Option<u64>,
  active: Option<ActiveSample>,
  active_acked: bool,
  publication_receipt: Option<PublicationReceipt>,
  held: bool,
  hold_reason: Option<HoldReason>,
  recovery_required: bool,
  recovery_heartbeat_allowed: bool,
  ingress_lifecycle: Option<u64>,
  ingress_revision: Option<u64>,
  ingress_received_at: Option<Instant>,
  latest_ingress: Option<SilenceIngress>,
  candidate_floor_lifecycle: Option<u64>,
  candidate_floor_revision: Option<u64>,
  silence_permission: Option<AttachedSilencePermission>,
  set_in_flight: Option<ActivityGeneration>,
  last_hold_sequence: Option<u64>,
  last_committed_admission: Option<u64>,
  pending_admission: Option<u64>
}

#[derive(Clone, Copy)]
struct AttachedSilencePermission {
  generation: ActivityGeneration,
  publication_received_at: Instant,
  ack_deadline: Instant,
  ingress: SilenceIngress,
  acked: bool,
  silence_deadline: Instant
}

struct LeaseState {
  persistent_presence: bool,
  snapshot: Mutex<LeaseSnapshot>,
  invalidated: AtomicBool,
  instance: u64,
  next_generation: AtomicU64,
  next_admission: AtomicU64,
  revocation_generation: AtomicU64,
  #[cfg(test)]
  publish_commit_pause: Mutex<Option<(std::sync::mpsc::Sender<()>, std::sync::mpsc::Receiver<()>)>>,
  #[cfg(test)]
  dispatch_admission_pause: Mutex<Option<(std::sync::mpsc::Sender<()>, std::sync::mpsc::Receiver<()>)>>
}

/// Revoke even when the worker exits through an error or unwind rather than
/// the public stop path. Neither operation waits for a callback or IPC.
struct WorkerExitGuard {
  queue: Arc<Queue>,
  lease: Arc<LeaseState>
}

impl Drop for WorkerExitGuard {
  fn drop(&mut self) {
    self.lease.clear();
    self.queue.stop();
  }
}

#[derive(Debug, Eq, PartialEq)]
enum LeaseExpiry {
  NotExpired,
  Held,
  Invalidated,
  Deadline
}

impl LeaseState {
  #[cfg(test)]
  fn new() -> Self {
    Self::with_instance(NEXT_TRANSPORT_INSTANCE.fetch_add(1, Ordering::Relaxed))
  }

  fn with_instance(instance: u64) -> Self {
    Self {
      persistent_presence: false,
      snapshot: Mutex::new(LeaseSnapshot {
        generation: ActivityGeneration {
          instance,
          generation: 0
        },
        owner_source: None,
        source: None,
        heartbeat_sequence: None,
        heartbeat_at: None,
        deadline: None,
        sample_sequence: None,
        active: None,
        active_acked: false,
        publication_receipt: None,
        held: false,
        hold_reason: None,
        recovery_required: false,
        recovery_heartbeat_allowed: false,
        ingress_lifecycle: None,
        ingress_revision: None,
        ingress_received_at: None,
        latest_ingress: None,
        candidate_floor_lifecycle: None,
        candidate_floor_revision: None,
        silence_permission: None,
        set_in_flight: None,
        last_hold_sequence: None,
        last_committed_admission: None,
        pending_admission: None
      }),
      invalidated: AtomicBool::new(false),
      instance,
      next_generation: AtomicU64::new(0),
      next_admission: AtomicU64::new(0),
      revocation_generation: AtomicU64::new(0),
      #[cfg(test)]
      publish_commit_pause: Mutex::new(None),
      #[cfg(test)]
      dispatch_admission_pause: Mutex::new(None)
    }
  }

  fn lock_for_callback(&self) -> Result<MutexGuard<'_, LeaseSnapshot>, TransportError> {
    self.snapshot.try_lock().map_err(|error| match error {
      TryLockError::Poisoned(_) => TransportError::Lifecycle("presence state is poisoned"),
      TryLockError::WouldBlock => TransportError::Lifecycle("presence state is busy")
    })
  }

  fn allocate_generation(&self) -> ActivityGeneration {
    ActivityGeneration {
      instance: self.instance,
      generation: self.next_generation.fetch_add(1, Ordering::AcqRel).saturating_add(1)
    }
  }

  fn allocate_admission(&self, ingress: Option<SilenceIngress>) -> InputAdmissionTicket {
    InputAdmissionTicket {
      instance: self.instance,
      serial: self.next_admission.fetch_add(1, Ordering::AcqRel).saturating_add(1),
      ingress,
      revocation_epoch: self.revocation_generation.load(Ordering::Acquire)
    }
  }

  fn admit_input(
    &self,
    queue: &Queue,
    ingress: SilenceIngress,
    now: Instant,
    freshness_lease: Duration
  ) -> Result<InputAdmissionTicket, TransportError> {
    let mut snapshot = self.lock_for_callback()?;
    let reconciliation = self.reconcile_at(&mut snapshot, now);
    if matches!(reconciliation, LeaseExpiry::Deadline | LeaseExpiry::Invalidated) {
      queue.request_clear();
    }
    let status = self.record_ingress_locked(&mut snapshot, queue, ingress, now, freshness_lease)?;
    if status == EnqueueStatus::Stale {
      return Err(TransportError::Lifecycle("input admission is stale"));
    }
    let ticket = self.allocate_admission(Some(ingress));
    snapshot.pending_admission = Some(ticket.serial);
    Ok(ticket)
  }

  fn admit_input_compat(
    &self,
    queue: &Queue,
    ingress: Option<SilenceIngress>,
    now: Instant,
    freshness_lease: Duration
  ) -> Result<InputAdmissionTicket, TransportError> {
    if let Some(ingress) = ingress {
      let mut snapshot = self.lock_for_callback()?;
      let reconciliation = self.reconcile_at(&mut snapshot, now);
      if matches!(reconciliation, LeaseExpiry::Deadline | LeaseExpiry::Invalidated) {
        queue.request_clear();
      }
      let status = self.record_ingress_locked(&mut snapshot, queue, ingress, now, freshness_lease)?;
      if status == EnqueueStatus::Stale {
        return Err(TransportError::Lifecycle("input admission is stale"));
      }
      let ticket = self.allocate_admission(Some(ingress));
      snapshot.pending_admission = Some(ticket.serial);
      return Ok(ticket);
    }
    let mut snapshot = self.lock_for_callback()?;
    let reconciliation = self.reconcile_at(&mut snapshot, now);
    if matches!(reconciliation, LeaseExpiry::Deadline | LeaseExpiry::Invalidated) {
      queue.request_clear();
    }
    let ticket = self.allocate_admission(snapshot.latest_ingress);
    snapshot.pending_admission = Some(ticket.serial);
    Ok(ticket)
  }

  fn ticket_is_valid(&self, snapshot: &LeaseSnapshot, ticket: &InputAdmissionTicket) -> bool {
    ticket.instance == self.instance &&
      ticket.revocation_epoch == self.revocation_generation.load(Ordering::Acquire) &&
      snapshot.last_committed_admission != Some(ticket.serial) &&
      snapshot.pending_admission == Some(ticket.serial) &&
      ticket.ingress.is_none_or(|ingress| {
        snapshot.ingress_lifecycle == Some(ingress.lifecycle) &&
          snapshot.ingress_revision == Some(ingress.revision) &&
          snapshot.ingress_received_at == Some(ingress.received_at) &&
          snapshot.latest_ingress.is_some_and(|latest| {
            latest.lifecycle == ingress.lifecycle &&
              latest.revision == ingress.revision &&
              latest.received_at == ingress.received_at
          })
      })
  }

  fn candidate_matches_ticket(ticket: &InputAdmissionTicket, candidate: Option<&SilencePermissionCandidate>) -> bool {
    candidate.is_none_or(|candidate| {
      ticket.ingress.is_some_and(|ingress| {
        ingress.lifecycle == candidate.ingress.lifecycle &&
          ingress.revision == candidate.ingress.revision &&
          ingress.received_at == candidate.ingress.received_at
      })
    })
  }

  fn record_ingress_locked(
    &self,
    snapshot: &mut LeaseSnapshot,
    queue: &Queue,
    ingress: SilenceIngress,
    now: Instant,
    freshness_lease: Duration
  ) -> Result<EnqueueStatus, TransportError> {
    if snapshot.ingress_lifecycle == Some(ingress.lifecycle) && snapshot.ingress_revision == Some(ingress.revision) {
      if snapshot.ingress_received_at != Some(ingress.received_at) {
        return Ok(EnqueueStatus::Stale);
      }
      let current = snapshot.latest_ingress.unwrap_or(ingress);
      if current.resolved && current.policy_verified && (!ingress.resolved || !ingress.policy_verified) {
        return Ok(EnqueueStatus::Stale);
      }
      if current == ingress {
        return Ok(EnqueueStatus::Stale);
      }
      snapshot.latest_ingress = Some(ingress);
      return Ok(EnqueueStatus::Queued);
    }
    if snapshot.ingress_lifecycle == Some(ingress.lifecycle) &&
      snapshot
        .ingress_revision
        .is_some_and(|revision| ingress.revision < revision)
    {
      return Ok(EnqueueStatus::Stale);
    }
    let lifecycle_changed = snapshot
      .ingress_lifecycle
      .is_some_and(|lifecycle| lifecycle != ingress.lifecycle);
    if lifecycle_changed && snapshot.active.is_some() {
      self.revoke_snapshot(snapshot);
      queue.request_clear();
    }
    let previous_silence_deadline = snapshot
      .silence_permission
      .as_ref()
      .and_then(|permission| (permission.generation == snapshot.generation).then_some(permission.silence_deadline));
    snapshot.ingress_lifecycle = Some(ingress.lifecycle);
    snapshot.ingress_revision = Some(ingress.revision);
    snapshot.ingress_received_at = Some(ingress.received_at);
    snapshot.latest_ingress = Some(ingress);

    if snapshot.hold_reason == Some(HoldReason::Silence) && !snapshot.recovery_required {
      if previous_silence_deadline.is_some_and(|deadline| ingress.received_at <= deadline && now > deadline) {
        self.revoke_snapshot(snapshot);
        queue.request_clear();
        return Ok(EnqueueStatus::Stale);
      }
      snapshot.held = false;
      snapshot.hold_reason = None;
      snapshot.recovery_required = true;
      snapshot.recovery_heartbeat_allowed = true;
      snapshot.silence_permission = None;
      snapshot.last_hold_sequence = None;
      snapshot.deadline = if ingress.received_at <= now {
        ingress.received_at.checked_add(freshness_lease).or(Some(now))
      } else {
        Some(now)
      };
    }
    Ok(EnqueueStatus::Queued)
  }

  fn reconcile_revocation(&self, snapshot: &mut LeaseSnapshot) {
    let revoked = self.revocation_generation.load(Ordering::Acquire);
    if snapshot.generation.generation < revoked {
      snapshot.active = None;
      snapshot.active_acked = false;
      snapshot.publication_receipt = None;
      snapshot.held = false;
      snapshot.hold_reason = None;
      snapshot.recovery_required = false;
      snapshot.recovery_heartbeat_allowed = false;
      snapshot.silence_permission = None;
      snapshot.last_hold_sequence = None;
      snapshot.deadline = None;
      snapshot.pending_admission = None;
      snapshot.generation = ActivityGeneration {
        instance: self.instance,
        generation: revoked
      };
      self.invalidated.store(true, Ordering::Release);
    }
  }

  fn ack_qualified_bridge_deadline(&self, snapshot: &LeaseSnapshot) -> Option<Instant> {
    snapshot.silence_permission.as_ref().and_then(|permission| {
      (permission.generation == snapshot.generation &&
        permission.publication_received_at <= permission.ack_deadline &&
        permission.acked &&
        snapshot.active_acked &&
        !snapshot.recovery_required &&
        snapshot.ingress_lifecycle == Some(permission.ingress.lifecycle) &&
        self.revocation_generation.load(Ordering::Acquire) < snapshot.generation.generation)
        .then_some(permission.silence_deadline)
    })
  }

  fn effective_finite_deadline(&self, snapshot: &LeaseSnapshot) -> Option<Instant> {
    self.ack_qualified_bridge_deadline(snapshot).or(snapshot.deadline)
  }

  fn silence_activation_is_current(&self, snapshot: &LeaseSnapshot) -> bool {
    snapshot.silence_permission.as_ref().is_some_and(|permission| {
      snapshot.latest_ingress == Some(permission.ingress) &&
        snapshot.ingress_revision == Some(permission.ingress.revision) &&
        snapshot.ingress_received_at == Some(permission.ingress.received_at)
    })
  }

  /// Reconciles every event-time lease decision from one monotonic timestamp.
  /// Callers use this before reading a token, accepting ingress, refreshing a
  /// permission, admitting a SET, or expiring the worker lease.  This prevents
  /// an expired generation from being rescued merely because the worker has
  /// not reached its scheduled wakeup yet.
  fn reconcile_at(&self, snapshot: &mut LeaseSnapshot, now: Instant) -> LeaseExpiry {
    let revoked = self.revocation_generation.load(Ordering::Acquire);
    if snapshot.generation.generation < revoked {
      self.reconcile_revocation(snapshot);
      return LeaseExpiry::Invalidated;
    }
    if self.persistent_presence {
      return LeaseExpiry::NotExpired;
    }
    let invalidated = snapshot.pending_admission.is_none() &&
      !snapshot.recovery_required &&
      !snapshot.held &&
      snapshot.active.as_ref().is_some_and(|active| {
        snapshot.source.as_deref() != Some(active.source.as_str()) ||
          snapshot.heartbeat_sequence != Some(active.sequence)
      });
    if invalidated {
      self.revoke_snapshot(snapshot);
      return LeaseExpiry::Invalidated;
    }
    if snapshot.active.is_none() {
      return LeaseExpiry::NotExpired;
    }
    if snapshot.held {
      return LeaseExpiry::Held;
    }
    if let Some(silence_deadline) = self.ack_qualified_bridge_deadline(snapshot) {
      if now >= silence_deadline && self.silence_activation_is_current(snapshot) {
        snapshot.held = true;
        snapshot.hold_reason = Some(HoldReason::Silence);
        snapshot.deadline = None;
        return LeaseExpiry::Held;
      }
    }
    let deadline = self.effective_finite_deadline(snapshot).unwrap_or(now);
    if now >= deadline {
      self.revoke_snapshot(snapshot);
      return LeaseExpiry::Deadline;
    }
    LeaseExpiry::NotExpired
  }

  fn candidate_is_stale(
    &self,
    snapshot: &LeaseSnapshot,
    candidate: &SilencePermissionCandidate,
    publication_received_at: Instant,
    freshness_lease: Duration
  ) -> bool {
    // Disabled or unresolved policy is an ordinary finite publication.  Only
    // an otherwise eligible candidate can make a stale publication unsafe.
    if !candidate.policy_verified || !candidate.ingress.resolved || !candidate.ingress.policy_verified {
      return false;
    }
    if candidate.ingress.received_at > publication_received_at ||
      publication_received_at.duration_since(candidate.ingress.received_at) >= freshness_lease
    {
      return true;
    }
    if snapshot
      .ingress_lifecycle
      .is_some_and(|lifecycle| lifecycle != candidate.ingress.lifecycle)
    {
      return true;
    }
    if snapshot.candidate_floor_lifecycle == Some(candidate.ingress.lifecycle) &&
      snapshot
        .candidate_floor_revision
        .is_some_and(|revision| candidate.ingress.revision <= revision)
    {
      return true;
    }
    if snapshot
      .ingress_revision
      .is_some_and(|revision| candidate.ingress.revision < revision)
    {
      return true;
    }
    snapshot.ingress_revision == Some(candidate.ingress.revision) && snapshot.latest_ingress != Some(candidate.ingress)
  }

  #[cfg(test)]
  fn heartbeat(&self, source: String, sequence: u64) -> Result<EnqueueStatus, TransportError> {
    self.heartbeat_with_queue(&Queue::new(), source, sequence)
  }

  fn heartbeat_with_queue(
    &self,
    queue: &Queue,
    source: String,
    sequence: u64
  ) -> Result<EnqueueStatus, TransportError> {
    let mut snapshot = self.lock_for_callback()?;
    let reconciliation = self.reconcile_at(&mut snapshot, Instant::now());
    if matches!(reconciliation, LeaseExpiry::Deadline | LeaseExpiry::Invalidated) {
      queue.request_clear();
    }
    if snapshot.hold_reason == Some(HoldReason::Silence) {
      return Err(TransportError::Lifecycle(
        "heartbeat is not allowed during silence hold"
      ));
    }
    if snapshot.held &&
      snapshot.hold_reason == Some(HoldReason::Absence) &&
      !snapshot.recovery_heartbeat_allowed &&
      snapshot.pending_admission.is_none()
    {
      self.revoke_snapshot(&mut snapshot);
      queue.request_clear();
    }
    if snapshot.owner_source.as_deref().is_some_and(|owner| owner != source) {
      return Err(TransportError::Lifecycle("source does not own this transport"));
    }
    if snapshot.owner_source.is_none() {
      snapshot.owner_source = Some(source.clone());
    }
    if snapshot.source.as_deref() == Some(source.as_str()) &&
      snapshot.heartbeat_sequence.is_some_and(|last| sequence <= last)
    {
      return Ok(EnqueueStatus::Stale);
    }
    snapshot.source = Some(source);
    snapshot.heartbeat_sequence = Some(sequence);
    snapshot.heartbeat_at = Some(Instant::now());
    Ok(EnqueueStatus::Queued)
  }

  #[cfg(test)]
  fn publish(
    &self,
    queue: &Queue,
    source: String,
    sequence: u64,
    payload: Vec<u8>,
    deadline: Instant
  ) -> Result<EnqueueStatus, TransportError> {
    let ticket = self.admit_input_compat(
      queue,
      None,
      Instant::now(),
      deadline.saturating_duration_since(Instant::now())
    )?;
    self.publish_with_candidate_admitted(
      queue,
      ticket,
      source,
      sequence,
      payload,
      deadline,
      None,
      deadline.saturating_duration_since(Instant::now())
    )
  }

  #[cfg(test)]
  fn publish_with_candidate(
    &self,
    queue: &Queue,
    source: String,
    sequence: u64,
    payload: Vec<u8>,
    deadline: Instant,
    candidate: Option<SilencePermissionCandidate>,
    freshness_lease: Duration
  ) -> Result<EnqueueStatus, TransportError> {
    let ticket = self.admit_input_compat(
      queue,
      candidate.as_ref().map(|candidate| candidate.ingress),
      Instant::now(),
      freshness_lease
    )?;
    self.publish_with_candidate_admitted(
      queue,
      ticket,
      source,
      sequence,
      payload,
      deadline,
      candidate,
      freshness_lease
    )
  }

  fn publish_with_candidate_admitted(
    &self,
    queue: &Queue,
    ticket: InputAdmissionTicket,
    source: String,
    sequence: u64,
    payload: Vec<u8>,
    deadline: Instant,
    candidate: Option<SilencePermissionCandidate>,
    freshness_lease: Duration
  ) -> Result<EnqueueStatus, TransportError> {
    let mut snapshot = self.lock_for_callback()?;
    let reconciliation = self.reconcile_at(&mut snapshot, Instant::now());
    if matches!(reconciliation, LeaseExpiry::Deadline | LeaseExpiry::Invalidated) {
      queue.request_clear();
    }
    if !self.ticket_is_valid(&snapshot, &ticket) || !Self::candidate_matches_ticket(&ticket, candidate.as_ref()) {
      return Ok(EnqueueStatus::Stale);
    }
    if snapshot.hold_reason == Some(HoldReason::Silence) {
      return Err(TransportError::Lifecycle("silence hold requires ingress recovery"));
    }
    if snapshot.source.as_deref() != Some(source.as_str()) || snapshot.heartbeat_sequence != Some(sequence) {
      return Err(TransportError::Lifecycle("publish requires a matching heartbeat"));
    }
    if !snapshot.recovery_required && snapshot.sample_sequence.is_some_and(|last| sequence <= last) {
      return Ok(EnqueueStatus::Stale);
    }
    if snapshot.recovery_required && snapshot.sample_sequence == Some(sequence) {
      return Ok(EnqueueStatus::Stale);
    }
    let publication_ticket = self.revocation_generation.load(Ordering::Acquire);
    let publication_received_at = Instant::now();
    // The caller supplies the immutable deadline captured for this
    // publication.  It is intentionally never recomputed after queueing;
    // lock/worker delay can only shorten the authorization window.
    let publication_deadline = deadline;
    if candidate
      .as_ref()
      .is_some_and(|candidate| self.candidate_is_stale(&snapshot, candidate, publication_received_at, freshness_lease))
    {
      return Ok(EnqueueStatus::Stale);
    }
    let generation = self.allocate_generation();
    let command = Command::Set {
      source: source.clone(),
      sequence,
      generation,
      payload: payload.clone()
    };
    let status = queue.try_replace(command);
    if matches!(status, EnqueueStatus::Queued | EnqueueStatus::Replaced) {
      if self.revocation_generation.load(Ordering::Acquire) != publication_ticket {
        queue.remove_generation(generation);
        queue.request_clear();
        return Ok(EnqueueStatus::Stale);
      }
      #[cfg(test)]
      if let Some((entered, release)) = self.publish_commit_pause.lock().ok().and_then(|mut hook| hook.take()) {
        let _ = entered.send(());
        let _ = release.recv();
      }
      snapshot.generation = generation;
      snapshot.sample_sequence = Some(sequence);
      snapshot.active = Some(ActiveSample {
        source,
        sequence,
        payload
      });
      snapshot.active_acked = false;
      snapshot.publication_receipt = Some(PublicationReceipt {
        generation,
        publication_received_at,
        lifecycle_ticket: publication_ticket,
        admission_ticket: ticket,
        silence_attached: false
      });
      snapshot.held = false;
      snapshot.hold_reason = None;
      snapshot.recovery_required = false;
      snapshot.recovery_heartbeat_allowed = false;
      snapshot.last_hold_sequence = None;
      snapshot.deadline = Some(publication_deadline);
      snapshot.silence_permission = candidate.and_then(|candidate| {
        let ingress = candidate.ingress;
        let valid_receipt = ingress.received_at <= publication_received_at &&
          publication_received_at.duration_since(ingress.received_at) < freshness_lease;
        let valid_fence = snapshot
          .ingress_lifecycle
          .is_none_or(|lifecycle| lifecycle == ingress.lifecycle) &&
          snapshot
            .ingress_revision
            .is_none_or(|revision| ingress.revision >= revision);
        if candidate.policy_verified && ingress.resolved && ingress.policy_verified && valid_receipt && valid_fence {
          snapshot.ingress_lifecycle = Some(ingress.lifecycle);
          snapshot.ingress_revision = Some(ingress.revision);
          snapshot.ingress_received_at = Some(ingress.received_at);
          snapshot.latest_ingress = Some(ingress);
          Some(AttachedSilencePermission {
            generation,
            publication_received_at,
            ack_deadline: publication_deadline,
            ingress,
            acked: false,
            silence_deadline: publication_deadline
          })
        } else {
          None
        }
      });
      let silence_attached = snapshot.silence_permission.is_some();
      if let Some(receipt) = snapshot.publication_receipt.as_mut() {
        receipt.silence_attached = silence_attached;
      }
      if snapshot.ingress_lifecycle.is_some() {
        snapshot.candidate_floor_lifecycle = snapshot.ingress_lifecycle;
        snapshot.candidate_floor_revision = snapshot.ingress_revision;
      }
      // A callback clear can revoke while this mutex is held. It must not be
      // undone by this older publication or lose its queued clear request.
      if self.revocation_generation.load(Ordering::Acquire) == publication_ticket &&
        self.ticket_is_valid(&snapshot, &ticket) &&
        Self::candidate_matches_ticket(&ticket, candidate.as_ref())
      {
        snapshot.last_committed_admission = Some(ticket.serial);
        snapshot.pending_admission = None;
        self.invalidated.store(false, Ordering::Release);
      } else {
        queue.remove_generation(generation);
        self.reconcile_revocation(&mut snapshot);
        queue.request_clear();
        return Ok(EnqueueStatus::Stale);
      }
    }
    Ok(status)
  }

  #[cfg(test)]
  fn current_activity_generation(&self) -> Option<ActivityGeneration> {
    self.current_activity_generation_with_queue(&Queue::new())
  }

  fn current_activity_generation_with_queue(&self, queue: &Queue) -> Option<ActivityGeneration> {
    let mut snapshot = self.snapshot.lock().ok()?;
    let reconciliation = self.reconcile_at(&mut snapshot, Instant::now());
    if matches!(reconciliation, LeaseExpiry::Deadline | LeaseExpiry::Invalidated) {
      queue.request_clear();
    }
    snapshot
      .active
      .as_ref()
      .filter(|_| {
        snapshot.active_acked &&
          !self.invalidated.load(Ordering::Acquire) &&
          self.revocation_generation.load(Ordering::Acquire) < snapshot.generation.generation &&
          snapshot.source.as_deref() == snapshot.active.as_ref().map(|active| active.source.as_str()) &&
          snapshot.heartbeat_sequence == snapshot.active.as_ref().map(|active| active.sequence) &&
          (self.persistent_presence ||
            snapshot.held ||
            self
              .effective_finite_deadline(&snapshot)
              .is_some_and(|deadline| Instant::now() < deadline))
      })
      .and_then(|_| snapshot.active_generation())
  }

  #[cfg(test)]
  fn current_publication_receipt(&self) -> Option<PublicationReceipt> {
    self.current_publication_receipt_with_queue(&Queue::new())
  }

  fn current_publication_receipt_with_queue(&self, queue: &Queue) -> Option<PublicationReceipt> {
    let mut snapshot = self.snapshot.lock().ok()?;
    let reconciliation = self.reconcile_at(&mut snapshot, Instant::now());
    if matches!(reconciliation, LeaseExpiry::Deadline | LeaseExpiry::Invalidated) {
      queue.request_clear();
    }
    snapshot.publication_receipt
  }

  #[cfg(test)]
  fn current_hold_reason(&self) -> Option<HoldReason> {
    self.current_hold_reason_with_queue(&Queue::new())
  }

  fn current_hold_reason_with_queue(&self, queue: &Queue) -> Option<HoldReason> {
    let mut snapshot = self.snapshot.lock().ok()?;
    let reconciliation = self.reconcile_at(&mut snapshot, Instant::now());
    if matches!(reconciliation, LeaseExpiry::Deadline | LeaseExpiry::Invalidated) {
      queue.request_clear();
    }
    if snapshot.held { snapshot.hold_reason } else { None }
  }

  fn record_silence_ingress(
    &self,
    queue: &Queue,
    ingress: SilenceIngress,
    now: Instant,
    freshness_lease: Duration
  ) -> Result<EnqueueStatus, TransportError> {
    let mut snapshot = self.lock_for_callback()?;
    let reconciliation = self.reconcile_at(&mut snapshot, now);
    if matches!(reconciliation, LeaseExpiry::Deadline | LeaseExpiry::Invalidated) {
      queue.request_clear();
    }
    self.record_ingress_locked(&mut snapshot, queue, ingress, now, freshness_lease)
  }

  fn refresh_silence_permission(
    &self,
    queue: &Queue,
    generation: ActivityGeneration,
    ingress: SilenceIngress,
    now: Instant,
    freshness_lease: Duration
  ) -> Result<EnqueueStatus, TransportError> {
    let mut snapshot = self.lock_for_callback()?;
    let reconciliation = self.reconcile_at(&mut snapshot, now);
    if matches!(reconciliation, LeaseExpiry::Deadline | LeaseExpiry::Invalidated) {
      queue.request_clear();
      return Ok(EnqueueStatus::Stale);
    }
    if !ingress.resolved ||
      !ingress.policy_verified ||
      ingress.received_at > now ||
      now.duration_since(ingress.received_at) >= freshness_lease
    {
      return Ok(EnqueueStatus::Stale);
    }
    // Refresh is intentionally read-only with respect to the ingress fence.
    // The caller must first record this exact callback.  This prevents a
    // validated refresh from overwriting a newer unresolved callback.
    if snapshot.ingress_lifecycle != Some(ingress.lifecycle) ||
      snapshot.ingress_revision != Some(ingress.revision) ||
      snapshot.ingress_received_at != Some(ingress.received_at) ||
      snapshot.latest_ingress != Some(ingress)
    {
      return Ok(EnqueueStatus::Stale);
    }
    let Some(permission) = snapshot.silence_permission.as_ref() else {
      return Err(TransportError::Lifecycle("no silence permission is attached"));
    };
    let permission_generation = permission.generation;
    let permission_lifecycle = permission.ingress.lifecycle;
    let permission_revision = permission.ingress.revision;
    if permission_generation != generation ||
      permission_lifecycle != ingress.lifecycle ||
      ingress.revision <= permission_revision ||
      !permission.acked ||
      snapshot.held ||
      snapshot.recovery_required ||
      !snapshot.active_acked ||
      self.invalidated.load(Ordering::Acquire) ||
      self.revocation_generation.load(Ordering::Acquire) >= generation.generation
    {
      return Ok(EnqueueStatus::Stale);
    }
    let Some(silence_deadline) = ingress.received_at.checked_add(freshness_lease) else {
      return Err(TransportError::Lifecycle("silence ingress deadline overflow"));
    };
    let permission = snapshot.silence_permission.as_mut().expect("permission exists");
    permission.ingress = ingress;
    permission.silence_deadline = silence_deadline;
    Ok(EnqueueStatus::Queued)
  }

  #[cfg(test)]
  fn retain_existing(
    &self,
    source: String,
    sequence: u64,
    generation: ActivityGeneration,
    received_at: Instant,
    now: Instant,
    freshness_lease: Duration
  ) -> Result<EnqueueStatus, TransportError> {
    self.retain_existing_with_queue(
      &Queue::new(),
      source,
      sequence,
      generation,
      received_at,
      now,
      freshness_lease
    )
  }

  fn retain_existing_with_queue(
    &self,
    queue: &Queue,
    source: String,
    sequence: u64,
    generation: ActivityGeneration,
    received_at: Instant,
    now: Instant,
    freshness_lease: Duration
  ) -> Result<EnqueueStatus, TransportError> {
    if received_at > now {
      return Err(TransportError::Lifecycle("hold observation receipt is in the future"));
    }
    let age = now.duration_since(received_at);
    if age >= freshness_lease {
      return Ok(EnqueueStatus::Stale);
    }
    let mut snapshot = self.lock_for_callback()?;
    let reconciliation = self.reconcile_at(&mut snapshot, now);
    if matches!(reconciliation, LeaseExpiry::Deadline | LeaseExpiry::Invalidated) {
      queue.request_clear();
      return Ok(EnqueueStatus::Stale);
    }
    let Some(active) = snapshot.active.as_ref() else {
      return Err(TransportError::Lifecycle("no current activity can be retained"));
    };
    if snapshot.set_in_flight.is_some() {
      return Err(TransportError::Lifecycle("SET dispatch is in flight"));
    }
    if !snapshot.active_acked ||
      self.invalidated.load(Ordering::Acquire) ||
      self.revocation_generation.load(Ordering::Acquire) >= snapshot.generation.generation
    {
      return Err(TransportError::Lifecycle("current activity has not been accepted"));
    }
    if !snapshot.held &&
      self
        .effective_finite_deadline(&snapshot)
        .is_none_or(|deadline| now >= deadline)
    {
      return Ok(EnqueueStatus::Stale);
    }
    if snapshot.source.as_deref() != Some(active.source.as_str()) ||
      snapshot.heartbeat_sequence != Some(active.sequence)
    {
      return Err(TransportError::Lifecycle("current activity is no longer current"));
    }
    if active.source != source || snapshot.active_generation() != Some(generation) {
      return Err(TransportError::Lifecycle(
        "hold observation does not match current activity"
      ));
    }
    if snapshot.hold_reason == Some(HoldReason::Silence) {
      return Err(TransportError::Lifecycle("retain is not allowed during silence hold"));
    }
    if snapshot.last_hold_sequence.is_some_and(|last| sequence <= last) {
      return Ok(EnqueueStatus::Stale);
    }
    let observation_deadline = received_at
      .checked_add(freshness_lease)
      .ok_or(TransportError::Lifecycle("hold observation deadline overflow"))?;
    if observation_deadline <= now {
      return Ok(EnqueueStatus::Stale);
    }
    snapshot.last_hold_sequence = Some(sequence);
    snapshot.held = true;
    snapshot.hold_reason = Some(HoldReason::Absence);
    snapshot.recovery_required = false;
    snapshot.deadline = None;
    Ok(EnqueueStatus::Queued)
  }

  fn acknowledge_set(&self, command: &Command) -> LeaseExpiry {
    let Command::Set {
      source,
      sequence,
      generation,
      ..
    } = command
    else {
      return LeaseExpiry::NotExpired;
    };
    let Ok(mut snapshot) = self.snapshot.lock() else {
      return LeaseExpiry::NotExpired;
    };
    let now = Instant::now();
    let reconciliation = self.reconcile_at(&mut snapshot, now);
    if !matches!(reconciliation, LeaseExpiry::NotExpired) {
      return reconciliation;
    }
    if snapshot.held {
      return LeaseExpiry::Held;
    }
    let exact = snapshot.active.as_ref().is_some_and(|active| {
      active.source == *source && active.sequence == *sequence && snapshot.active_generation() == Some(*generation)
    });
    if !exact {
      return LeaseExpiry::NotExpired;
    }
    let silence_ack_valid = snapshot.silence_permission.as_ref().is_some_and(|permission| {
      permission.generation == *generation && now <= permission.ack_deadline && !snapshot.recovery_required
    });
    if silence_ack_valid {
      if let Some(permission) = snapshot.silence_permission.as_mut() {
        permission.acked = true;
        snapshot.active_acked = true;
      }
    } else if self.persistent_presence || snapshot.deadline.is_some_and(|deadline| now < deadline) {
      snapshot.active_acked = true;
    }
    LeaseExpiry::NotExpired
  }

  /// Admits one SET immediately before dispatch.  The lease mutex is held
  /// only while recording the generation-scoped admission; it is never held
  /// across IPC.
  #[cfg(test)]
  fn admit_set(&self, command: &Command, now: Instant) -> bool {
    self.admit_set_with_queue(&Queue::new(), command, now)
  }

  fn admit_set_with_queue(&self, queue: &Queue, command: &Command, now: Instant) -> bool {
    if self.invalidated.load(Ordering::Acquire) {
      return false;
    }
    let Ok(mut snapshot) = self.snapshot.lock() else {
      return false;
    };
    if !matches!(self.reconcile_at(&mut snapshot, now), LeaseExpiry::NotExpired) {
      queue.request_clear();
      return false;
    }
    if self.invalidated.load(Ordering::Acquire) ||
      self.revocation_generation.load(Ordering::Acquire) >= snapshot.generation.generation ||
      snapshot.held ||
      snapshot.recovery_required ||
      snapshot.set_in_flight.is_some()
    {
      return false;
    }
    let Command::Set {
      source,
      sequence,
      generation,
      ..
    } = command
    else {
      return false;
    };
    let valid = snapshot.active.as_ref().is_some_and(|active| {
      active.source == *source &&
        active.sequence == *sequence &&
        snapshot.active_generation() == Some(*generation) &&
        snapshot.source.as_deref() == Some(source.as_str()) &&
        snapshot.heartbeat_sequence == Some(*sequence) &&
        (self.persistent_presence || snapshot.deadline.is_some_and(|deadline| now < deadline))
    });
    if valid {
      snapshot.set_in_flight = Some(*generation);
    }
    valid
  }

  #[cfg(test)]
  fn admission_is_valid(&self, generation: ActivityGeneration, now: Instant) -> bool {
    self.admission_is_valid_with_queue(&Queue::new(), generation, now)
  }

  fn admission_is_valid_with_queue(&self, queue: &Queue, generation: ActivityGeneration, now: Instant) -> bool {
    let Ok(snapshot) = self.snapshot.lock() else {
      return false;
    };
    let mut snapshot = snapshot;
    if !matches!(self.reconcile_at(&mut snapshot, now), LeaseExpiry::NotExpired) {
      queue.request_clear();
      return false;
    }
    if self.invalidated.load(Ordering::Acquire) {
      return false;
    }
    self.revocation_generation.load(Ordering::Acquire) < snapshot.generation.generation &&
      !snapshot.held &&
      !snapshot.recovery_required &&
      snapshot.set_in_flight == Some(generation) &&
      snapshot.active_generation() == Some(generation) &&
      (self.persistent_presence || snapshot.deadline.is_some_and(|deadline| now < deadline))
  }

  fn finish_set(&self, generation: ActivityGeneration) {
    if let Ok(mut snapshot) = self.snapshot.lock() {
      if snapshot.set_in_flight == Some(generation) {
        snapshot.set_in_flight = None;
      }
    }
  }

  fn revoke_snapshot(&self, snapshot: &mut LeaseSnapshot) {
    let generation = self.allocate_generation();
    self
      .revocation_generation
      .fetch_max(generation.generation, Ordering::AcqRel);
    snapshot.active = None;
    snapshot.active_acked = false;
    snapshot.publication_receipt = None;
    snapshot.held = false;
    snapshot.hold_reason = None;
    snapshot.recovery_required = false;
    snapshot.recovery_heartbeat_allowed = false;
    snapshot.silence_permission = None;
    snapshot.last_hold_sequence = None;
    snapshot.deadline = None;
    snapshot.pending_admission = None;
    snapshot.generation = generation;
    self.invalidated.store(true, Ordering::Release);
  }

  fn revoke(&self) {
    self.invalidated.store(true, Ordering::Release);
    if let Ok(mut snapshot) = self.snapshot.try_lock() {
      self.revoke_snapshot(&mut snapshot);
    } else {
      let generation = self.allocate_generation();
      self
        .revocation_generation
        .fetch_max(generation.generation, Ordering::AcqRel);
    }
  }

  fn clear(&self) {
    self.revoke();
  }

  fn connection_lost(&self) {
    if self.persistent_presence {
      if let Ok(mut snapshot) = self.snapshot.lock() {
        self.reconcile_revocation(&mut snapshot);
        snapshot.active_acked = false;
        snapshot.set_in_flight = None;
      }
    } else {
      self.revoke();
    }
  }

  fn command_is_fresh(&self, command: &Command, now: Instant) -> bool {
    if self.invalidated.load(Ordering::Acquire) {
      return false;
    }
    let Ok(snapshot) = self.snapshot.lock() else {
      return false;
    };
    if self.revocation_generation.load(Ordering::Acquire) >= snapshot.generation.generation {
      return false;
    }
    let Some(active) = snapshot.active.as_ref() else {
      return false;
    };
    if snapshot.held {
      return false;
    }
    let Some(deadline) = snapshot.deadline else {
      return false;
    };
    match command {
      Command::Set { source, sequence, .. } => {
        active.source == *source &&
          active.sequence == *sequence &&
          snapshot.active_generation() == Some(command_generation(command)) &&
          snapshot.source.as_deref() == Some(source.as_str()) &&
          snapshot.heartbeat_sequence == Some(*sequence) &&
          (self.persistent_presence || now < deadline)
      }
      Command::Clear => false
    }
  }

  fn current_command(&self, now: Instant) -> Option<Command> {
    let Ok(snapshot) = self.snapshot.lock() else {
      return None;
    };
    let mut snapshot = snapshot;
    if !matches!(self.reconcile_at(&mut snapshot, now), LeaseExpiry::NotExpired) {
      return None;
    }
    if self.invalidated.load(Ordering::Acquire) {
      return None;
    }
    if self.revocation_generation.load(Ordering::Acquire) >= snapshot.generation.generation {
      return None;
    }
    let active = snapshot.active.as_ref()?;
    if snapshot.held {
      return None;
    }
    let deadline = snapshot.deadline?;
    if snapshot.source.as_deref() != Some(active.source.as_str()) ||
      snapshot.heartbeat_sequence != Some(active.sequence) ||
      (!self.persistent_presence && now >= deadline)
    {
      return None;
    }
    Some(Command::Set {
      source: active.source.clone(),
      sequence: active.sequence,
      generation: snapshot.active_generation().expect("active generation exists"),
      payload: active.payload.clone()
    })
  }

  fn expire(&self, now: Instant) -> LeaseExpiry {
    let Ok(mut snapshot) = self.snapshot.lock() else {
      return LeaseExpiry::NotExpired;
    };
    self.reconcile_at(&mut snapshot, now)
  }

  fn wait_duration(&self, now: Instant) -> Option<Duration> {
    if self.persistent_presence {
      return None;
    }
    let Ok(snapshot) = self.snapshot.lock() else {
      return Some(Duration::from_millis(1));
    };
    if snapshot.active.is_none() {
      return None;
    }
    if snapshot.held {
      return None;
    }
    let deadline = self.effective_finite_deadline(&snapshot)?;
    Some(deadline.saturating_duration_since(now))
  }
}

impl LeaseSnapshot {
  fn active_generation(&self) -> Option<ActivityGeneration> {
    self.active.as_ref().map(|_| self.generation)
  }
}

fn command_generation(command: &Command) -> ActivityGeneration {
  match command {
    Command::Set { generation, .. } => *generation,
    Command::Clear => ActivityGeneration {
      instance: 0,
      generation: 0
    }
  }
}

struct Queue {
  slot: Mutex<Option<Command>>,
  wake: Condvar,
  stopped: AtomicBool,
  // Low bit is the pending obligation; upper bits count clear requests so an
  // older SET/ACK cannot cancel a newer clear, even across concurrent calls.
  clear_state: AtomicU64
}

impl Queue {
  fn new() -> Self {
    Self {
      slot: Mutex::new(None),
      wake: Condvar::new(),
      stopped: AtomicBool::new(false),
      clear_state: AtomicU64::new(0)
    }
  }

  fn try_replace(&self, command: Command) -> EnqueueStatus {
    if self.stopped.load(Ordering::Acquire) {
      return EnqueueStatus::Stopped;
    }
    let mut slot = match self.slot.try_lock() {
      Ok(slot) => slot,
      Err(TryLockError::WouldBlock) => return EnqueueStatus::Busy,
      Err(TryLockError::Poisoned(_)) => return EnqueueStatus::Stopped
    };
    if self.stopped.load(Ordering::Acquire) {
      return EnqueueStatus::Stopped;
    }
    let status = if slot.replace(command).is_some() {
      EnqueueStatus::Replaced
    } else {
      EnqueueStatus::Queued
    };
    self.wake.notify_one();
    status
  }

  fn remove_generation(&self, generation: ActivityGeneration) {
    if let Ok(mut slot) = self.slot.lock() {
      if slot
        .as_ref()
        .is_some_and(|command| command_generation(command) == generation)
      {
        let _ = slot.take();
      }
    }
  }

  fn take(&self, timeout: Option<Duration>, wake_on_clear: bool) -> Option<Command> {
    self.take_inner(timeout, wake_on_clear, true)
  }

  fn take_retry(&self, timeout: Option<Duration>) -> Option<Command> {
    self.take_inner(timeout, false, false)
  }

  fn take_inner(&self, timeout: Option<Duration>, wake_on_clear: bool, bounded_wait: bool) -> Option<Command> {
    let deadline = timeout.map(|duration| Instant::now() + duration);
    let mut slot = self.slot.lock().ok()?;
    loop {
      if slot.is_some() {
        return slot.take();
      }
      if wake_on_clear && self.clear_requested() {
        return None;
      }
      if self.stopped.load(Ordering::Acquire) {
        return None;
      }
      match timeout {
        Some(_) => {
          let remaining = deadline?.saturating_duration_since(Instant::now());
          if remaining.is_zero() {
            return None;
          }
          // Cap scheduler waits for monitored lease deadlines.  Reconnect
          // backoff uses the separate exact-deadline path below so a queued
          // clear cannot turn retry delay into a hot loop.
          let wait_for = if bounded_wait { remaining.min(QUEUE_IDLE_POLL) } else { remaining };
          let (next, result) = self.wake.wait_timeout(slot, wait_for).ok()?;
          slot = next;
          if bounded_wait && slot.is_none() {
            return None;
          }
          if !bounded_wait && result.timed_out() && slot.is_none() {
            return None;
          }
        }
        None => {
          let (next, _) = self.wake.wait_timeout(slot, QUEUE_IDLE_POLL).ok()?;
          slot = next;
          if slot.is_none() {
            return None;
          }
        }
      }
    }
  }

  fn notify(&self) {
    self.wake.notify_one();
  }

  fn request_clear(&self) {
    let _ = self
      .clear_state
      .fetch_update(Ordering::AcqRel, Ordering::Acquire, |state| {
        state.checked_add(2).map(|next| next | 1)
      });
    // Reconciliation must publish the null into the bounded slot now, not
    // merely leave a latch for a later worker pass to notice.
    let _ = self.try_replace(Command::Clear);
    self.wake.notify_all();
  }

  fn clear_requested(&self) -> bool {
    self.clear_state.load(Ordering::Acquire) & 1 != 0
  }

  fn cancel_clear_if_unchanged(&self, expected: u64) {
    let _ = self
      .clear_state
      .compare_exchange(expected, expected & !1, Ordering::AcqRel, Ordering::Acquire);
  }

  fn acknowledge_clear(&self, expected: u64) {
    self.cancel_clear_if_unchanged(expected);
  }

  fn stop(&self) -> bool {
    let was_stopped = self.stopped.swap(true, Ordering::AcqRel);
    self.request_clear();
    self.wake.notify_all();
    !was_stopped
  }

  fn is_stopped(&self) -> bool {
    self.stopped.load(Ordering::Acquire)
  }
}

static WORKER_REGISTRY: OnceLock<Mutex<HashMap<String, Weak<AtomicBool>>>> = OnceLock::new();

fn acquire_worker(config: &TransportConfig) -> Result<Arc<AtomicBool>, TransportError> {
  let registry = WORKER_REGISTRY.get_or_init(|| Mutex::new(HashMap::new()));
  let mut registry = registry
    .lock()
    .map_err(|_| TransportError::Lifecycle("worker registry is poisoned"))?;
  registry.retain(|_, worker| worker.upgrade().is_some_and(|alive| alive.load(Ordering::Acquire)));
  let key = format!("{}:{}", config.client_id, config.pipe_index);
  if registry.contains_key(&key) {
    return Err(TransportError::WorkerAlreadyRunning);
  }
  let alive = Arc::new(AtomicBool::new(true));
  registry.insert(key, Arc::downgrade(&alive));
  Ok(alive)
}

fn validate_source(source: String) -> Result<String, TransportError> {
  if source.trim().is_empty() || source.len() > MAX_SOURCE_BYTES {
    return Err(TransportError::Lifecycle("source must be non-empty and bounded"));
  }
  Ok(source)
}

fn is_valid_application_id(value: &str) -> bool {
  (17..=20).contains(&value.len()) &&
    value.bytes().all(|byte| byte.is_ascii_digit()) &&
    value.bytes().any(|byte| byte != b'0')
}

#[cfg(not(windows))]
fn stream_is_fatal(_stream: &mut dyn IpcStream) -> bool {
  false
}

#[cfg(windows)]
fn stream_is_fatal(stream: &mut dyn IpcStream) -> bool {
  stream
    .as_any_mut()
    .downcast_mut::<WindowsPipe>()
    .is_some_and(|pipe| pipe.fatal)
}

fn worker_loop<C: IpcConnector>(
  config: TransportConfig,
  mut connector: C,
  queue: Arc<Queue>,
  lease: Arc<LeaseState>,
  status: Arc<TransportStatus>
) {
  let mut pending = None;
  let mut stream: Option<Box<dyn IpcStream>> = None;
  let mut retry_delay = config.reconnect_initial;
  let mut nonce = 0_u64;

  loop {
    if queue.is_stopped() {
      if let Some(stream) = stream.as_deref_mut() {
        nonce = nonce.wrapping_add(1);
        if send_command(stream, &Command::Clear, &config, nonce).is_ok() {
          status.record_ack(None);
          status.record_clear_ack();
        }
      }
      return;
    }

    pending = refresh_pending(pending, &lease, &status);
    if queue.clear_requested() {
      pending = Some(Command::Clear);
    }
    if pending.is_none() {
      pending = queue.take(lease.wait_duration(Instant::now()), true);
      if queue.is_stopped() {
        continue;
      }
      if pending.is_none() {
        match lease.expire(Instant::now()) {
          LeaseExpiry::Deadline => {
            status.record_lease_expiry();
            queue.request_clear();
            pending = Some(Command::Clear);
          }
          LeaseExpiry::Invalidated => {
            queue.request_clear();
            pending = Some(Command::Clear);
          }
          LeaseExpiry::Held | LeaseExpiry::NotExpired => {}
        }
      }
      if queue.clear_requested() {
        pending = Some(Command::Clear);
      }
      if pending.is_none() {
        continue;
      }
    }

    if stream.is_none() {
      status.set_stage(TransportStage::Connecting);
      match connector.connect() {
        Ok(mut candidate) => {
          if queue.is_stopped() {
            return;
          }
          if let Err(_error) = handshake(&mut *candidate, &config) {
            lease.connection_lost();
            if !config.persistent_presence {
              queue.request_clear();
            }
            status.set_stage(TransportStage::ReconnectFailure {
              stage: TransportFailureStage::Handshake
            });
            if stream_is_fatal(&mut *candidate) {
              return;
            }
            stream = None;
            if wait_for_retry(&queue, &mut pending, retry_delay) {
              retry_delay = next_delay(retry_delay, config.reconnect_max);
              continue;
            }
            return;
          }
          status.set_stage(TransportStage::Ready);
          if queue.is_stopped() {
            nonce = nonce.wrapping_add(1);
            if send_command(&mut *candidate, &Command::Clear, &config, nonce).is_ok() {
              status.record_ack(None);
              status.record_clear_ack();
            }
            return;
          }
          stream = Some(candidate);
          retry_delay = config.reconnect_initial;
        }
        Err(_error) => {
          lease.connection_lost();
          if !config.persistent_presence {
            queue.request_clear();
          }
          status.set_stage(TransportStage::ReconnectFailure {
            stage: TransportFailureStage::Connect
          });
          if wait_for_retry(&queue, &mut pending, retry_delay) {
            retry_delay = next_delay(retry_delay, config.reconnect_max);
            continue;
          }
          return;
        }
      }
    }

    if queue.clear_requested() {
      pending = Some(Command::Clear);
    }
    let Some(command) = refresh_pending(pending.take(), &lease, &status) else {
      continue;
    };
    // A newer ready publication must not replace an outstanding hard clear.
    // Deliver the null command first, then consider the new activity after its
    // ACK. The clear latch is generation-scoped by Queue::clear_state.
    let command = prioritize_clear(command, &queue);
    let admission = match &command {
      Command::Set { .. } => {
        let generation = command_generation(&command);
        if !lease.admit_set_with_queue(&queue, &command, Instant::now()) {
          continue;
        }
        #[cfg(test)]
        if let Some((entered, release)) = lease
          .dispatch_admission_pause
          .lock()
          .ok()
          .and_then(|mut hook| hook.take())
        {
          let _ = entered.send(());
          let _ = release.recv();
        }
        if !lease.admission_is_valid_with_queue(&queue, generation, Instant::now()) {
          lease.finish_set(generation);
          continue;
        }
        Some(generation)
      }
      Command::Clear => None
    };
    let clear_state_at_send = queue.clear_state.load(Ordering::Acquire);
    nonce = nonce.wrapping_add(1);
    let result = send_command(
      stream.as_deref_mut().expect("connected stream"),
      &command,
      &config,
      nonce
    );
    if let Some(generation) = admission {
      lease.finish_set(generation);
    }
    if result.is_err() {
      lease.connection_lost();
      if !config.persistent_presence {
        queue.request_clear();
      }
      status.set_stage(TransportStage::ReconnectFailure {
        stage: TransportFailureStage::Send
      });
      let fatal = stream.as_deref_mut().is_some_and(|stream| stream_is_fatal(stream));
      stream = None;
      if fatal {
        return;
      }
      pending = Some(command);
      if wait_for_retry(&queue, &mut pending, retry_delay) {
        retry_delay = next_delay(retry_delay, config.reconnect_max);
      } else {
        return;
      }
    } else {
      let sequence = match &command {
        Command::Set { sequence, .. } => Some(*sequence),
        Command::Clear => None
      };
      let acknowledgment = lease.acknowledge_set(&command);
      status.record_ack(sequence);
      if matches!(acknowledgment, LeaseExpiry::Deadline) {
        status.record_lease_expiry();
        queue.request_clear();
        pending = Some(Command::Clear);
      } else if matches!(acknowledgment, LeaseExpiry::Invalidated) {
        queue.request_clear();
        pending = Some(Command::Clear);
      }
      if matches!(command, Command::Clear) {
        status.record_clear_ack();
        queue.acknowledge_clear(clear_state_at_send);
        pending = lease.current_command(Instant::now());
      }
      retry_delay = config.reconnect_initial;
    }
  }
}

fn prioritize_clear(command: Command, queue: &Queue) -> Command {
  if queue.clear_requested() { Command::Clear } else { command }
}

fn refresh_pending(pending: Option<Command>, lease: &LeaseState, status: &TransportStatus) -> Option<Command> {
  let command = pending?;
  let now = Instant::now();
  match command {
    command @ Command::Set { .. } if lease.command_is_fresh(&command, now) => Some(command),
    Command::Set { .. } => match lease.expire(now) {
      LeaseExpiry::Held => None,
      LeaseExpiry::Deadline => {
        status.record_lease_expiry();
        Some(Command::Clear)
      }
      LeaseExpiry::Invalidated => Some(Command::Clear),
      LeaseExpiry::NotExpired => lease.current_command(now).or(Some(Command::Clear))
    },
    Command::Clear => lease.current_command(now).or(Some(Command::Clear))
  }
}

fn wait_for_retry(queue: &Queue, pending: &mut Option<Command>, delay: Duration) -> bool {
  if let Some(command) = queue.take_retry(Some(delay)) {
    let command_is_clear = matches!(&command, Command::Clear);
    let duplicate_clear = pending
      .as_ref()
      .is_some_and(|pending| matches!(pending, Command::Clear)) &&
      command_is_clear;
    if !duplicate_clear {
      *pending = Some(command);
    } else {
      // Consume a stale queued clear, then wait on the durable backoff.  The
      // duplicate must not make a failed connector spin without delay.
      let _ = queue.take_retry(Some(delay));
    }
  }
  !queue.is_stopped()
}

fn next_delay(current: Duration, maximum: Duration) -> Duration {
  current.checked_mul(2).unwrap_or(maximum).min(maximum)
}

fn handshake(stream: &mut dyn IpcStream, config: &TransportConfig) -> Result<(), TransportError> {
  let payload = serde_json::to_vec(&json!({"v": 1, "client_id": config.client_id}))
    .map_err(|error| TransportError::InvalidJson(error.to_string()))?;
  let deadline = Instant::now() + config.io_timeout;
  write_frame_until(stream, OP_HANDSHAKE, &payload, config.max_payload_bytes, Some(deadline))?;
  let frame = read_response(stream, config.max_payload_bytes, deadline)?;
  expect_response(&frame, true, None)
}

fn send_command(
  stream: &mut dyn IpcStream,
  command: &Command,
  config: &TransportConfig,
  nonce: u64
) -> Result<(), TransportError> {
  let payload = match command {
    Command::Set { payload: probe, .. } => rebuild_command(probe, nonce, false)?,
    Command::Clear => build_command_payload(std::process::id(), &[], &nonce.to_string(), true)?
  };
  let deadline = Instant::now() + config.io_timeout;
  write_frame_until(stream, OP_FRAME, &payload, config.max_payload_bytes, Some(deadline))?;
  let frame = read_response(stream, config.max_payload_bytes, deadline)?;
  let nonce = nonce.to_string();
  expect_response(&frame, false, Some(&nonce))
}

fn rebuild_command(probe: &[u8], nonce: u64, clear: bool) -> Result<Vec<u8>, TransportError> {
  let value: Value = serde_json::from_slice(probe).map_err(|error| TransportError::InvalidJson(error.to_string()))?;
  let activity = if clear {
    Value::Null
  } else {
    value
      .get("args")
      .and_then(|args| args.get("activity"))
      .cloned()
      .ok_or_else(|| TransportError::Protocol("SET_ACTIVITY probe has no activity".to_owned()))?
  };
  let payload = json!({
    "cmd": "SET_ACTIVITY",
    "args": {"pid": std::process::id(), "activity": activity},
    "nonce": nonce.to_string(),
  });
  serde_json::to_vec(&payload).map_err(|error| TransportError::InvalidJson(error.to_string()))
}

fn build_command_payload(pid: u32, activity: &[u8], nonce: &str, clear: bool) -> Result<Vec<u8>, TransportError> {
  if nonce.is_empty() {
    return Err(TransportError::Protocol(
      "SET_ACTIVITY nonce must be non-empty".to_owned()
    ));
  }
  let activity = if clear {
    Value::Null
  } else {
    serde_json::from_slice(activity).map_err(|error| TransportError::InvalidJson(error.to_string()))?
  };
  serde_json::to_vec(&json!({
    "cmd": "SET_ACTIVITY",
    "args": {"pid": pid, "activity": activity},
    "nonce": nonce,
  }))
  .map_err(|error| TransportError::InvalidJson(error.to_string()))
}

fn read_response(
  stream: &mut dyn IpcStream,
  maximum: usize,
  deadline: Instant
) -> Result<(u32, Vec<u8>), TransportError> {
  loop {
    if Instant::now() >= deadline {
      return Err(TransportError::Io(io::Error::new(
        io::ErrorKind::TimedOut,
        "Discord IPC exchange deadline exceeded"
      )));
    }
    let frame = read_frame_until(stream, maximum, Some(deadline))?;
    match frame.0 {
      OP_PING => write_frame_until(stream, OP_PONG, &frame.1, maximum, Some(deadline))?,
      OP_FRAME => return Ok(frame),
      opcode => return Err(TransportError::Protocol(format!("unexpected response opcode {opcode}")))
    }
  }
}

/// Encodes and writes one Discord IPC frame.
pub fn write_frame(stream: &mut dyn Write, opcode: u32, payload: &[u8], maximum: usize) -> Result<(), TransportError> {
  write_frame_until_io(stream, opcode, payload, maximum)
}

fn write_frame_until(
  stream: &mut dyn IpcStream,
  opcode: u32,
  payload: &[u8],
  maximum: usize,
  deadline: Option<Instant>
) -> Result<(), TransportError> {
  let frame = build_frame(opcode, payload, maximum)?;
  write_all_until(stream, &frame, deadline)?;
  stream.flush()?;
  Ok(())
}

fn write_frame_until_io(
  stream: &mut dyn Write,
  opcode: u32,
  payload: &[u8],
  maximum: usize
) -> Result<(), TransportError> {
  let frame = build_frame(opcode, payload, maximum)?;
  stream.write_all(&frame)?;
  stream.flush()?;
  Ok(())
}

fn build_frame(opcode: u32, payload: &[u8], maximum: usize) -> Result<Vec<u8>, TransportError> {
  validate_payload(payload, maximum)?;
  let mut frame = Vec::with_capacity(8 + payload.len());
  frame.extend_from_slice(&opcode.to_le_bytes());
  frame.extend_from_slice(&(payload.len() as u32).to_le_bytes());
  frame.extend_from_slice(payload);
  Ok(frame)
}

fn validate_payload(payload: &[u8], maximum: usize) -> Result<(), TransportError> {
  if payload.len() > maximum || payload.len() > HARD_MAX_PAYLOAD_BYTES {
    return Err(TransportError::PayloadTooLarge {
      actual: payload.len(),
      maximum: maximum.min(HARD_MAX_PAYLOAD_BYTES)
    });
  }
  Ok(())
}

fn write_all_until(stream: &mut dyn IpcStream, bytes: &[u8], deadline: Option<Instant>) -> Result<(), TransportError> {
  let mut offset = 0usize;
  while offset < bytes.len() {
    if let Some(deadline) = deadline {
      if Instant::now() >= deadline {
        return Err(TransportError::Io(io::Error::new(
          io::ErrorKind::TimedOut,
          "Discord IPC exchange deadline exceeded"
        )));
      }
      set_stream_deadline(stream, Some(deadline))?;
    }
    let written = stream.write(&bytes[offset..])?;
    if written == 0 {
      return Err(TransportError::Io(io::Error::new(
        io::ErrorKind::WriteZero,
        "Discord IPC write returned zero"
      )));
    }
    offset += written;
  }
  Ok(())
}

/// Reads one bounded Discord IPC frame.
pub fn read_frame(stream: &mut dyn Read, maximum: usize) -> Result<(u32, Vec<u8>), TransportError> {
  read_frame_io(stream, maximum)
}

fn read_frame_until(
  stream: &mut dyn IpcStream,
  maximum: usize,
  deadline: Option<Instant>
) -> Result<(u32, Vec<u8>), TransportError> {
  let mut header = [0_u8; 8];
  read_exact_until(stream, &mut header, deadline)?;
  let opcode = u32::from_le_bytes(header[..4].try_into().expect("header size"));
  let length = u32::from_le_bytes(header[4..].try_into().expect("header size")) as usize;
  validate_length(length, maximum)?;
  let mut payload = vec![0_u8; length];
  read_exact_until(stream, &mut payload, deadline)?;
  Ok((opcode, payload))
}

fn read_frame_io(stream: &mut dyn Read, maximum: usize) -> Result<(u32, Vec<u8>), TransportError> {
  let mut header = [0_u8; 8];
  stream.read_exact(&mut header)?;
  let opcode = u32::from_le_bytes(header[..4].try_into().expect("header size"));
  let length = u32::from_le_bytes(header[4..].try_into().expect("header size")) as usize;
  validate_length(length, maximum)?;
  let mut payload = vec![0_u8; length];
  stream.read_exact(&mut payload)?;
  Ok((opcode, payload))
}

fn read_exact_until(
  stream: &mut dyn IpcStream,
  bytes: &mut [u8],
  deadline: Option<Instant>
) -> Result<(), TransportError> {
  let mut offset = 0usize;
  while offset < bytes.len() {
    if let Some(deadline) = deadline {
      if Instant::now() >= deadline {
        return Err(TransportError::Io(io::Error::new(
          io::ErrorKind::TimedOut,
          "Discord IPC exchange deadline exceeded"
        )));
      }
      set_stream_deadline(stream, Some(deadline))?;
    }
    let read = stream.read(&mut bytes[offset..])?;
    if read == 0 {
      return Err(TransportError::Io(io::Error::new(
        io::ErrorKind::UnexpectedEof,
        "Discord IPC closed while reading a frame"
      )));
    }
    offset += read;
  }
  Ok(())
}

fn validate_length(length: usize, maximum: usize) -> Result<(), TransportError> {
  if length > maximum || length > HARD_MAX_PAYLOAD_BYTES {
    return Err(TransportError::PayloadTooLarge {
      actual: length,
      maximum: maximum.min(HARD_MAX_PAYLOAD_BYTES)
    });
  }
  Ok(())
}

#[cfg(all(not(windows), unix))]
fn set_stream_deadline(stream: &mut dyn IpcStream, deadline: Option<Instant>) -> io::Result<()> {
  use std::os::unix::net::UnixStream;

  if let Some(deadline) = deadline {
    let remaining = deadline.saturating_duration_since(Instant::now());
    if remaining.is_zero() {
      return Err(io::Error::new(
        io::ErrorKind::TimedOut,
        "Discord IPC exchange deadline exceeded"
      ));
    }
    if let Some(unix_stream) = stream.as_any_mut().downcast_mut::<UnixStream>() {
      unix_stream.set_read_timeout(Some(remaining))?;
      unix_stream.set_write_timeout(Some(remaining))?;
    }
  }
  Ok(())
}

#[cfg(all(not(windows), not(unix)))]
fn set_stream_deadline(_stream: &mut dyn IpcStream, _deadline: Option<Instant>) -> io::Result<()> {
  Err(io::Error::new(
    io::ErrorKind::Unsupported,
    "unsupported IPC endpoint platform"
  ))
}

#[cfg(windows)]
fn set_stream_deadline(stream: &mut dyn IpcStream, deadline: Option<Instant>) -> io::Result<()> {
  if let Some(pipe) = stream.as_any_mut().downcast_mut::<WindowsPipe>() {
    pipe.deadline = deadline;
  }
  Ok(())
}

fn expect_response(
  frame: &(u32, Vec<u8>),
  handshake: bool,
  expected_nonce: Option<&str>
) -> Result<(), TransportError> {
  if frame.0 != OP_FRAME {
    return Err(TransportError::Protocol(format!(
      "unexpected response opcode {}",
      frame.0
    )));
  }
  let value: Value =
    serde_json::from_slice(&frame.1).map_err(|error| TransportError::InvalidJson(error.to_string()))?;
  let event = value.get("evt");
  if handshake && event.and_then(Value::as_str) != Some("READY") {
    return Err(TransportError::Protocol("handshake did not return READY".to_owned()));
  }
  if event.and_then(Value::as_str) == Some("ERROR") {
    return Err(TransportError::Protocol(
      value
        .get("data")
        .map(Value::to_string)
        .unwrap_or_else(|| "Discord returned ERROR".to_owned())
    ));
  }
  if let Some(expected) = expected_nonce {
    let actual = value
      .get("nonce")
      .and_then(Value::as_str)
      .filter(|nonce| !nonce.is_empty())
      .ok_or_else(|| TransportError::Protocol("command response is missing nonce".to_owned()))?;
    if actual != expected {
      return Err(TransportError::Protocol("response nonce mismatch".to_owned()));
    }
  }
  Ok(())
}

struct SystemConnector {
  config: TransportConfig
}

impl SystemConnector {
  fn new(config: TransportConfig) -> Self {
    Self { config }
  }
}

#[cfg(unix)]
impl IpcConnector for SystemConnector {
  fn connect(&mut self) -> io::Result<Box<dyn IpcStream>> {
    use std::os::unix::net::UnixStream;

    let paths = unix_socket_candidates(self.config.pipe_index);
    let mut last_error = None;
    for path in paths {
      match UnixStream::connect(&path) {
        Ok(stream) => {
          stream.set_read_timeout(Some(self.config.io_timeout))?;
          stream.set_write_timeout(Some(self.config.io_timeout))?;
          return Ok(Box::new(stream));
        }
        Err(error) => last_error = Some(error)
      }
    }
    Err(last_error.unwrap_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no Discord IPC socket candidates")))
  }
}

#[cfg(unix)]
fn unix_socket_candidates(index: u8) -> Vec<std::path::PathBuf> {
  let name = format!("discord-ipc-{index}");
  let mut candidates = Vec::new();
  for variable in ["ANDROMEDA_DISCORD_IPC_PATH", "DISCORD_IPC_PATH"] {
    if let Ok(path) = std::env::var(variable) {
      if !path.trim().is_empty() {
        candidates.push(path.into());
        return candidates;
      }
    }
  }
  if let Ok(path) = std::env::var("XDG_RUNTIME_DIR") {
    candidates.push(std::path::PathBuf::from(path).join(&name));
  }
  if let Ok(path) = std::env::var("TMPDIR") {
    candidates.push(std::path::PathBuf::from(path).join(&name));
  }
  candidates.push(std::path::PathBuf::from("/tmp").join(name));
  candidates
}

#[cfg(windows)]
impl IpcConnector for SystemConnector {
  fn connect(&mut self) -> io::Result<Box<dyn IpcStream>> {
    let path = format!(r"\\.\pipe\discord-ipc-{}", self.config.pipe_index);
    Ok(Box::new(WindowsPipe::connect(&path, self.config.io_timeout)?))
  }
}

#[cfg(windows)]
struct WindowsPipe {
  handle: Arc<WindowsHandle>,
  timeout: Duration,
  deadline: Option<Instant>,
  fatal: bool
}

#[cfg(windows)]
struct WindowsHandle {
  raw: *mut std::ffi::c_void
}

#[cfg(windows)]
unsafe impl Send for WindowsHandle {}

#[cfg(windows)]
unsafe impl Sync for WindowsHandle {}

#[cfg(windows)]
impl Drop for WindowsHandle {
  fn drop(&mut self) {
    // SAFETY: the last WindowsHandle owns the handle and closes it exactly once.
    if !self.raw.is_null() {
      unsafe { CloseHandle(self.raw) };
    }
  }
}

#[cfg(windows)]
unsafe impl Send for WindowsPipe {}

#[cfg(windows)]
impl WindowsPipe {
  fn connect(path: &str, timeout: Duration) -> io::Result<Self> {
    use std::os::windows::ffi::OsStrExt;
    let path = std::ffi::OsStr::new(path)
      .encode_wide()
      .chain(Some(0))
      .collect::<Vec<_>>();
    let timeout_ms = timeout.as_millis().min(u32::MAX as u128) as u32;
    // SAFETY: the path is NUL-terminated and all pointers are valid for the
    // duration of each Win32 call. The returned handle is owned by Self.
    let available = unsafe { WaitNamedPipeW(path.as_ptr(), timeout_ms) };
    if available == 0 {
      return Err(io::Error::last_os_error());
    }
    let handle = unsafe {
      CreateFileW(
        path.as_ptr(),
        0xC0000000,
        0,
        std::ptr::null_mut(),
        3,
        0x80 | 0x40000000,
        std::ptr::null_mut()
      )
    };
    if handle == INVALID_HANDLE_VALUE {
      return Err(io::Error::last_os_error());
    }
    Ok(Self {
      handle: Arc::new(WindowsHandle { raw: handle }),
      timeout,
      deadline: None,
      fatal: false
    })
  }

  fn operation_deadline(&self) -> Instant {
    self.deadline.unwrap_or_else(|| Instant::now() + self.timeout)
  }

  fn remaining_ms(deadline: Instant) -> u32 {
    deadline
      .saturating_duration_since(Instant::now())
      .as_millis()
      .min(u32::MAX as u128) as u32
  }
}

#[cfg(windows)]
impl Read for WindowsPipe {
  fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
    if self.fatal {
      return Err(io::Error::new(
        io::ErrorKind::BrokenPipe,
        "Discord IPC endpoint failed closed"
      ));
    }
    if output.is_empty() {
      return Ok(0);
    }
    let deadline = self.operation_deadline();
    loop {
      if Instant::now() >= deadline {
        return Err(io::Error::new(io::ErrorKind::TimedOut, "Discord IPC read timed out"));
      }
      let mut available = 0_u32;
      // SAFETY: handle and output pointers are valid for these calls.
      let peeked = unsafe {
        PeekNamedPipe(
          self.handle.raw,
          std::ptr::null_mut(),
          0,
          std::ptr::null_mut(),
          &mut available,
          std::ptr::null_mut()
        )
      };
      if peeked == 0 {
        return Err(io::Error::last_os_error());
      }
      if available > 0 {
        return match overlapped_read(Arc::clone(&self.handle), output, deadline) {
          Ok(read) => Ok(read),
          Err(failure) => {
            self.fatal |= failure.fatal;
            Err(failure.error)
          }
        };
      }
      thread::sleep(Duration::from_millis(2));
    }
  }
}

#[cfg(windows)]
impl Write for WindowsPipe {
  fn write(&mut self, input: &[u8]) -> io::Result<usize> {
    if self.fatal {
      return Err(io::Error::new(
        io::ErrorKind::BrokenPipe,
        "Discord IPC endpoint failed closed"
      ));
    }
    if input.is_empty() {
      return Ok(0);
    }
    match overlapped_write(Arc::clone(&self.handle), input, self.operation_deadline()) {
      Ok(written) => Ok(written),
      Err(failure) => {
        self.fatal |= failure.fatal;
        Err(failure.error)
      }
    }
  }

  fn flush(&mut self) -> io::Result<()> {
    Ok(())
  }
}

#[cfg(windows)]
#[repr(C)]
struct Overlapped {
  internal: usize,
  internal_high: usize,
  offset: u32,
  offset_high: u32,
  event: *mut std::ffi::c_void
}

#[cfg(windows)]
struct PendingIo {
  overlapped: Overlapped,
  event: *mut std::ffi::c_void,
  handle: Arc<WindowsHandle>,
  buffer: Vec<u8>
}

#[cfg(windows)]
impl PendingIo {
  fn new(handle: Arc<WindowsHandle>, event: *mut std::ffi::c_void, buffer: Vec<u8>) -> Box<Self> {
    Box::new(Self {
      overlapped: Overlapped {
        internal: 0,
        internal_high: 0,
        offset: 0,
        offset_high: 0,
        event
      },
      event,
      handle,
      buffer
    })
  }
}

#[cfg(windows)]
impl Drop for PendingIo {
  fn drop(&mut self) {
    // SAFETY: PendingIo is dropped only after the operation reached terminal
    // completion. An indeterminate operation is deliberately leaked instead.
    if !self.event.is_null() {
      unsafe { CloseHandle(self.event) };
    }
  }
}

#[cfg(windows)]
struct OverlappedFailure {
  error: io::Error,
  fatal: bool
}

#[cfg(windows)]
fn overlapped_read(
  handle: Arc<WindowsHandle>,
  output: &mut [u8],
  deadline: Instant
) -> Result<usize, OverlappedFailure> {
  let (transferred, buffer) = overlapped_transfer(handle, vec![0; output.len()], deadline, false)?;
  output[..transferred].copy_from_slice(&buffer[..transferred]);
  Ok(transferred)
}

#[cfg(windows)]
fn overlapped_write(handle: Arc<WindowsHandle>, input: &[u8], deadline: Instant) -> Result<usize, OverlappedFailure> {
  overlapped_transfer(handle, input.to_vec(), deadline, true).map(|(transferred, _)| transferred)
}

#[cfg(windows)]
fn overlapped_transfer(
  handle: Arc<WindowsHandle>,
  buffer: Vec<u8>,
  deadline: Instant,
  write: bool
) -> Result<(usize, Vec<u8>), OverlappedFailure> {
  if Instant::now() >= deadline {
    return Err(OverlappedFailure {
      error: io::Error::new(io::ErrorKind::TimedOut, "Discord IPC I/O deadline exceeded"),
      fatal: false
    });
  }
  // SAFETY: the event is unnamed and owned by this operation; the handle is
  // an overlapped pipe handle owned by WindowsPipe.
  let event = unsafe { CreateEventW(std::ptr::null_mut(), 1, 0, std::ptr::null()) };
  if event.is_null() {
    return Err(OverlappedFailure {
      error: io::Error::last_os_error(),
      fatal: false
    });
  }
  let length = buffer.len();
  let mut operation = PendingIo::new(Arc::clone(&handle), event, buffer);
  let mut transferred = 0_u32;
  let ok = if write {
    unsafe {
      WriteFile(
        handle.raw,
        operation.buffer.as_ptr().cast(),
        length.min(u32::MAX as usize) as u32,
        &mut transferred,
        (&mut operation.overlapped as *mut Overlapped).cast()
      )
    }
  } else {
    unsafe {
      ReadFile(
        handle.raw,
        operation.buffer.as_mut_ptr().cast(),
        length.min(u32::MAX as usize) as u32,
        &mut transferred,
        (&mut operation.overlapped as *mut Overlapped).cast()
      )
    }
  };
  if ok == 0 {
    let error = io::Error::last_os_error();
    if error.raw_os_error() != Some(ERROR_IO_PENDING as i32) {
      drop(operation);
      return Err(OverlappedFailure { error, fatal: false });
    }
    let wait = unsafe { WaitForSingleObject(event, WindowsPipe::remaining_ms(deadline)) };
    if wait == WAIT_OBJECT_0 {
      let completed = unsafe {
        GetOverlappedResult(
          handle.raw,
          (&mut operation.overlapped as *mut Overlapped).cast(),
          &mut transferred,
          0
        )
      };
      if completed != 0 {
        let buffer = operation.buffer.clone();
        drop(operation);
        return Ok((transferred as usize, buffer));
      }
      let error = io::Error::last_os_error();
      return pending_failure(operation, &mut transferred, error);
    }
    let error = if wait == WAIT_TIMEOUT {
      io::Error::new(io::ErrorKind::TimedOut, "Discord IPC I/O deadline exceeded")
    } else {
      io::Error::last_os_error()
    };
    return pending_failure(operation, &mut transferred, error);
  }
  let buffer = operation.buffer.clone();
  drop(operation);
  Ok((transferred as usize, buffer))
}

#[cfg(windows)]
fn pending_failure(
  mut operation: Box<PendingIo>,
  transferred: &mut u32,
  error: io::Error
) -> Result<(usize, Vec<u8>), OverlappedFailure> {
  match cancel_and_drain(&mut operation, transferred) {
    Ok(()) => {
      drop(operation);
      Err(OverlappedFailure { error, fatal: false })
    }
    Err(drain_error) => {
      // SAFETY: the operation, event, buffer, and Arc-owned handle are
      // intentionally never released after an indeterminate drain. The
      // caller marks the endpoint fatal, so this is a fail-closed leak rather
      // than a use-after-free or unsafe replacement attempt.
      let _ = Box::leak(operation);
      Err(OverlappedFailure {
        error: drain_error,
        fatal: true
      })
    }
  }
}

#[cfg(windows)]
fn cancel_and_drain(operation: &mut PendingIo, transferred: &mut u32) -> io::Result<()> {
  // SAFETY: the operation is pending on this handle and the OVERLAPPED value
  // remains heap-owned until GetOverlappedResult confirms completion or the
  // operation is intentionally leaked as indeterminate.
  let _cancel_result = unsafe {
    CancelIoEx(
      operation.handle.raw,
      (&mut operation.overlapped as *mut Overlapped).cast()
    )
  };
  let completed = unsafe {
    GetOverlappedResult(
      operation.handle.raw,
      (&mut operation.overlapped as *mut Overlapped).cast(),
      transferred,
      1
    )
  };
  if completed != 0 {
    return Ok(());
  }
  let error = io::Error::last_os_error();
  if error.raw_os_error() == Some(ERROR_OPERATION_ABORTED as i32) {
    Ok(())
  } else {
    Err(error)
  }
}

#[cfg(windows)]
const INVALID_HANDLE_VALUE: *mut std::ffi::c_void = -1_isize as *mut std::ffi::c_void;

#[cfg(windows)]
unsafe extern "system" {
  fn CloseHandle(handle: *mut std::ffi::c_void) -> i32;
  fn CreateEventW(
    attributes: *mut std::ffi::c_void,
    manual_reset: i32,
    initial_state: i32,
    name: *const u16
  ) -> *mut std::ffi::c_void;
  fn WaitForSingleObject(handle: *mut std::ffi::c_void, milliseconds: u32) -> u32;
  fn GetOverlappedResult(
    handle: *mut std::ffi::c_void,
    overlapped: *mut std::ffi::c_void,
    transferred: *mut u32,
    wait: i32
  ) -> i32;
  fn CancelIoEx(handle: *mut std::ffi::c_void, overlapped: *mut std::ffi::c_void) -> i32;
  fn CreateFileW(
    name: *const u16,
    access: u32,
    share: u32,
    security: *mut std::ffi::c_void,
    creation: u32,
    flags: u32,
    template: *mut std::ffi::c_void
  ) -> *mut std::ffi::c_void;
  fn WaitNamedPipeW(name: *const u16, timeout: u32) -> i32;
  fn PeekNamedPipe(
    handle: *mut std::ffi::c_void,
    buffer: *mut std::ffi::c_void,
    length: u32,
    read: *mut u32,
    available: *mut u32,
    left: *mut u32
  ) -> i32;
  fn ReadFile(
    handle: *mut std::ffi::c_void,
    buffer: *mut std::ffi::c_void,
    length: u32,
    read: *mut u32,
    overlapped: *mut std::ffi::c_void
  ) -> i32;
  fn WriteFile(
    handle: *mut std::ffi::c_void,
    buffer: *const std::ffi::c_void,
    length: u32,
    written: *mut u32,
    overlapped: *mut std::ffi::c_void
  ) -> i32;
}

#[cfg(windows)]
const ERROR_IO_PENDING: u32 = 997;
#[cfg(windows)]
const ERROR_OPERATION_ABORTED: u32 = 995;
#[cfg(windows)]
const WAIT_OBJECT_0: u32 = 0;
#[cfg(windows)]
const WAIT_TIMEOUT: u32 = 258;

#[cfg(test)]
mod tests;
