//! The sole owner of bot policy effects and asynchronous transport work.

use std::collections::{HashSet, VecDeque};
use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use andromeda_discord_bridge::bot_core::{
  BotConfig, Clock, CommandOutcome, CommandProcessor, GameChatEventV1, format_game_chat
};
use tokio::sync::{mpsc, watch};

use super::gateway::GatewayEnvelope;
use super::http::{DeliveryOutcome, HttpSender, OutboundDestination, OutboundMessage, send_with_explicit_fallback};
use super::ingress::{IngressConfig, IngressCounters, IngressItem};

const MAX_COMMAND_DEDUP: usize = 1024;
const MAX_RATE_LIMIT_RETRIES: u8 = 2;
const MAX_RATE_LIMIT_DELAY: Duration = Duration::from_secs(5);

static WORKER_LEASE: AtomicBool = AtomicBool::new(false);

struct WorkerLease;

impl Drop for WorkerLease {
  fn drop(&mut self) {
    WORKER_LEASE.store(false, Ordering::Release);
  }
}

pub use super::ingress::{IngressResult, WorkerInput};

/// Destination labels are opaque config values. Only this explicit typed map
/// can turn one into a Discord destination; display channel names never do.
#[derive(Clone, Default)]
pub struct DestinationRoutes {
  primary: std::collections::BTreeMap<String, OutboundDestination>,
  fallback: std::collections::BTreeMap<String, OutboundDestination>
}

impl DestinationRoutes {
  pub fn new() -> Self {
    Self::default()
  }

  pub fn primary(mut self, label: impl Into<String>, destination: OutboundDestination) -> Self {
    self.primary.insert(label.into(), destination);
    self
  }

  pub fn fallback(mut self, label: impl Into<String>, destination: OutboundDestination) -> Self {
    self.fallback.insert(label.into(), destination);
    self
  }

  fn primary_for(&self, label: &str) -> Option<&OutboundDestination> {
    self.primary.get(label)
  }

  fn fallback_for(&self, label: &str) -> Option<&OutboundDestination> {
    self.fallback.get(label)
  }
}

/// Persistence is injected so the worker never knows where credentials or
/// config live. Implementations must provide atomic, ACL-protected writes.
pub trait ConfigStorage: Send + Sync + 'static {
  fn persist(&self, config: &BotConfig) -> bool;
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct WorkerCounters {
  pub commands_seen: u64,
  pub commands_duplicate: u64,
  pub commands_denied: u64,
  pub commands_mutated: u64,
  pub persistence_failures: u64,
  pub chat_formatted: u64,
  pub chat_unrouted: u64,
  pub deliveries_succeeded: u64,
  pub deliveries_rejected: u64,
  pub deliveries_ambiguous: u64,
  pub deliveries_rate_limited: u64,
  pub cancelled: u64
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WorkerStartError {
  InvalidIngressConfig,
  DisabledConfig,
  AlreadyStarted,
  RuntimeUnavailable
}

impl fmt::Display for WorkerStartError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter.write_str(match self {
      Self::InvalidIngressConfig => "invalid worker ingress limits",
      Self::DisabledConfig => "worker requires explicitly enabled local config",
      Self::AlreadyStarted => "worker already started",
      Self::RuntimeUnavailable => "worker runtime unavailable"
    })
  }
}

impl std::error::Error for WorkerStartError {}

/// Explicit worker handle. `stop` signals cancellation and closes admission;
/// it intentionally never joins the worker thread.
pub struct WorkerController {
  input: WorkerInput,
  cancel: watch::Sender<bool>,
  started: Arc<Mutex<bool>>,
  counters: Arc<Mutex<WorkerCounters>>
}

