//! Bounded, render-thread-safe admission for the DiscordBridge worker.
//!
//! The producer side of this module is deliberately boring: it owns no
//! runtime and only performs validation, atomics, and `try_send`.  In
//! particular, a full queue never prevents `close` from taking effect.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use andromeda_discord_bridge::bot_core::GameChatEventV1;
use tokio::sync::mpsc;

use super::gateway::GatewayEnvelope;

pub(crate) enum IngressItem {
  Chat(GameChatEventV1),
  Gateway(GatewayEnvelope)
}

impl IngressItem {
  pub(crate) fn bytes(&self) -> usize {
    match self {
      Self::Chat(event) => event
        .source
        .len()
        .saturating_add(event.display_channel.len())
        .saturating_add(event.sender.len())
        .saturating_add(event.text.len()),
      Self::Gateway(message) => message.content.len()
    }
  }
}

/// Limits apply to the combined chat and gateway ingress, rather than to two
/// independently unbounded paths.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IngressConfig {
  pub max_items: usize,
  pub max_bytes: usize
}

impl IngressConfig {
  pub fn new(max_items: usize, max_bytes: usize) -> Option<Self> {
    (max_items != 0 && max_bytes != 0 && max_items <= u32::MAX as usize && max_bytes <= u32::MAX as usize)
      .then_some(Self { max_items, max_bytes })
  }

  pub(crate) fn is_valid(self) -> bool {
    self.max_items != 0 &&
      self.max_bytes != 0 &&
      self.max_items <= u32::MAX as usize &&
      self.max_bytes <= u32::MAX as usize
  }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct IngressCounters {
  pub accepted: u64,
  pub dropped_overflow: u64,
  pub dropped_too_large: u64,
  pub dropped_closed: u64
}

struct Counters {
  accepted: AtomicU64,
  dropped_overflow: AtomicU64,
  dropped_too_large: AtomicU64,
  dropped_closed: AtomicU64
}

impl Counters {
  fn snapshot(&self) -> IngressCounters {
    IngressCounters {
      accepted: self.accepted.load(Ordering::Relaxed),
      dropped_overflow: self.dropped_overflow.load(Ordering::Relaxed),
      dropped_too_large: self.dropped_too_large.load(Ordering::Relaxed),
      dropped_closed: self.dropped_closed.load(Ordering::Relaxed)
    }
  }
}

struct Admission {
  closed: AtomicBool,
  // One CAS-protected word reserves both limits atomically. The high half is
  // the item count and the low half is the total UTF-8 byte count.
  reservation: AtomicU64,
  counters: Counters,
  max_items: usize,
  max_bytes: usize
}

/// Why a producer did not hand ownership to the worker.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IngressResult {
  Accepted,
  Full,
  TooLarge,
  Closed
}

/// The only API intended for a render/game callback.  It is cloneable and
/// contains no host pointer, runtime handle, or blocking operation.
#[derive(Clone)]
pub struct WorkerInput {
  sender: mpsc::Sender<IngressItem>,
  admission: Arc<Admission>
}

impl WorkerInput {
  pub(crate) fn new(sender: mpsc::Sender<IngressItem>, config: IngressConfig) -> Self {
    Self {
      sender,
      admission: Arc::new(Admission {
        closed: AtomicBool::new(false),
        reservation: AtomicU64::new(0),
        counters: Counters {
          accepted: AtomicU64::new(0),
          dropped_overflow: AtomicU64::new(0),
          dropped_too_large: AtomicU64::new(0),
          dropped_closed: AtomicU64::new(0)
        },
        max_items: config.max_items,
        max_bytes: config.max_bytes
      })
    }
  }

  pub fn try_send_chat(&self, event: GameChatEventV1) -> IngressResult {
    self.try_send(IngressItem::Chat(event))
  }

  pub fn try_send_gateway(&self, message: GatewayEnvelope) -> IngressResult {
    self.try_send(IngressItem::Gateway(message))
  }

