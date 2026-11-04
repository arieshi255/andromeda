use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};

use super::EnqueueStatus;

/// The phase most recently observed by the transport worker.
///
/// This deliberately contains only bounded, non-sensitive classifications.
/// In particular, it does not expose the IPC endpoint, application ID,
/// activity contents, or operating-system error text.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TransportStage {
  /// The worker is attempting to establish an IPC connection.
  Connecting,
  /// The Discord READY handshake has completed.
  Ready,
  /// A command response was acknowledged by Discord.
  CommandAck,
  /// A reconnect attempt failed at the indicated stage.
  ReconnectFailure { stage: TransportFailureStage },
  /// The worker has exited and will not reconnect.
  Stopped
}

/// The bounded reason for a failed reconnect attempt.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TransportFailureStage {
  Connect,
  Handshake,
  Send
}

/// A non-blocking, thread-safe view of transport progress.
///
/// The enqueue fields preserve the existing [`super::DiscordIpc::heartbeat`]
/// and [`super::DiscordIpc::publish`] result semantics while making the last
/// result observable without waiting on IPC or a queue lock.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TransportSnapshot {
  pub stage: TransportStage,
  pub last_ack_sequence: Option<u64>,
  pub ack_count: u64,
  pub lease_expiry_count: u64,
  pub clear_ack_count: u64,
  pub last_heartbeat: Option<EnqueueStatus>,
  pub last_publish: Option<EnqueueStatus>
}

const STATUS_STAGE_CONNECTING: u8 = 0;
const STATUS_STAGE_READY: u8 = 1;
const STATUS_STAGE_ACK: u8 = 2;
const STATUS_STAGE_FAILURE: u8 = 3;
const STATUS_STAGE_STOPPED: u8 = 4;
const STATUS_FAILURE_CONNECT: u8 = 1;
const STATUS_FAILURE_HANDSHAKE: u8 = 2;
const STATUS_FAILURE_SEND: u8 = 3;
const STATUS_ENQUEUE_NONE: u8 = 0;

pub(super) struct TransportStatus {
  stage: AtomicU8,
  failure: AtomicU8,
  ack_sequence: AtomicU64,
  ack_sequence_present: AtomicBool,
  ack_count: AtomicU64,
  lease_expiry_count: AtomicU64,
  clear_ack_count: AtomicU64,
  heartbeat: AtomicU8,
  publish: AtomicU8,
  retain: AtomicU8
}

impl TransportStatus {
  pub(super) fn new() -> Self {
    Self {
      stage: AtomicU8::new(STATUS_STAGE_CONNECTING),
      failure: AtomicU8::new(STATUS_FAILURE_CONNECT),
      ack_sequence: AtomicU64::new(0),
      ack_sequence_present: AtomicBool::new(false),
      ack_count: AtomicU64::new(0),
      lease_expiry_count: AtomicU64::new(0),
      clear_ack_count: AtomicU64::new(0),
      heartbeat: AtomicU8::new(STATUS_ENQUEUE_NONE),
      publish: AtomicU8::new(STATUS_ENQUEUE_NONE),
      retain: AtomicU8::new(STATUS_ENQUEUE_NONE)
    }
  }

  pub(super) fn set_stage(&self, stage: TransportStage) {
    match stage {
      TransportStage::Connecting => self.stage.store(STATUS_STAGE_CONNECTING, Ordering::Release),
      TransportStage::Ready => self.stage.store(STATUS_STAGE_READY, Ordering::Release),
      TransportStage::CommandAck => self.stage.store(STATUS_STAGE_ACK, Ordering::Release),
      TransportStage::ReconnectFailure { stage } => {
        self.failure.store(failure_code(stage), Ordering::Release);
        self.stage.store(STATUS_STAGE_FAILURE, Ordering::Release);
      }
      TransportStage::Stopped => self.stage.store(STATUS_STAGE_STOPPED, Ordering::Release)
    }
  }