impl WorkerController {
  pub fn start<S>(
    config: BotConfig,
    routes: DestinationRoutes,
    sender: Arc<S>,
    storage: Arc<dyn ConfigStorage>,
    ingress: IngressConfig
  ) -> Result<Self, WorkerStartError>
  where
    S: HttpSender + 'static
  {
    if !ingress.is_valid() {
      return Err(WorkerStartError::InvalidIngressConfig);
    }
    if !config.enabled {
      return Err(WorkerStartError::DisabledConfig);
    }
    // Fresh activation is permitted only after the previous detached worker
    // has completed and released this lease. Stop/drop never release it.
    if WORKER_LEASE
      .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
      .is_err()
    {
      return Err(WorkerStartError::AlreadyStarted);
    }
    let (input_sender, receiver) = mpsc::channel(ingress.max_items);
    let input = WorkerInput::new(input_sender, ingress);
    let worker_input = input.clone();
    let (cancel, cancel_receiver) = watch::channel(false);
    let counters = Arc::new(Mutex::new(WorkerCounters::default()));
    let worker_counters = Arc::clone(&counters);
    let started = Arc::new(Mutex::new(true));
    let worker_started = Arc::clone(&started);

    let builder = thread::Builder::new().name("andromeda-discordbridge-bot".to_owned());
    let spawned = builder.spawn(move || {
      let _lease = WorkerLease;
      let runtime = tokio::runtime::Builder::new_current_thread().enable_time().build();
      let Ok(runtime) = runtime else {
        drop(_lease);
        if let Ok(mut value) = worker_started.lock() {
          *value = false;
        }
        return;
      };
      let mut worker = Worker::new(
        config,
        routes,
        sender,
        storage,
        worker_input,
        receiver,
        worker_counters,
        cancel_receiver
      );
      runtime.block_on(worker.run());
      drop(_lease);
      if let Ok(mut value) = worker_started.lock() {
        *value = false;
      }
    });
    if spawned.is_err() {
      WORKER_LEASE.store(false, Ordering::Release);
      input.close();
      return Err(WorkerStartError::RuntimeUnavailable);
    }
    // The handle is deliberately dropped: stopping a plugin callback must
    // not wait for a network future or a runtime thread.
    drop(spawned);
    Ok(Self {
      input,
      cancel,
      started,
      counters
    })
  }

  pub fn input(&self) -> WorkerInput {
    self.input.clone()
  }

  pub fn stop(&self) {
    self.input.close();
    let _ = self.cancel.send(true);
  }

  pub fn is_running(&self) -> bool {
    self.started.lock().map(|value| *value).unwrap_or(false)
  }

  pub fn ingress_counters(&self) -> IngressCounters {
    self.input.counters()
  }

  pub fn counters(&self) -> WorkerCounters {
    self.counters.lock().map(|value| *value).unwrap_or_default()
  }
}

impl Drop for WorkerController {
  fn drop(&mut self) {
    self.stop();
  }
}

struct Worker<S: HttpSender> {
  config: BotConfig,
  routes: DestinationRoutes,
  sender: Arc<S>,
  storage: Arc<dyn ConfigStorage>,
  input: WorkerInput,
  receiver: mpsc::Receiver<IngressItem>,
  counters: Arc<Mutex<WorkerCounters>>,
  cancel: watch::Receiver<bool>,
  seen_commands: HashSet<u64>,
  command_order: VecDeque<u64>
}

impl<S: HttpSender> Worker<S> {
  fn new(
    config: BotConfig,
    routes: DestinationRoutes,
    sender: Arc<S>,
    storage: Arc<dyn ConfigStorage>,
    input: WorkerInput,
    receiver: mpsc::Receiver<IngressItem>,
    counters: Arc<Mutex<WorkerCounters>>,
    cancel: watch::Receiver<bool>
  ) -> Self {
    Self {
      config,
      routes,
      sender,
      storage,
      input,
      receiver,
      counters,
      cancel,
      seen_commands: HashSet::with_capacity(MAX_COMMAND_DEDUP),
      command_order: VecDeque::with_capacity(MAX_COMMAND_DEDUP)
    }
  }

  async fn run(&mut self) {
    loop {
      tokio::select! {
        changed = self.cancel.changed() => {
          if changed.is_err() || *self.cancel.borrow() {
            self.bump(|c| c.cancelled = c.cancelled.saturating_add(1));
            self.discard_pending();
            return;
          }
        }
        item = self.receiver.recv() => {
          let Some(item) = item else { return; };
          let bytes = item.bytes();
          self.input.release(bytes);
          if self.is_cancelled() {
            self.bump(|c| c.cancelled = c.cancelled.saturating_add(1));
            self.discard_pending();
            return;
          }
          self.process(item).await;
        }
      }
    }
  }

