//! Offline, game-neutral outbound relay core.
//!
//! This crate intentionally has no Andromeda host, game, ABI, or HTTP
//! dependency. A caller owns the scheduling/threading decision and supplies a
//! [`WebhookTransport`] when it explicitly drains the FIFO.

pub mod bot_core;

use std::collections::VecDeque;
use std::fmt;

use serde::Serialize;

/// A preconfigured destination. The endpoint is retained for a future
/// transport, but is never serialized as part of a webhook payload.
#[derive(Clone, Eq, PartialEq)]
pub struct WebhookDestination {
  label: String,
  endpoint: String
}

impl WebhookDestination {
  /// Creates a destination from a stable label and preconfigured endpoint.
  pub fn new(label: impl Into<String>, endpoint: impl Into<String>) -> Result<Self, ConfigError> {
    let label = label.into();
    let endpoint = endpoint.into();
    if label.trim().is_empty() {
      return Err(ConfigError::EmptyDestinationLabel);
    }
    if endpoint.trim().is_empty() {
      return Err(ConfigError::EmptyDestinationEndpoint);
    }
    Ok(Self { label, endpoint })
  }

  /// Returns the non-secret destination label.
  pub fn label(&self) -> &str {
    &self.label
  }

  /// Returns the configured endpoint for a transport implementation.
  ///
  /// The relay never logs or serializes this value. Callers should treat it
  /// as a credential-bearing secret when webhook tokens are embedded in it.
  pub fn endpoint(&self) -> &str {
    &self.endpoint
  }
}

impl fmt::Debug for WebhookDestination {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("WebhookDestination")
      .field("label", &self.label)
      .field("endpoint", &"<redacted>")
      .finish()
  }
}

/// Owned local input accepted by the relay.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RelayMessage {
  content: String
}

impl RelayMessage {
  pub fn new(content: impl Into<String>) -> Self {
    Self {
      content: content.into()
    }
  }

  pub fn content(&self) -> &str {
    &self.content
  }
}

/// Configuration for a bounded relay queue.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RelayConfig {
  pub max_message_bytes: usize,
  pub queue_capacity: usize,
  pub destinations: Vec<WebhookDestination>
}

impl RelayConfig {
  pub fn new(
    max_message_bytes: usize,
    queue_capacity: usize,
    destinations: Vec<WebhookDestination>
  ) -> Result<Self, ConfigError> {
    if max_message_bytes == 0 {
      return Err(ConfigError::ZeroMaxMessageBytes);
    }
    if queue_capacity == 0 {
      return Err(ConfigError::ZeroQueueCapacity);
    }
    if destinations.is_empty() {
      return Err(ConfigError::NoDestinations);
    }
    Ok(Self {
      max_message_bytes,
      queue_capacity,
      destinations
    })
  }
}

/// Configuration validation failures.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConfigError {
  ZeroMaxMessageBytes,
  ZeroQueueCapacity,
  NoDestinations,
  EmptyDestinationLabel,
  EmptyDestinationEndpoint
}

impl fmt::Display for ConfigError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    let message = match self {
      Self::ZeroMaxMessageBytes => "max_message_bytes must be greater than zero",
      Self::ZeroQueueCapacity => "queue_capacity must be greater than zero",
      Self::NoDestinations => "at least one webhook destination is required",
      Self::EmptyDestinationLabel => "webhook destination label must not be empty",
      Self::EmptyDestinationEndpoint => "webhook destination endpoint must not be empty"
    };
    formatter.write_str(message)
  }
}

impl std::error::Error for ConfigError {}

/// An enqueue outcome, including the reason an input was not retained.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EnqueueResult {
  Accepted,
  Filtered,
  DroppedOverflow,
  Closed
}

/// Counters owned by a relay instance.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RelayCounters {
  pub accepted: u64,
  pub sent: u64,
  pub dropped: u64,
  pub filtered: u64,
  pub transport_failures: u64
}

/// Per-drain accounting. One message can produce multiple successful sends
/// when more than one destination is configured.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DrainReport {
  pub attempted_messages: u64,
  pub delivered_messages: u64,
  pub successful_sends: u64,
  pub transport_failures: u64,
  pub queue_remaining: usize
}

/// A transport supplied by the caller. Implementations may perform I/O, but
/// this crate itself does not provide or invoke an HTTP client or background
/// callback thread.
pub trait WebhookTransport {
  fn send(&mut self, destination: &WebhookDestination, payload: &[u8]) -> Result<(), TransportError>;
}

/// Transport failure reported by a [`WebhookTransport`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TransportError {
  message: String
}

