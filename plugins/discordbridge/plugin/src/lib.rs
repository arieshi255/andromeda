//! Fixture-stage `game.chat` consumer for the DiscordBridge port.
//!
//! The plugin deliberately has no production transport.  The optional
//! `fixture` feature supplies only an in-memory recording sink so a separately
//! loaded DLL can be observed without network access.

#[cfg(feature = "bot")]
mod bot;

#[cfg(feature = "game-data")]
mod game_data;

#[cfg(feature = "fixture")]
use andromeda_abi::AN_STATUS_FAULT;
use andromeda_abi::chat::{
  AnChatEventV1, AnChatPullFn, AnChatV1, CHAT_ABI_MAJOR, CHAT_ABI_MINOR, CHAT_MAX_STRING_BYTES, CHAT_NAMESPACE
};
use andromeda_abi::{
  AN_OK, AN_STATUS_BUFFER_TOO_SMALL, AN_STATUS_INVALID_ARGUMENT, AN_STATUS_NOT_FOUND, AN_STATUS_NOT_READY,
  AN_STATUS_REVOKED
};
use andromeda_sdk::{Host, Plugin, Result, Status, UiFrame, export_plugin};
use core::ffi::c_void;
use core::mem::size_of;
use std::str;

#[cfg(feature = "fixture")]
use andromeda_discord_bridge::{
  EnqueueResult, RecordedRequest, RecordingTransport, Relay, RelayConfig, RelayMessage, WebhookDestination,
  serialize_webhook_payload
};
#[cfg(feature = "fixture")]
use std::collections::VecDeque;

const POLL_BUDGET: usize = 16;
const INITIAL_BUFFER_BYTES: usize = 1024;
#[cfg(feature = "fixture")]
const MAX_RELAY_MESSAGE_BYTES: usize = CHAT_MAX_STRING_BYTES + 128;

#[derive(Clone, Debug, Eq, PartialEq)]
struct OwnedChatEvent {
  source: String,
  channel: String,
  sender: String,
  text: String,
  sequence: u64,
  skipped: u64
}

#[cfg(feature = "fixture")]
#[derive(Clone, Debug, Eq, PartialEq)]
struct QueuedChatEvent {
  content: String,
  sequence: u64,
  skipped: u64
}

impl OwnedChatEvent {
  fn relay_content(&self) -> String {
    format!("{}|{}|{}|{}", self.source, self.channel, self.sender, self.text)
  }
}

#[cfg(feature = "fixture")]
#[derive(Default)]
struct FixtureObservations {
  last_payload: Vec<u8>,
  recorded_count: u64,
  last_sequence: u64,
  last_skipped: u64,
  skipped_total: u64,
  dropped: u64,
  stop_count: u64,
  start_status: i32
}

#[cfg(feature = "fixture")]
fn observations() -> &'static std::sync::Mutex<FixtureObservations> {
  static OBSERVATIONS: std::sync::OnceLock<std::sync::Mutex<FixtureObservations>> = std::sync::OnceLock::new();
  OBSERVATIONS.get_or_init(|| std::sync::Mutex::new(FixtureObservations::default()))
}

#[cfg(feature = "fixture")]
fn set_start_status(status: i32) {
  if let Ok(mut observations) = observations().lock() {
    observations.start_status = status;
    observations.last_payload.clear();
    observations.recorded_count = 0;
    observations.last_sequence = 0;
    observations.last_skipped = 0;
    observations.skipped_total = 0;
    observations.dropped = 0;
    observations.stop_count = 0;
  }
}

#[cfg(feature = "fixture")]
fn record_delivery(event: &QueuedChatEvent, request: &RecordedRequest) -> bool {
  let Ok(expected_payload) = serialize_webhook_payload(&event.content) else {
    return false;
  };
  if request.payload != expected_payload {
    return false;
  }
  if let Ok(mut observations) = observations().lock() {
    observations.last_payload = request.payload.clone();
    observations.recorded_count = observations.recorded_count.saturating_add(1);
    observations.last_sequence = event.sequence;
    observations.last_skipped = event.skipped;
    observations.skipped_total = observations.skipped_total.saturating_add(event.skipped);
    true
  } else {
    false
  }
}