  fn is_cancelled(&self) -> bool {
    *self.cancel.borrow()
  }

  fn discard_pending(&mut self) {
    while let Ok(item) = self.receiver.try_recv() {
      self.input.release(item.bytes());
    }
  }

  async fn process(&mut self, item: IngressItem) {
    match item {
      IngressItem::Gateway(message) => self.process_command(message).await,
      IngressItem::Chat(event) => self.process_chat(event).await
    }
  }

  async fn process_command(&mut self, envelope: GatewayEnvelope) {
    if envelope.message_id == 0 || self.seen_commands.contains(&envelope.message_id) {
      self.bump(|c| c.commands_duplicate = c.commands_duplicate.saturating_add(1));
      return;
    }
    self.seen_commands.insert(envelope.message_id);
    self.command_order.push_back(envelope.message_id);
    if self.command_order.len() > MAX_COMMAND_DEDUP {
      if let Some(old) = self.command_order.pop_front() {
        self.seen_commands.remove(&old);
      }
    }
    self.bump(|c| c.commands_seen = c.commands_seen.saturating_add(1));

    let Ok(mut message) = andromeda_discord_bridge::bot_core::AuthenticatedMessage::new(
      envelope.author_id,
      envelope.channel_id,
      envelope.guild_id,
      envelope.content
    ) else {
      self.bump(|c| c.commands_denied = c.commands_denied.saturating_add(1));
      return;
    };
    message.is_bot = envelope.is_bot;
    message.is_self = envelope.is_self;
    message.is_webhook = envelope.is_webhook;

    let before = self.config.clone();
    let mut processor = CommandProcessor::new(before.clone());
    let outcome = processor.process(&message);
    if outcome.is_denied() {
      self.bump(|c| c.commands_denied = c.commands_denied.saturating_add(1));
      return;
    }
    if let CommandOutcome::Mutation { changed: true, .. } = outcome {
      let next = processor.config().clone();
      // No effect is allowed before durable config acceptance. A failed write
      // restores the exact previous value and produces no transport request.
      if !self.storage.persist(&next) {
        self.bump(|c| c.persistence_failures = c.persistence_failures.saturating_add(1));
        return;
      }
      self.config = next;
      self.bump(|c| c.commands_mutated = c.commands_mutated.saturating_add(1));
    }
  }

  async fn process_chat(&mut self, event: GameChatEventV1) {
    let Ok(Some(formatted)) = format_game_chat(&self.config, event) else {
      return;
    };
    self.bump(|c| c.chat_formatted = c.chat_formatted.saturating_add(1));
    let Some(primary_destination) = self.routes.primary_for(&formatted.destination_label) else {
      self.bump(|c| c.chat_unrouted = c.chat_unrouted.saturating_add(1));
      return;
    };
    let mut primary = OutboundMessage::new(primary_destination.clone(), formatted.content.clone());
    if let Some(avatar) = formatted.avatar.as_ref() {
      primary = primary.with_avatar_url(avatar.as_str());
    }
    let fallback = self
      .routes
      .fallback_for(&formatted.destination_label)
      .map(|destination| {
        let mut message = OutboundMessage::new(destination.clone(), formatted.content.clone());
        if let Some(avatar) = formatted.avatar.as_ref() {
          message = message.with_avatar_url(avatar.as_str());
        }
        message
      });
    let outcome = self.send_with_backoff(&primary, fallback.as_ref()).await;
    match outcome {
      DeliveryOutcome::Succeeded => self.bump(|c| c.deliveries_succeeded = c.deliveries_succeeded.saturating_add(1)),
      DeliveryOutcome::DefinitivelyRejected => {
        self.bump(|c| c.deliveries_rejected = c.deliveries_rejected.saturating_add(1))
      }
      DeliveryOutcome::Ambiguous => self.bump(|c| c.deliveries_ambiguous = c.deliveries_ambiguous.saturating_add(1)),
      DeliveryOutcome::RateLimited { .. } => {
        self.bump(|c| c.deliveries_rate_limited = c.deliveries_rate_limited.saturating_add(1))
      }
    }
  }

