//! Narrow Twilight gateway adapter.
//!
//! This module is deliberately an adapter only: it copies authenticated
//! gateway fields into owned values and does not parse commands or touch
//! configuration.  The runner is never started implicitly; its caller must
//! explicitly invoke [`run_gateway`] with a token and cancellation receiver.

use std::future::Future;
use std::time::Duration;

use tokio::sync::watch;
use twilight_gateway::{CloseFrame, Event, EventTypeFlags, Intents, Shard, ShardId, StreamExt};
use twilight_model::channel::Message;

/// Owned, authenticated input handed to the command layer.
#[derive(Clone, Eq, PartialEq)]
pub struct GatewayEnvelope {
  pub message_id: u64,
  pub author_id: u64,
  pub guild_id: Option<u64>,
  pub channel_id: u64,
  pub is_bot: bool,
  pub is_self: bool,
  pub is_webhook: bool,
  pub content: String
}

impl std::fmt::Debug for GatewayEnvelope {
  fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    formatter
      .debug_struct("GatewayEnvelope")
      .field("message_id", &self.message_id)
      .field("author_id", &self.author_id)
      .field("guild_id", &self.guild_id)
      .field("channel_id", &self.channel_id)
      .field("is_bot", &self.is_bot)
      .field("is_self", &self.is_self)
      .field("is_webhook", &self.is_webhook)
      .field("content_bytes", &self.content.len())
      .finish()
  }
}

/// Copy a Twilight message before it reaches command parsing.
pub fn message_to_envelope(message: &Message, self_id: Option<u64>) -> GatewayEnvelope {
  let author_id = message.author.id.get();
  GatewayEnvelope {
    message_id: message.id.get(),
    author_id,
    guild_id: message.guild_id.map(|id| id.get()),
    channel_id: message.channel_id.get(),
    is_bot: message.author.bot,
    is_self: self_id == Some(author_id),
    is_webhook: message.webhook_id.is_some(),
    content: message.content.clone()
  }
}

/// Why the gateway runner stopped.  Gateway receive failures are not exposed
/// because their diagnostics can contain connection details or credentials.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GatewayExit {
  Cancelled,
  Disconnected
}

/// A bounded, redacted gateway failure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GatewayError {
  EmptyToken
}

/// Drive one explicitly requested gateway shard.
///
/// The caller owns the callback and cancellation channel.  No runtime,
/// connection, or token is created by importing this module.  Cancellation is
/// checked between receive polls and the shard is closed with a normal frame;
/// one final receive poll lets Twilight flush that close frame.
pub async fn run_gateway<F, Fut>(
  token: String,
  mut cancel: watch::Receiver<bool>,
  mut on_message: F
) -> Result<GatewayExit, GatewayError>
where
  F: FnMut(GatewayEnvelope) -> Fut + Send,
  Fut: Future<Output = ()> + Send
{
  if token.is_empty() {
    return Err(GatewayError::EmptyToken);
  }

  let intents = Intents::GUILD_MESSAGES | Intents::DIRECT_MESSAGES | Intents::MESSAGE_CONTENT;
  let mut shard = Shard::new(ShardId::ONE, token, intents);
  let wanted = EventTypeFlags::READY | EventTypeFlags::MESSAGE_CREATE;
  let mut self_id = None;

  loop {
    let cancellation_requested = match cancel.has_changed() {
      Ok(_) => *cancel.borrow(),
      Err(_) => true
    };
    if cancellation_requested {
      shard.close(CloseFrame::NORMAL);
      let _ = tokio::time::timeout(Duration::from_millis(250), shard.next_event(wanted)).await;
      return Ok(GatewayExit::Cancelled);
    }

    // A timeout bounds cancellation latency without requiring an additional
    // async/futures dependency.  It is not a request retry or fallback.
    let next = tokio::time::timeout(Duration::from_millis(250), shard.next_event(wanted)).await;
    let Some(result) = (match next {
      Ok(event) => event,
      Err(_) => continue
    }) else {
      return Ok(GatewayExit::Disconnected);
    };

    let Ok(event) = result else {
      // Twilight owns reconnect policy. Do not log or expose its raw error.
      continue;
    };
    match event {
      Event::Ready(ready) => self_id = Some(ready.user.id.get()),
      Event::MessageCreate(message) => {
        // Do not admit messages until READY has authenticated the bot's own
        // numeric user ID. This closes the self-loop even if Discord delivers
        // a message before the first READY event is observed by the adapter.
        if let Some(self_id) = self_id {
          on_message(message_to_envelope(&message, Some(self_id))).await;
        }
      }
      _ => {}
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use twilight_model::{channel::Message, id::Id, user::User};

  // This test uses a synthetic model and never constructs a shard or opens a
  // connection.
  #[test]
  fn conversion_copies_authentication_flags_and_unicode_content() {
    let message = Message {
      activity: None,
      application: None,
      application_id: None,
      attachments: Vec::new(),
      author: User {
        accent_color: None,
        avatar: None,
        avatar_decoration: None,
        avatar_decoration_data: None,
        banner: None,
        bot: false,
        discriminator: 1,
        email: None,
        flags: None,
        global_name: Some("Owner".to_owned()),
        id: Id::new(42),
        locale: None,
        mfa_enabled: None,
        name: "owner".to_owned(),
        premium_type: None,
        primary_guild: None,
        public_flags: None,
        system: Some(false),
        verified: None
      },
      call: None,
      channel_id: Id::new(7),
      components: Vec::new(),
      content: "!help — こんにちは".to_owned(),
      edited_timestamp: None,
      embeds: Vec::new(),
      flags: None,
      guild_id: Some(Id::new(8)),
      id: Id::new(9),
      interaction: None,
      interaction_metadata: None,
      kind: twilight_model::channel::message::MessageType::Regular,
      member: None,
      mention_channels: Vec::new(),
      mention_everyone: false,
      mention_roles: Vec::new(),
      mentions: Vec::new(),
      message_snapshots: Vec::new(),
      pinned: false,
      poll: None,
      reactions: Vec::new(),
      reference: None,
      referenced_message: None,
      role_subscription_data: None,
      sticker_items: Vec::new(),
      timestamp: twilight_model::util::Timestamp::from_secs(1).expect("synthetic timestamp"),
      thread: None,
      tts: false,
      webhook_id: None
    };
    let envelope = message_to_envelope(&message, Some(42));
    assert_eq!(envelope.author_id, 42);
    assert_eq!(envelope.guild_id, Some(8));
    assert!(envelope.is_self);
    assert!(!envelope.is_bot);
    assert_eq!(envelope.content, "!help — こんにちは");
  }
}