#[cfg(feature = "fixture")]
fn record_drop() {
  if let Ok(mut observations) = observations().lock() {
    observations.dropped = observations.dropped.saturating_add(1);
  }
}

#[cfg(feature = "fixture")]
fn record_stop() {
  if let Ok(mut observations) = observations().lock() {
    observations.stop_count = observations.stop_count.saturating_add(1);
  }
}

fn copy_span(event: &AnChatEventV1, buffer: &[u8], offset: u32, length: u32) -> Result<String> {
  let start = offset as usize;
  let length = length as usize;
  let end = start.checked_add(length).ok_or(Status(AN_STATUS_INVALID_ARGUMENT))?;
  let declared = event.buffer_len as usize;
  if end > declared || end > buffer.len() {
    return Err(Status(AN_STATUS_INVALID_ARGUMENT));
  }
  let text = str::from_utf8(&buffer[start..end]).map_err(|_| Status(AN_STATUS_INVALID_ARGUMENT))?;
  Ok(text.to_owned())
}

fn decode_event(event: AnChatEventV1, buffer: &[u8]) -> Result<OwnedChatEvent> {
  if event.header.struct_size < size_of::<AnChatEventV1>() as u32 ||
    event.header.major != CHAT_ABI_MAJOR ||
    event.header.minor < CHAT_ABI_MINOR ||
    event.sequence == 0 ||
    event.buffer_len as usize > CHAT_MAX_STRING_BYTES ||
    event.buffer_len as usize > buffer.len()
  {
    return Err(Status(AN_STATUS_INVALID_ARGUMENT));
  }
  Ok(OwnedChatEvent {
    source: copy_span(&event, buffer, event.source_offset, event.source_len)?,
    channel: copy_span(&event, buffer, event.channel_offset, event.channel_len)?,
    sender: copy_span(&event, buffer, event.sender_offset, event.sender_len)?,
    text: copy_span(&event, buffer, event.text_offset, event.text_len)?,
    sequence: event.sequence,
    skipped: event.skipped
  })
}

struct DiscordBridgePlugin {
  chat_pull: Option<AnChatPullFn>,
  chat_context: *mut c_void,
  active: bool,
  start_status: i32,
  last_sequence: u64,
  skipped_total: u64,
  dropped: u64,
  #[cfg(all(feature = "bot", not(feature = "fixture")))]
  worker: Option<bot::worker::WorkerController>,
  #[cfg(feature = "fixture")]
  relay: Option<Relay>,
  #[cfg(feature = "fixture")]
  pending: VecDeque<QueuedChatEvent>
}

impl Default for DiscordBridgePlugin {
  fn default() -> Self {
    Self {
      chat_pull: None,
      chat_context: core::ptr::null_mut(),
      active: false,
      start_status: AN_STATUS_NOT_READY,
      last_sequence: 0,
      skipped_total: 0,
      dropped: 0,
      #[cfg(all(feature = "bot", not(feature = "fixture")))]
      worker: None,
      #[cfg(feature = "fixture")]
      relay: None,
      #[cfg(feature = "fixture")]
      pending: VecDeque::with_capacity(128)
    }
  }
}

impl DiscordBridgePlugin {
  fn pull_one(&self) -> Result<Option<OwnedChatEvent>> {
    let pull = self.chat_pull.ok_or(Status(AN_STATUS_NOT_READY))?;
    let mut event = AnChatEventV1::default();
    let mut buffer = vec![0u8; INITIAL_BUFFER_BYTES];
    let mut retried = false;
    loop {
      let status = unsafe {
        pull(
          self.chat_context,
          &mut event,
          size_of::<AnChatEventV1>() as u32,
          buffer.as_mut_ptr(),
          buffer.len() as u32
        )
      };
      match status {
        AN_OK => return decode_event(event, &buffer).map(Some),
        AN_STATUS_NOT_FOUND => return Ok(None),
        AN_STATUS_BUFFER_TOO_SMALL if !retried => {
          let required = event.buffer_len as usize;
          if required <= buffer.len() || required > CHAT_MAX_STRING_BYTES {
            return Err(Status(AN_STATUS_INVALID_ARGUMENT));
          }
          buffer.resize(required, 0);
          retried = true;
        }
        _ => return Err(Status(status))
      }
    }
  }