  async fn send_with_backoff(
    &mut self,
    primary: &OutboundMessage,
    fallback: Option<&OutboundMessage>
  ) -> DeliveryOutcome {
    let mut attempts = 0;
    loop {
      let outcome = self.send_once(primary, fallback).await;
      match outcome {
        DeliveryOutcome::RateLimited { retry_after } if attempts < MAX_RATE_LIMIT_RETRIES => {
          attempts += 1;
          let delay = retry_after.min(MAX_RATE_LIMIT_DELAY);
          tokio::select! {
            _ = tokio::time::sleep(delay) => {},
            changed = self.cancel.changed() => {
              if changed.is_err() || *self.cancel.borrow() { return DeliveryOutcome::Ambiguous; }
            }
          }
        }
        other => return other
      }
    }
  }

  async fn send_once(&mut self, primary: &OutboundMessage, fallback: Option<&OutboundMessage>) -> DeliveryOutcome {
    tokio::select! {
      outcome = send_with_explicit_fallback(self.sender.as_ref(), primary, fallback) => outcome,
      changed = self.cancel.changed() => {
        let _ = changed;
        DeliveryOutcome::Ambiguous
      }
    }
  }

  fn bump(&self, update: impl FnOnce(&mut WorkerCounters)) {
    if let Ok(mut counters) = self.counters.lock() {
      update(&mut counters);
    }
  }
}

/// An offline persistence recorder for tests and fixture evidence. It stores
/// owned config snapshots only; it has no file or credential behavior.
#[derive(Clone, Default)]
pub struct RecordingStorage {
  values: Arc<Mutex<Vec<BotConfig>>>
}

impl RecordingStorage {
  pub fn values(&self) -> Vec<BotConfig> {
    self.values.lock().map(|values| values.clone()).unwrap_or_default()
  }
}

impl ConfigStorage for RecordingStorage {
  fn persist(&self, config: &BotConfig) -> bool {
    self.values.lock().map(|mut values| values.push(config.clone())).is_ok()
  }
}

/// A deterministic fake HTTP sender. Outcomes are consumed in FIFO order and
/// recorded messages remain owned, making Unicode and mention policy testable.
#[derive(Clone, Default)]
pub struct RecordingHttpSender {
  outcomes: Arc<Mutex<VecDeque<DeliveryOutcome>>>,
  messages: Arc<Mutex<Vec<OutboundMessage>>>
}

impl RecordingHttpSender {
  pub fn with_outcomes(outcomes: impl IntoIterator<Item = DeliveryOutcome>) -> Self {
    Self {
      outcomes: Arc::new(Mutex::new(outcomes.into_iter().collect())),
      messages: Arc::new(Mutex::new(Vec::new()))
    }
  }

  pub fn messages(&self) -> Vec<OutboundMessage> {
    self
      .messages
      .lock()
      .map(|messages| messages.clone())
      .unwrap_or_default()
  }

  pub fn payloads(&self) -> Vec<Vec<u8>> {
    self
      .messages()
      .into_iter()
      .filter_map(|message| andromeda_discord_bridge::serialize_webhook_payload(&message.content).ok())
      .collect()
  }
}

impl HttpSender for RecordingHttpSender {
  fn send<'a>(&'a self, message: &'a OutboundMessage) -> Pin<Box<dyn Future<Output = DeliveryOutcome> + Send + 'a>> {
    let outcome = self
      .outcomes
      .lock()
      .ok()
      .and_then(|mut values| values.pop_front())
      .unwrap_or(DeliveryOutcome::Succeeded);
    if let Ok(mut messages) = self.messages.lock() {
      messages.push(message.clone());
    }
    Box::pin(async move { outcome })
  }
}

/// A clock implementation for offline worker fixtures. Production workers do
/// not consult wall-clock state on the render thread.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RecordingClock {
  now: u64
}

