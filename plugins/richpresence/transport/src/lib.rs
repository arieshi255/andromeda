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
use std::sync::atomic::{AtomicBool, Ordering};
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
  pub freshness_lease: Duration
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
      freshness_lease: Duration::from_secs(2)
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

/// Compatibility name for callers that prefer the feature name.
pub type RichPresenceTransport = DiscordIpc;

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
    let lease = Arc::new(LeaseState::new());
    let status = Arc::new(TransportStatus::new());
    let worker_queue = Arc::clone(&queue);
    let worker_lease = Arc::clone(&lease);
    let worker_status = Arc::clone(&status);
    let worker_alive_for_thread = Arc::clone(&worker_alive);
    let worker = thread::Builder::new()
      .name("andromeda-richpresence-ipc".to_owned())
      .spawn(move || {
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
    let status = self.lease.heartbeat(source, sequence)?;
    self.queue.notify();
    self.status.record_heartbeat(status);
    Ok(status)
  }

  /// Publishes one sample after the matching producer heartbeat.  A newer
  /// sample replaces an older queued sample; stale source/sequence pairs are
  /// rejected and cannot resurrect an expired activity.
  pub fn publish(&self, sample: PresenceSample) -> Result<EnqueueStatus, TransportError> {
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
    let result = self.lease.publish(
      &self.queue,
      source,
      sample.sequence,
      probe,
      Instant::now() + self.freshness_lease
    );
    if let Ok(status) = result {
      self.status.record_publish(status);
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
    self.lease.clear();
    self.queue.request_clear();
    Ok(self.queue.try_replace(Command::Clear))
  }

  /// Requests a non-blocking graceful stop.  The worker sends one best-effort
  /// clear on its existing connection and then exits without reconnecting.
  /// This method is safe to call from a render/plugin callback.
  pub fn stop(&self) -> bool {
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
  owner_source: Option<String>,
  source: Option<String>,
  heartbeat_sequence: Option<u64>,
  heartbeat_at: Option<Instant>,
  deadline: Option<Instant>,
  sample_sequence: Option<u64>,
  active: Option<ActiveSample>
}

struct LeaseState {
  snapshot: Mutex<LeaseSnapshot>,
  invalidated: AtomicBool
}

impl LeaseState {
  fn new() -> Self {
    Self {
      snapshot: Mutex::new(LeaseSnapshot {
        owner_source: None,
        source: None,
        heartbeat_sequence: None,
        heartbeat_at: None,
        deadline: None,
        sample_sequence: None,
        active: None
      }),
      invalidated: AtomicBool::new(false)
    }
  }

  fn lock_for_callback(&self) -> Result<MutexGuard<'_, LeaseSnapshot>, TransportError> {
    self.snapshot.try_lock().map_err(|error| match error {
      TryLockError::Poisoned(_) => TransportError::Lifecycle("presence state is poisoned"),
      TryLockError::WouldBlock => TransportError::Lifecycle("presence state is busy")
    })
  }

  fn heartbeat(&self, source: String, sequence: u64) -> Result<EnqueueStatus, TransportError> {
    let mut snapshot = self.lock_for_callback()?;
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

  fn publish(
    &self,
    queue: &Queue,
    source: String,
    sequence: u64,
    payload: Vec<u8>,
    deadline: Instant
  ) -> Result<EnqueueStatus, TransportError> {
    let mut snapshot = self.lock_for_callback()?;
    if snapshot.source.as_deref() != Some(source.as_str()) || snapshot.heartbeat_sequence != Some(sequence) {
      return Err(TransportError::Lifecycle("publish requires a matching heartbeat"));
    }
    if snapshot.sample_sequence.is_some_and(|last| sequence <= last) {
      return Ok(EnqueueStatus::Stale);
    }
    let command = Command::Set {
      source: source.clone(),
      sequence,
      payload: payload.clone()
    };
    let status = queue.try_replace(command);
    if matches!(status, EnqueueStatus::Queued | EnqueueStatus::Replaced) {
      snapshot.sample_sequence = Some(sequence);
      snapshot.active = Some(ActiveSample {
        source,
        sequence,
        payload
      });
      snapshot.deadline = Some(deadline);
      self.invalidated.store(false, Ordering::Release);
      queue.cancel_clear();
    }
    Ok(status)
  }

  fn clear(&self) {
    self.invalidated.store(true, Ordering::Release);
    if let Ok(mut snapshot) = self.snapshot.try_lock() {
      snapshot.active = None;
    }
  }

  fn command_is_fresh(&self, command: &Command, now: Instant) -> bool {
    if self.invalidated.load(Ordering::Acquire) {
      return false;
    }
    let Ok(snapshot) = self.snapshot.lock() else {
      return false;
    };
    let Some(active) = snapshot.active.as_ref() else {
      return false;
    };
    let Some(deadline) = snapshot.deadline else {
      return false;
    };
    match command {
      Command::Set { source, sequence, .. } => {
        active.source == *source &&
          active.sequence == *sequence &&
          snapshot.source.as_deref() == Some(source.as_str()) &&
          snapshot.heartbeat_sequence == Some(*sequence) &&
          now < deadline
      }
      Command::Clear => false
    }
  }

  fn current_command(&self, now: Instant) -> Option<Command> {
    if self.invalidated.load(Ordering::Acquire) {
      return None;
    }
    let Ok(snapshot) = self.snapshot.lock() else {
      return None;
    };
    let active = snapshot.active.as_ref()?;
    let deadline = snapshot.deadline?;
    if snapshot.source.as_deref() != Some(active.source.as_str()) ||
      snapshot.heartbeat_sequence != Some(active.sequence) ||
      now >= deadline
    {
      return None;
    }
    Some(Command::Set {
      source: active.source.clone(),
      sequence: active.sequence,
      payload: active.payload.clone()
    })
  }

  fn expire(&self, now: Instant) -> bool {
    let Ok(mut snapshot) = self.snapshot.lock() else {
      return false;
    };
    let stale = snapshot.active.as_ref().is_some_and(|active| {
      snapshot.source.as_deref() != Some(active.source.as_str()) ||
        snapshot.heartbeat_sequence != Some(active.sequence) ||
        snapshot.deadline.is_none_or(|deadline| now >= deadline)
    });
    if stale {
      snapshot.active = None;
      self.invalidated.store(true, Ordering::Release);
    }
    stale
  }

  fn wait_duration(&self, now: Instant) -> Option<Duration> {
    let Ok(snapshot) = self.snapshot.lock() else {
      return Some(Duration::from_millis(1));
    };
    let deadline = snapshot.deadline?;
    if snapshot.active.is_none() {
      return None;
    }
    Some(deadline.saturating_duration_since(now))
  }
}

struct Queue {
  slot: Mutex<Option<Command>>,
  wake: Condvar,
  stopped: AtomicBool,
  clear_requested: AtomicBool
}

impl Queue {
  fn new() -> Self {
    Self {
      slot: Mutex::new(None),
      wake: Condvar::new(),
      stopped: AtomicBool::new(false),
      clear_requested: AtomicBool::new(false)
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

  fn take(&self, timeout: Option<Duration>, wake_on_clear: bool) -> Option<Command> {
    let deadline = timeout.map(|duration| Instant::now() + duration);
    let mut slot = self.slot.lock().ok()?;
    loop {
      if slot.is_some() {
        return slot.take();
      }
      if wake_on_clear && self.clear_requested.load(Ordering::Acquire) {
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
          let (next, result) = self.wake.wait_timeout(slot, remaining).ok()?;
          slot = next;
          if result.timed_out() && slot.is_none() {
            return None;
          }
        }
        None => {
          let (next, _) = self.wake.wait_timeout(slot, QUEUE_IDLE_POLL).ok()?;
          slot = next;
        }
      }
    }
  }

  fn notify(&self) {
    self.wake.notify_one();
  }

  fn request_clear(&self) {
    self.clear_requested.store(true, Ordering::Release);
    self.wake.notify_all();
  }

  fn clear_requested(&self) -> bool {
    self.clear_requested.load(Ordering::Acquire)
  }

  fn cancel_clear(&self) {
    self.clear_requested.store(false, Ordering::Release);
  }

  fn acknowledge_clear(&self) {
    self.clear_requested.store(false, Ordering::Release);
  }

  fn stop(&self) -> bool {
    let was_stopped = self.stopped.swap(true, Ordering::AcqRel);
    self.clear_requested.store(true, Ordering::Release);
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
        let _ = send_command(stream, &Command::Clear, &config, nonce);
      }
      return;
    }

    pending = refresh_pending(pending, &lease);
    if queue.clear_requested() {
      pending = Some(Command::Clear);
    }
    if pending.is_none() {
      pending = queue.take(lease.wait_duration(Instant::now()), true);
      if queue.is_stopped() {
        continue;
      }
      if pending.is_none() && lease.expire(Instant::now()) {
        queue.request_clear();
        pending = Some(Command::Clear);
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
            let _ = send_command(&mut *candidate, &Command::Clear, &config, nonce);
            return;
          }
          stream = Some(candidate);
          retry_delay = config.reconnect_initial;
        }
        Err(_error) => {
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
    let command = refresh_pending(pending.take(), &lease).expect("pending command exists");
    nonce = nonce.wrapping_add(1);
    let result = send_command(
      stream.as_deref_mut().expect("connected stream"),
      &command,
      &config,
      nonce
    );
    if result.is_err() {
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
      status.record_ack(sequence);
      if matches!(command, Command::Clear) {
        queue.acknowledge_clear();
      }
      retry_delay = config.reconnect_initial;
    }
  }
}

fn refresh_pending(pending: Option<Command>, lease: &LeaseState) -> Option<Command> {
  let command = pending?;
  let now = Instant::now();
  match command {
    command @ Command::Set { .. } if lease.command_is_fresh(&command, now) => Some(command),
    Command::Set { .. } => lease.current_command(now).or_else(|| {
      lease.expire(now);
      Some(Command::Clear)
    }),
    Command::Clear => lease.current_command(now).or(Some(Command::Clear))
  }
}

fn wait_for_retry(queue: &Queue, pending: &mut Option<Command>, delay: Duration) -> bool {
  if let Some(command) = queue.take(Some(delay), false) {
    *pending = Some(command);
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