  fn accept(&mut self, event: OwnedChatEvent) {
    self.last_sequence = event.sequence;
    self.skipped_total = self.skipped_total.saturating_add(event.skipped);

    #[cfg(feature = "fixture")]
    {
      let message = RelayMessage::new(event.relay_content());
      let Some(relay) = self.relay.as_mut() else {
        self.dropped = self.dropped.saturating_add(1);
        record_drop();
        return;
      };
      match relay.enqueue(message) {
        EnqueueResult::Accepted => self.pending.push_back(QueuedChatEvent {
          content: event.relay_content(),
          sequence: event.sequence,
          skipped: event.skipped
        }),
        EnqueueResult::DroppedOverflow | EnqueueResult::Filtered | EnqueueResult::Closed => {
          self.dropped = self.dropped.saturating_add(1);
          record_drop();
        }
      }
    }

    #[cfg(all(feature = "bot", not(feature = "fixture")))]
    {
      // Frame admission is limited to copying the already-owned event and a
      // bounded try_send.  No runtime, gateway, HTTP, credential, or file
      // operation is allowed on this path.
      if let Some(worker) = self.worker.as_ref() {
        let relay_event = andromeda_discord_bridge::bot_core::GameChatEventV1::new(
          event.source,
          event.channel,
          event.sender,
          event.text
        );
        if !matches!(
          worker.input().try_send_chat(relay_event),
          bot::worker::IngressResult::Accepted
        ) {
          self.dropped = self.dropped.saturating_add(1);
        }
      } else {
        self.dropped = self.dropped.saturating_add(1);
      }
    }

    #[cfg(all(not(feature = "bot"), not(feature = "fixture")))]
    {
      let _ = event.relay_content();
      self.dropped = self.dropped.saturating_add(1);
    }
  }
}

impl Plugin for DiscordBridgePlugin {
  fn start(&mut self, host: &Host<'_>) -> Result<()> {
    #[cfg(all(feature = "bot", not(feature = "fixture")))]
    if self.worker.is_some() {
      // A detached worker owns a process-wide lease.  Never replace or drop
      // it from a later lifecycle callback.
      self.active = false;
      self.start_status = andromeda_abi::AN_STATUS_UNSUPPORTED;
      return Ok(());
    }
    self.chat_pull = None;
    self.chat_context = core::ptr::null_mut();
    self.active = false;
    self.start_status = AN_STATUS_NOT_READY;
    self.last_sequence = 0;
    self.skipped_total = 0;
    self.dropped = 0;
    #[cfg(feature = "fixture")]
    {
      self.relay = None;
      self.pending.clear();
    }
    let interface = match host.query_interface(
      CHAT_NAMESPACE,
      CHAT_ABI_MAJOR,
      CHAT_ABI_MINOR,
      size_of::<AnChatV1>() as u32
    ) {
      Ok(interface) => interface,
      Err(status) => {
        self.start_status = status.raw();
        #[cfg(feature = "fixture")]
        set_start_status(status.raw());
        return Ok(());
      }
    };
    let table: AnChatV1 = unsafe { interface.read(0)? };
    let Some(pull) = table.pull else {
      self.start_status = AN_STATUS_INVALID_ARGUMENT;
      #[cfg(feature = "fixture")]
      set_start_status(self.start_status);
      return Ok(());
    };
    self.chat_pull = Some(pull);
    self.chat_context = interface.session_context();

    #[cfg(feature = "fixture")]
    {
      let destination =
        WebhookDestination::new("fixture", "fixture://recording").map_err(|_| Status(AN_STATUS_FAULT))?;
      let config =
        RelayConfig::new(MAX_RELAY_MESSAGE_BYTES, 128, vec![destination]).map_err(|_| Status(AN_STATUS_FAULT))?;
      self.relay = Some(Relay::new(config));
      self.active = true;
      self.start_status = AN_OK;
      set_start_status(AN_OK);
    }

    #[cfg(all(feature = "bot", not(feature = "fixture")))]
    {
      // SecureStore::open currently returns Unavailable after the pathname /
      // identity race review.  Keep this inactive and do not construct a
      // worker, gateway shard, HTTP client, or network path.
      let _ = bot::validate_local_activation();
      self.start_status = andromeda_abi::AN_STATUS_UNSUPPORTED;
      self.active = false;
    }

    #[cfg(all(not(feature = "bot"), not(feature = "fixture")))]
    {
      // No provider is compiled into the production/default example.  Keep
      // the negotiated input inactive rather than pretending to deliver it.
      self.start_status = andromeda_abi::AN_STATUS_UNSUPPORTED;
      self.active = false;
    }
    Ok(())
  }