impl RecordingClock {
  pub fn new(now: u64) -> Self {
    Self { now }
  }

  pub fn advance(&mut self, amount: u64) {
    self.now = self.now.saturating_add(amount);
  }
}

impl Clock for RecordingClock {
  fn now_ms(&self) -> u64 {
    self.now
  }
}

#[derive(Clone)]
pub enum RecordingInput {
  Chat(GameChatEventV1),
  Gateway(GatewayEnvelope)
}

pub struct RecordingRun {
  pub config: BotConfig,
  pub storage: RecordingStorage,
  pub sender: RecordingHttpSender,
  pub counters: WorkerCounters,
  pub ingress: IngressCounters
}

/// Execute owned synthetic inputs synchronously with recording fakes. This is
/// deliberately separate from `WorkerController::start`: it constructs no
/// Twilight shard, socket, DNS lookup, credential, or installed-game state.
pub fn run_with_recording(
  config: BotConfig,
  routes: DestinationRoutes,
  inputs: impl IntoIterator<Item = RecordingInput>
) -> RecordingRun {
  run_with_recording_sender(config, routes, inputs, RecordingHttpSender::default())
}

pub fn run_with_recording_outcomes(
  config: BotConfig,
  routes: DestinationRoutes,
  inputs: impl IntoIterator<Item = RecordingInput>,
  outcomes: impl IntoIterator<Item = DeliveryOutcome>
) -> RecordingRun {
  run_with_recording_sender(config, routes, inputs, RecordingHttpSender::with_outcomes(outcomes))
}