impl TransportError {
  pub fn new(message: impl Into<String>) -> Self {
    Self {
      message: message.into()
    }
  }
}

impl fmt::Display for TransportError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter.write_str(&self.message)
  }
}

impl std::error::Error for TransportError {}

/// JSON payload sent to a webhook. `allowed_mentions.parse` is deliberately
/// empty so user-provided content cannot trigger Discord mentions.
#[derive(Serialize)]
struct WebhookPayload<'a> {
  content: &'a str,
  allowed_mentions: AllowedMentions
}

#[derive(Serialize)]
struct AllowedMentions {
  parse: &'static [&'static str]
}

/// Serializes one message without including any destination or credential.
pub fn serialize_webhook_payload(content: &str) -> Result<Vec<u8>, serde_json::Error> {
  serde_json::to_vec(&WebhookPayload {
    content,
    allowed_mentions: AllowedMentions { parse: &[] }
  })
}

/// Bounded FIFO relay. It performs no work until [`Self::drain`] is called.
pub struct Relay {
  config: RelayConfig,
  queue: VecDeque<RelayMessage>,
  counters: RelayCounters,
  closed: bool
}

impl Relay {
  pub fn new(config: RelayConfig) -> Self {
    Self {
      queue: VecDeque::with_capacity(config.queue_capacity),
      config,
      counters: RelayCounters::default(),
      closed: false
    }
  }

  pub fn enqueue(&mut self, message: RelayMessage) -> EnqueueResult {
    if self.closed {
      return EnqueueResult::Closed;
    }
    if message.content().is_empty() || message.content().len() > self.config.max_message_bytes {
      self.counters.filtered += 1;
      return EnqueueResult::Filtered;
    }
    if self.queue.len() >= self.config.queue_capacity {
      self.counters.dropped += 1;
      return EnqueueResult::DroppedOverflow;
    }
    self.queue.push_back(message);
    self.counters.accepted += 1;
    EnqueueResult::Accepted
  }

  pub fn counters(&self) -> RelayCounters {
    self.counters
  }

  pub fn queued(&self) -> usize {
    self.queue.len()
  }

  pub fn is_closed(&self) -> bool {
    self.closed
  }

  /// Prevents all future sends. Queued messages remain observable through
  /// `queued` until [`Self::shutdown`] is used.
  pub fn close(&mut self) {
    self.closed = true;
  }

  /// Prevents sends and discards queued messages as dropped input.
  pub fn shutdown(&mut self) {
    self.closed = true;
    self.counters.dropped += self.queue.len() as u64;
    self.queue.clear();
  }

  /// Drains in FIFO order and isolates failures per destination and message.
  /// A closed relay performs no transport calls.
  pub fn drain<T: WebhookTransport>(&mut self, transport: &mut T) -> DrainReport {
    if self.closed {
      return DrainReport {
        queue_remaining: self.queue.len(),
        ..DrainReport::default()
      };
    }

    let mut report = DrainReport::default();
    while let Some(message) = self.queue.pop_front() {
      report.attempted_messages += 1;
      let payload = match serialize_webhook_payload(message.content()) {
        Ok(payload) => payload,
        Err(_) => {
          self.counters.transport_failures += self.config.destinations.len() as u64;
          report.transport_failures += self.config.destinations.len() as u64;
          continue;
        }
      };
      let mut delivered = false;
      for destination in &self.config.destinations {
        match transport.send(destination, &payload) {
          Ok(()) => {
            delivered = true;
            self.counters.sent += 1;
            report.successful_sends += 1;
          }
          Err(_) => {
            self.counters.transport_failures += 1;
            report.transport_failures += 1;
          }
        }
      }
      if delivered {
        report.delivered_messages += 1;
      }
    }
    report.queue_remaining = self.queue.len();
    report
  }
}

/// In-memory transport useful for offline fixtures and integration tests.
/// It records only destination labels and payload bytes, never endpoint URLs.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RecordingTransport {
  requests: Vec<RecordedRequest>
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecordedRequest {
  pub destination_label: String,
  pub payload: Vec<u8>
}

impl RecordingTransport {
  pub fn requests(&self) -> &[RecordedRequest] {
    &self.requests
  }
}