  fn frame(&mut self, _ui: &mut UiFrame<'_>) -> Result<()> {
    if !self.active {
      return Ok(());
    }
    for _ in 0..POLL_BUDGET {
      match self.pull_one() {
        Ok(Some(event)) => self.accept(event),
        Ok(None) => break,
        Err(status) if matches!(status.raw(), AN_STATUS_REVOKED | AN_STATUS_NOT_READY) => {
          self.active = false;
          self.start_status = status.raw();
          break;
        }
        Err(status) => {
          self.active = false;
          self.start_status = status.raw();
          return Err(status);
        }
      }
    }

    #[cfg(feature = "fixture")]
    if let Some(relay) = self.relay.as_mut() {
      let mut transport = RecordingTransport::default();
      let report = relay.drain(&mut transport);
      let attempted = report.attempted_messages as usize;
      let mut queued = Vec::with_capacity(attempted);
      for _ in 0..attempted {
        let Some(event) = self.pending.pop_front() else {
          queued.clear();
          break;
        };
        queued.push(event);
      }
      // RecordingTransport has exactly one destination and records only
      // successful sends.  Do not publish fixture observations unless every
      // drained message has a matching request and canonical JSON payload.
      if queued.len() == attempted && transport.requests().len() == attempted {
        for (event, request) in queued.iter().zip(transport.requests()) {
          let _ = record_delivery(event, request);
        }
      }
    }
    Ok(())
  }

  fn stop(&mut self, _reason: u32) -> Result<()> {
    self.active = false;
    #[cfg(all(feature = "bot", not(feature = "fixture")))]
    if let Some(worker) = self.worker.as_ref() {
      // Close admission and signal cancellation without joining.  Retaining
      // the controller preserves failed-resident ownership and the worker's
      // process-wide lease; queued chat is discarded by the worker.
      worker.stop();
    }
    #[cfg(feature = "fixture")]
    {
      if let Some(relay) = self.relay.as_mut() {
        relay.shutdown();
      }
      self.pending.clear();
      record_stop();
    }
    Ok(())
  }
}

#[cfg(feature = "fixture")]
fn with_observations<T>(read: impl FnOnce(&FixtureObservations) -> T, fallback: T) -> T {
  observations()
    .lock()
    .map(|observations| read(&observations))
    .unwrap_or(fallback)
}

#[cfg(feature = "fixture")]
#[unsafe(no_mangle)]
pub extern "C" fn andromeda_discord_bridge_recorded_count() -> u64 {
  with_observations(|observations| observations.recorded_count, 0)
}