fn run_with_recording_sender(
  config: BotConfig,
  routes: DestinationRoutes,
  inputs: impl IntoIterator<Item = RecordingInput>,
  sender: RecordingHttpSender
) -> RecordingRun {
  let inputs: Vec<RecordingInput> = inputs.into_iter().collect();
  let max_items = inputs.len().max(1);
  let max_bytes = inputs
    .iter()
    .map(|input| match input {
      RecordingInput::Chat(event) => event
        .source
        .len()
        .saturating_add(event.display_channel.len())
        .saturating_add(event.sender.len())
        .saturating_add(event.text.len()),
      RecordingInput::Gateway(message) => message.content.len()
    })
    .fold(1usize, usize::saturating_add);
  let (ingress_sender, receiver) = mpsc::channel(max_items);
  let input = WorkerInput::new(ingress_sender, IngressConfig { max_items, max_bytes });
  for recording_input in inputs {
    match recording_input {
      RecordingInput::Chat(event) => {
        let _ = input.try_send_chat(event);
      }
      RecordingInput::Gateway(message) => {
        let _ = input.try_send_gateway(message);
      }
    }
  }
  let storage = RecordingStorage::default();
  let counters = Arc::new(Mutex::new(WorkerCounters::default()));
  let (_cancel_sender, cancel) = watch::channel(false);
  let storage_ref: Arc<dyn ConfigStorage> = Arc::new(storage.clone());
  let sender_ref = Arc::new(sender.clone());
  let mut worker = Worker::new(
    config,
    routes,
    sender_ref,
    storage_ref,
    input.clone(),
    receiver,
    Arc::clone(&counters),
    cancel
  );
  let runtime = tokio::runtime::Builder::new_current_thread().enable_time().build();
  if let Ok(runtime) = runtime {
    runtime.block_on(async {
      while let Ok(item) = worker.receiver.try_recv() {
        worker.input.release(item.bytes());
        worker.process(item).await;
      }
    });
  }
  RecordingRun {
    config: worker.config,
    storage,
    sender,
    counters: counters.lock().map(|value| *value).unwrap_or_default(),
    ingress: input.counters()
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use andromeda_discord_bridge::serialize_webhook_payload;
  use serde_json::Value;
  use std::num::NonZeroU64;
  use std::sync::atomic::{AtomicBool, Ordering};
  use std::thread;
  use std::time::{Duration, Instant};

  fn configured() -> BotConfig {
    let mut config = BotConfig::new(42).expect("owner");
    config.enabled = true;
    config.set_context(NonZeroU64::new(7).unwrap(), NonZeroU64::new(8).unwrap(), false);
    config.set_channel_mapping("一般", "primary").expect("mapping");
    config
  }

  fn routes() -> DestinationRoutes {
    DestinationRoutes::new()
      .primary(
        "primary",
        super::super::http::OutboundDestination::Webhook(
          super::super::http::WebhookTarget::new(9, "opaque-token").expect("webhook")
        )
      )
      .fallback("primary", super::super::http::OutboundDestination::Channel(10))
  }

  fn command(
    message_id: u64,
    author_id: u64,
    guild_id: Option<u64>,
    channel_id: u64,
    content: &str
  ) -> GatewayEnvelope {
    GatewayEnvelope {
      message_id,
      author_id,
      guild_id,
      channel_id,
      is_bot: false,
      is_self: false,
      is_webhook: false,
      content: content.to_owned()
    }
  }

  #[test]
  fn synthetic_owner_mutation_then_unicode_webhook_body_done() {
    let result = run_with_recording(
      configured(),
      routes(),
      [
        RecordingInput::Gateway(command(1, 42, Some(7), 8, "!togglesender")),
        RecordingInput::Chat(GameChatEventV1::new(
          "fixture.chat",
          "一般",
          "Élodie",
          "こんにちは 🌙 @everyone"
        ))
      ]
    );
    let snapshots = result.storage.values();
    assert_eq!(snapshots.len(), 1);
    assert!(!snapshots[0].sender);
    assert!(!result.config.sender);

    let messages = result.sender.messages();
    assert_eq!(messages.len(), 1);
    assert!(messages[0].username.is_none());
    assert_eq!(messages[0].content, "こんにちは 🌙 @everyone");
    let payload = serialize_webhook_payload(&messages[0].content).expect("payload");
    assert_eq!(result.sender.payloads(), vec![payload.clone()]);
    let parsed: Value = serde_json::from_slice(&payload).expect("JSON");
    assert_eq!(parsed["content"], "こんにちは 🌙 @everyone");
    assert_eq!(parsed["allowed_mentions"]["parse"], Value::Array(Vec::new()));
    assert_eq!(payload, serialize_webhook_payload("こんにちは 🌙 @everyone").unwrap());
    println!("BODY_DONE");
  }

  #[test]
  fn denied_gateway_inputs_keep_config_and_effects_unchanged() {
    let initial = configured();
    let result = run_with_recording(
      initial.clone(),
      routes(),
      [
        RecordingInput::Gateway(command(1, 99, Some(7), 8, "!togglesender")),
        RecordingInput::Gateway(command(2, 42, Some(7), 9, "!togglesender")),
        RecordingInput::Gateway({
          let mut value = command(3, 42, Some(7), 8, "!togglesender");
          value.is_bot = true;
          value
        }),
        RecordingInput::Gateway({
          let mut value = command(4, 42, Some(7), 8, "!togglesender");
          value.is_self = true;
          value
        }),
        RecordingInput::Gateway({
          let mut value = command(5, 42, Some(7), 8, "!togglesender");
          value.is_webhook = true;
          value
        }),
        // A body claim cannot spoof the authenticated author ID and is not a
        // valid zero-argument toggle command.
        RecordingInput::Gateway(command(6, 42, Some(7), 8, "!togglesender author=42"))
      ]
    );
    assert_eq!(result.config, initial);
    assert!(result.storage.values().is_empty());
    assert!(result.sender.messages().is_empty());
    assert_eq!(result.counters.commands_mutated, 0);
  }

  #[test]
  fn rate_limit_retries_primary_only_and_ambiguous_is_terminal() {
    let rate_limited = run_with_recording_outcomes(
      configured(),
      routes(),
      [RecordingInput::Chat(GameChatEventV1::new(
        "s", "一般", "Élodie", "marker"
      ))],
      [
        DeliveryOutcome::RateLimited {
          retry_after: Duration::ZERO
        },
        DeliveryOutcome::Succeeded
      ]
    );
    let rate_messages = rate_limited.sender.messages();
    assert_eq!(rate_messages.len(), 2);
    assert!(matches!(
      rate_messages[0].destination,
      super::super::http::OutboundDestination::Webhook(_)
    ));
    assert!(matches!(
      rate_messages[1].destination,
      super::super::http::OutboundDestination::Webhook(_)
    ));
    assert_eq!(rate_limited.counters.deliveries_succeeded, 1);

    let bounded = run_with_recording_outcomes(
      configured(),
      routes(),
      [RecordingInput::Chat(GameChatEventV1::new(
        "s", "一般", "Élodie", "bounded"
      ))],
      [
        DeliveryOutcome::RateLimited {
          retry_after: Duration::ZERO
        },
        DeliveryOutcome::RateLimited {
          retry_after: Duration::ZERO
        },
        DeliveryOutcome::RateLimited {
          retry_after: Duration::ZERO
        },
        DeliveryOutcome::Succeeded
      ]
    );
    assert_eq!(bounded.sender.messages().len(), 3);
    assert_eq!(bounded.counters.deliveries_rate_limited, 1);

    let ambiguous = run_with_recording_outcomes(
      configured(),
      routes(),
      [RecordingInput::Chat(GameChatEventV1::new(
        "s", "一般", "Élodie", "marker"
      ))],
      [DeliveryOutcome::Ambiguous, DeliveryOutcome::Succeeded]
    );
    assert_eq!(ambiguous.sender.messages().len(), 1);
    assert_eq!(ambiguous.counters.deliveries_ambiguous, 1);
  }

  struct PendingSender {
    started: Arc<AtomicBool>
  }

  impl HttpSender for PendingSender {
    fn send<'a>(&'a self, _message: &'a OutboundMessage) -> Pin<Box<dyn Future<Output = DeliveryOutcome> + Send + 'a>> {
      self.started.store(true, Ordering::Release);
      Box::pin(std::future::pending())
    }
  }

  #[test]
  fn full_queue_stop_is_bounded_and_lease_blocks_replacement_until_done() {
    let started = Arc::new(AtomicBool::new(false));
    let sender = Arc::new(PendingSender {
      started: Arc::clone(&started)
    });
    let controller = WorkerController::start(
      configured(),
      routes(),
      Arc::clone(&sender),
      Arc::new(RecordingStorage::default()),
      IngressConfig::new(1, 256).unwrap()
    )
    .expect("first worker");
    let input = controller.input();
    let event = GameChatEventV1::new("s", "一般", "Élodie", "pending");
    assert_eq!(input.try_send_chat(event.clone()), IngressResult::Accepted);
    let deadline = Instant::now() + Duration::from_secs(2);
    while !started.load(Ordering::Acquire) && Instant::now() < deadline {
      thread::yield_now();
    }
    assert!(started.load(Ordering::Acquire));
    assert_eq!(input.try_send_chat(event.clone()), IngressResult::Accepted);
    assert_eq!(input.try_send_chat(event), IngressResult::Full);

    let replacement = WorkerController::start(
      configured(),
      routes(),
      Arc::new(RecordingHttpSender::default()),
      Arc::new(RecordingStorage::default()),
      IngressConfig::new(1, 256).unwrap()
    );
    assert!(matches!(replacement, Err(WorkerStartError::AlreadyStarted)));

    let stopped_at = Instant::now();
    controller.stop();
    while controller.is_running() && Instant::now().duration_since(stopped_at) < Duration::from_secs(2) {
      thread::yield_now();
    }
    assert!(!controller.is_running());
    assert!(Instant::now().duration_since(stopped_at) < Duration::from_secs(2));

    let fresh = WorkerController::start(
      configured(),
      routes(),
      Arc::new(RecordingHttpSender::default()),
      Arc::new(RecordingStorage::default()),
      IngressConfig::new(1, 256).unwrap()
    )
    .expect("fresh activation after confirmed completion");
    fresh.stop();
    let fresh_deadline = Instant::now() + Duration::from_secs(2);
    while fresh.is_running() && Instant::now() < fresh_deadline {
      thread::yield_now();
    }
    assert!(!fresh.is_running());
  }
}