impl WebhookTransport for RecordingTransport {
  fn send(&mut self, destination: &WebhookDestination, payload: &[u8]) -> Result<(), TransportError> {
    self.requests.push(RecordedRequest {
      destination_label: destination.label().to_owned(),
      payload: payload.to_owned()
    });
    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use serde_json::Value;

  fn destination(label: &str) -> WebhookDestination {
    WebhookDestination::new(label, format!("https://discord.invalid/{label}/secret-token")).unwrap()
  }

  fn relay(capacity: usize, max_bytes: usize) -> Relay {
    Relay::new(RelayConfig::new(max_bytes, capacity, vec![destination("primary")]).unwrap())
  }

  #[test]
  fn two_messages_preserve_fifo_order() {
    let mut relay = relay(4, 100);
    assert_eq!(relay.enqueue(RelayMessage::new("first")), EnqueueResult::Accepted);
    assert_eq!(relay.enqueue(RelayMessage::new("second")), EnqueueResult::Accepted);
    let mut transport = RecordingTransport::default();

    let report = relay.drain(&mut transport);
    let contents: Vec<String> = transport
      .requests()
      .iter()
      .map(|request| {
        serde_json::from_slice::<Value>(&request.payload).unwrap()["content"]
          .as_str()
          .unwrap()
          .to_owned()
      })
      .collect();

    assert_eq!(contents, vec!["first", "second"]);
    assert_eq!(report.delivered_messages, 2);
    assert_eq!(report.successful_sends, 2);
  }

  #[test]
  fn overflow_is_dropped_and_counted() {
    let mut relay = relay(1, 100);
    assert_eq!(relay.enqueue(RelayMessage::new("kept")), EnqueueResult::Accepted);
    assert_eq!(
      relay.enqueue(RelayMessage::new("overflow")),
      EnqueueResult::DroppedOverflow
    );
    assert_eq!(relay.counters().dropped, 1);
    assert_eq!(relay.queued(), 1);
  }

  #[test]
  fn utf8_length_is_counted_in_bytes() {
    let mut relay = relay(2, "éé".len());
    assert_eq!(relay.enqueue(RelayMessage::new("éé")), EnqueueResult::Accepted);
    assert_eq!(relay.enqueue(RelayMessage::new("ééé")), EnqueueResult::Filtered);
    assert_eq!(relay.counters().filtered, 1);
  }

  #[test]
  fn payload_has_safe_mentions_and_no_credentials() {
    let destination = destination("private");
    let secret = destination.endpoint().to_owned();
    let payload = serialize_webhook_payload("hello @everyone").unwrap();
    let payload_text = String::from_utf8(payload.clone()).unwrap();
    let debug_text = format!("{destination:?}");
    let value: Value = serde_json::from_slice(&payload).unwrap();

    assert!(!payload_text.contains(&secret));
    assert!(!debug_text.contains(&secret));
    assert_eq!(value["content"], "hello @everyone");
    assert_eq!(value["allowed_mentions"]["parse"], Value::Array(Vec::new()));
  }

  struct IsolatingTransport {
    requests: Vec<String>
  }

  impl WebhookTransport for IsolatingTransport {
    fn send(&mut self, destination: &WebhookDestination, _payload: &[u8]) -> Result<(), TransportError> {
      self.requests.push(destination.label().to_owned());
      if destination.label() == "bad" {
        Err(TransportError::new("fixture failure"))
      } else {
        Ok(())
      }
    }
  }

  #[test]
  fn transport_failure_isolated_and_no_network_is_used() {
    let config = RelayConfig::new(100, 4, vec![destination("bad"), destination("good")]).unwrap();
    let mut relay = Relay::new(config);
    relay.enqueue(RelayMessage::new("one"));
    relay.enqueue(RelayMessage::new("two"));
    let mut transport = IsolatingTransport { requests: Vec::new() };

    let report = relay.drain(&mut transport);
    assert_eq!(transport.requests, vec!["bad", "good", "bad", "good"]);
    assert_eq!(report.transport_failures, 2);
    assert_eq!(report.successful_sends, 2);
    assert_eq!(relay.counters().transport_failures, 2);
  }

  #[test]
  fn close_prevents_all_sends() {
    let mut relay = relay(2, 100);
    relay.enqueue(RelayMessage::new("not sent"));
    relay.close();
    let mut transport = RecordingTransport::default();

    let report = relay.drain(&mut transport);
    assert_eq!(report.attempted_messages, 0);
    assert!(transport.requests().is_empty());
    assert_eq!(relay.queued(), 1);
  }

  #[test]
  fn shutdown_prevents_sends_and_drops_pending_messages() {
    let mut relay = relay(2, 100);
    relay.enqueue(RelayMessage::new("not sent"));
    relay.shutdown();
    let mut transport = RecordingTransport::default();

    let report = relay.drain(&mut transport);
    assert_eq!(report.attempted_messages, 0);
    assert!(transport.requests().is_empty());
    assert_eq!(relay.queued(), 0);
    assert_eq!(relay.counters().dropped, 1);
  }
}