#[cfg(feature = "fixture")]
#[unsafe(no_mangle)]
pub extern "C" fn andromeda_discord_bridge_recorded_utf8(out: *mut u8, capacity: u32) -> u32 {
  with_observations(
    |observations| {
      let required = observations.last_payload.len() as u32;
      if capacity >= required && required != 0 && !out.is_null() {
        unsafe {
          core::ptr::copy_nonoverlapping(observations.last_payload.as_ptr(), out, observations.last_payload.len());
        }
      }
      required
    },
    0
  )
}

#[cfg(feature = "fixture")]
#[unsafe(no_mangle)]
pub extern "C" fn andromeda_discord_bridge_last_sequence() -> u64 {
  with_observations(|observations| observations.last_sequence, 0)
}

#[cfg(feature = "fixture")]
#[unsafe(no_mangle)]
pub extern "C" fn andromeda_discord_bridge_stop_count() -> u64 {
  with_observations(|observations| observations.stop_count, 0)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn relay_content_preserves_unicode_and_all_owned_fields() {
    let event = OwnedChatEvent {
      source: "源".to_owned(),
      channel: "一般".to_owned(),
      sender: "Élodie".to_owned(),
      text: "こんにちは 🌙".to_owned(),
      sequence: 7,
      skipped: 3
    };
    assert_eq!(event.relay_content(), "源|一般|Élodie|こんにちは 🌙");
  }

  #[test]
  fn malformed_or_out_of_range_spans_are_rejected() {
    let mut event = AnChatEventV1::default();
    event.header.struct_size = size_of::<AnChatEventV1>() as u32;
    event.header.major = CHAT_ABI_MAJOR;
    event.header.minor = CHAT_ABI_MINOR;
    event.sequence = 1;
    event.buffer_len = 1;
    event.source_offset = 1;
    event.source_len = 1;
    assert_eq!(decode_event(event, &[0]), Err(Status(AN_STATUS_INVALID_ARGUMENT)));
  }

  #[cfg(feature = "fixture")]
  #[test]
  fn recording_requires_a_real_drain_and_verifies_the_recorded_json() {
    set_start_status(AN_OK);
    let event = OwnedChatEvent {
      source: "fixture.chat".to_owned(),
      channel: "一般".to_owned(),
      sender: "Élodie".to_owned(),
      text: "こんにちは 🌙".to_owned(),
      sequence: 1,
      skipped: 0
    };
    let content = event.relay_content();
    let mut relay = Relay::new(
      RelayConfig::new(
        MAX_RELAY_MESSAGE_BYTES,
        128,
        vec![WebhookDestination::new("fixture", "fixture://recording").unwrap()]
      )
      .unwrap()
    );
    let mut pending = VecDeque::with_capacity(128);
    assert_eq!(recorded_count_for_test(), 0);
    assert_eq!(
      relay.enqueue(RelayMessage::new(content.clone())),
      EnqueueResult::Accepted
    );
    pending.push_back(QueuedChatEvent {
      content,
      sequence: event.sequence,
      skipped: event.skipped
    });
    assert_eq!(recorded_count_for_test(), 0);

    let mut transport = RecordingTransport::default();
    let report = relay.drain(&mut transport);
    assert_eq!(report.successful_sends, 1);
    let expected_payload =
      "{\"content\":\"fixture.chat|一般|Élodie|こんにちは 🌙\",\"allowed_mentions\":{\"parse\":[]}}".as_bytes();
    assert_eq!(transport.requests()[0].payload, expected_payload);
    let queued = pending.pop_front().unwrap();
    assert!(record_delivery(&queued, &transport.requests()[0]));
    assert_eq!(recorded_count_for_test(), 1);
    let mut output = vec![0; expected_payload.len()];
    assert_eq!(
      andromeda_discord_bridge_recorded_utf8(output.as_mut_ptr(), output.len() as u32),
      output.len() as u32
    );
    assert_eq!(output, expected_payload);
  }

  #[cfg(feature = "fixture")]
  fn recorded_count_for_test() -> u64 {
    with_observations(|observations| observations.recorded_count, 0)
  }
}

export_plugin!(DiscordBridgePlugin);