  pub(super) fn record_ack(&self, sequence: Option<u64>) {
    if let Some(sequence) = sequence {
      self.ack_sequence.store(sequence, Ordering::Release);
      self.ack_sequence_present.store(true, Ordering::Release);
    }
    self.ack_count.fetch_add(1, Ordering::AcqRel);
    self.set_stage(TransportStage::CommandAck);
  }

  pub(super) fn record_lease_expiry(&self) {
    self.lease_expiry_count.fetch_add(1, Ordering::AcqRel);
  }

  pub(super) fn record_clear_ack(&self) {
    self.clear_ack_count.fetch_add(1, Ordering::AcqRel);
  }

  pub(super) fn record_heartbeat(&self, status: EnqueueStatus) {
    self.heartbeat.store(enqueue_code(status), Ordering::Release);
  }

  pub(super) fn record_publish(&self, status: EnqueueStatus) {
    self.publish.store(enqueue_code(status), Ordering::Release);
  }

  pub(super) fn record_retain(&self, status: EnqueueStatus) {
    self.retain.store(enqueue_code(status), Ordering::Release);
  }

  pub(super) fn snapshot(&self) -> TransportSnapshot {
    let stage = match self.stage.load(Ordering::Acquire) {
      STATUS_STAGE_READY => TransportStage::Ready,
      STATUS_STAGE_ACK => TransportStage::CommandAck,
      STATUS_STAGE_FAILURE => TransportStage::ReconnectFailure {
        stage: failure_stage(self.failure.load(Ordering::Acquire))
      },
      STATUS_STAGE_STOPPED => TransportStage::Stopped,
      _ => TransportStage::Connecting
    };
    TransportSnapshot {
      stage,
      last_ack_sequence: self
        .ack_sequence_present
        .load(Ordering::Acquire)
        .then(|| self.ack_sequence.load(Ordering::Acquire)),
      ack_count: self.ack_count.load(Ordering::Acquire),
      lease_expiry_count: self.lease_expiry_count.load(Ordering::Acquire),
      clear_ack_count: self.clear_ack_count.load(Ordering::Acquire),
      last_heartbeat: decode_enqueue(self.heartbeat.load(Ordering::Acquire)),
      last_publish: decode_enqueue(self.publish.load(Ordering::Acquire))
    }
  }
}

fn failure_code(stage: TransportFailureStage) -> u8 {
  match stage {
    TransportFailureStage::Connect => STATUS_FAILURE_CONNECT,
    TransportFailureStage::Handshake => STATUS_FAILURE_HANDSHAKE,
    TransportFailureStage::Send => STATUS_FAILURE_SEND
  }
}

fn failure_stage(code: u8) -> TransportFailureStage {
  match code {
    STATUS_FAILURE_HANDSHAKE => TransportFailureStage::Handshake,
    STATUS_FAILURE_SEND => TransportFailureStage::Send,
    _ => TransportFailureStage::Connect
  }
}

fn enqueue_code(status: EnqueueStatus) -> u8 {
  match status {
    EnqueueStatus::Queued => 1,
    EnqueueStatus::Replaced => 2,
    EnqueueStatus::Busy => 3,
    EnqueueStatus::Stale => 4,
    EnqueueStatus::Stopped => 5
  }
}

fn decode_enqueue(code: u8) -> Option<EnqueueStatus> {
  Some(match code {
    1 => EnqueueStatus::Queued,
    2 => EnqueueStatus::Replaced,
    3 => EnqueueStatus::Busy,
    4 => EnqueueStatus::Stale,
    5 => EnqueueStatus::Stopped,
    _ => return None
  })
}

pub(super) struct AliveGuard {
  pub(super) alive: Arc<AtomicBool>,
  pub(super) status: Arc<TransportStatus>
}

impl Drop for AliveGuard {
  fn drop(&mut self) {
    self.status.set_stage(TransportStage::Stopped);
    self.alive.store(false, Ordering::Release);
  }
}