  fn try_send(&self, item: IngressItem) -> IngressResult {
    if self.admission.closed.load(Ordering::Acquire) {
      self.admission.counters.dropped_closed.fetch_add(1, Ordering::Relaxed);
      return IngressResult::Closed;
    }
    let bytes = item.bytes();
    if bytes > self.admission.max_bytes {
      self
        .admission
        .counters
        .dropped_too_large
        .fetch_add(1, Ordering::Relaxed);
      return IngressResult::TooLarge;
    }

    // Reserve both limits before touching the channel.  A failed try_send
    // refunds them, so the counters describe ownership rather than attempts.
    if !self.reserve(bytes) {
      self.admission.counters.dropped_overflow.fetch_add(1, Ordering::Relaxed);
      return IngressResult::Full;
    }
    if self.admission.closed.load(Ordering::Acquire) {
      self.release_delta(bytes);
      self.admission.counters.dropped_closed.fetch_add(1, Ordering::Relaxed);
      return IngressResult::Closed;
    }
    match self.sender.try_send(item) {
      Ok(()) => {
        self.admission.counters.accepted.fetch_add(1, Ordering::Relaxed);
        IngressResult::Accepted
      }
      Err(tokio::sync::mpsc::error::TrySendError::Full(_)) => {
        self.release_delta(bytes);
        self.admission.counters.dropped_overflow.fetch_add(1, Ordering::Relaxed);
        IngressResult::Full
      }
      Err(tokio::sync::mpsc::error::TrySendError::Closed(_)) => {
        self.release_delta(bytes);
        self.admission.closed.store(true, Ordering::Release);
        self.admission.counters.dropped_closed.fetch_add(1, Ordering::Relaxed);
        IngressResult::Closed
      }
    }
  }

  fn reserve(&self, bytes: usize) -> bool {
    let Ok(bytes) = u32::try_from(bytes) else {
      return false;
    };
    let max_items = self.admission.max_items as u64;
    let max_bytes = self.admission.max_bytes as u64;
    let mut current = self.admission.reservation.load(Ordering::Acquire);
    loop {
      let items = current >> 32;
      let used_bytes = current & u32::MAX as u64;
      if items >= max_items || used_bytes > max_bytes.saturating_sub(bytes as u64) {
        return false;
      }
      let next = ((items + 1) << 32) | (used_bytes + bytes as u64);
      match self
        .admission
        .reservation
        .compare_exchange_weak(current, next, Ordering::AcqRel, Ordering::Acquire)
      {
        Ok(_) => return true,
        Err(observed) => current = observed
      }
    }
  }

  /// Close admission without waiting for, or draining, the worker.
  pub fn close(&self) {
    self.admission.closed.store(true, Ordering::Release);
  }

  pub fn is_closed(&self) -> bool {
    self.admission.closed.load(Ordering::Acquire)
  }

  pub fn counters(&self) -> IngressCounters {
    self.admission.counters.snapshot()
  }

  pub(crate) fn release(&self, bytes: usize) {
    self.release_delta(bytes);
  }

  fn release_delta(&self, bytes: usize) {
    let bytes = u32::try_from(bytes).unwrap_or(u32::MAX) as u64;
    let mut current = self.admission.reservation.load(Ordering::Acquire);
    loop {
      let items = current >> 32;
      let used_bytes = current & u32::MAX as u64;
      let next = items.saturating_sub(1) << 32 | used_bytes.saturating_sub(bytes);
      match self
        .admission
        .reservation
        .compare_exchange_weak(current, next, Ordering::AcqRel, Ordering::Acquire)
      {
        Ok(_) => return,
        Err(observed) => current = observed
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn combined_count_and_utf8_byte_caps_are_hard_and_close_wins() {
    let (sender, _receiver) = mpsc::channel(2);
    let input = WorkerInput::new(sender, IngressConfig::new(2, 32).expect("bounded limits"));
    assert_eq!(
      input.try_send_chat(GameChatEventV1::new("s", "一般", "Élodie", "a")),
      IngressResult::Accepted
    );
    assert_eq!(
      input.try_send_chat(GameChatEventV1::new("s", "一般", "Élodie", "b")),
      IngressResult::Accepted
    );
    assert_eq!(
      input.try_send_chat(GameChatEventV1::new("s", "一般", "Élodie", "c")),
      IngressResult::Full
    );
    assert_eq!(
      input.try_send_chat(GameChatEventV1::new(
        "s",
        "一般",
        "Élodie",
        "1234567890123456789012345678901234567890"
      )),
      IngressResult::TooLarge
    );
    input.close();
    assert_eq!(
      input.try_send_chat(GameChatEventV1::new("s", "一般", "Élodie", "c")),
      IngressResult::Closed
    );
    assert_eq!(input.counters().dropped_overflow, 1);
    assert_eq!(input.counters().dropped_too_large, 1);
    assert_eq!(input.counters().dropped_closed, 1);
  }
}
