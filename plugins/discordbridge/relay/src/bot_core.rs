//! Pure, offline Discord bot policy and formatting core.
//!
//! This module deliberately knows nothing about a Discord SDK, a game SDK,
//! files, HTTP, sockets, or an async runtime. A transport owns those concerns
//! and must treat the values returned here as untrusted, bounded work items.

use std::collections::{BTreeMap, VecDeque};
use std::fmt;
use std::num::NonZeroU64;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;

pub type DiscordId = NonZeroU64;

pub const DEFAULT_PREFIX: &str = "!";
pub const MAX_PREFIX_BYTES: usize = 32;
pub const MAX_LABEL_BYTES: usize = 128;
pub const MAX_COMMAND_BYTES: usize = 4096;
pub const MAX_EVENT_FIELD_BYTES: usize = 8192;
pub const MAX_WEBHOOK_CONTENT_BYTES: usize = 1900;

/// A URL that has passed the deliberately narrow Discord CDN check.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct AvatarUrl(String);

impl AvatarUrl {
  pub fn parse(value: impl Into<String>) -> Result<Self, AvatarError> {
    let value = value.into();
    if value.is_empty() || value.len() > 2048 || value.chars().any(|c| c.is_whitespace() || c.is_control()) {
      return Err(AvatarError::Malformed);
    }
    let Some(rest) = value.strip_prefix("https://") else {
      return Err(AvatarError::NotHttps);
    };
    let authority_end = rest.find('/').ok_or(AvatarError::Malformed)?;
    let authority = &rest[..authority_end];
    let path = &rest[authority_end..];
    if authority.is_empty() ||
      authority.contains('@') ||
      authority.contains(':') ||
      path == "/" ||
      path.contains("//") ||
      path.contains('?') ||
      path.contains('#')
    {
      return Err(AvatarError::Malformed);
    }
    let host = authority.to_ascii_lowercase();
    if host != "cdn.discordapp.com" && host != "media.discordapp.net" {
      return Err(AvatarError::NotDiscordCdn);
    }
    if path.bytes().any(|byte| byte < 0x20 || byte == 0x7f) {
      return Err(AvatarError::Malformed);
    }
    Ok(Self(value))
  }

  pub fn as_str(&self) -> &str {
    &self.0
  }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AvatarError {
  Malformed,
  NotHttps,
  NotDiscordCdn
}

impl fmt::Display for AvatarError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter.write_str(match self {
      Self::Malformed => "malformed avatar URL",
      Self::NotHttps => "avatar URL must use HTTPS",
      Self::NotDiscordCdn => "avatar URL must use a Discord CDN host"
    })
  }
}

impl std::error::Error for AvatarError {}

/// Persistent bot settings. `cf_prefix` is retained for compatibility, but
/// the formatter never derives a duty-finder event from ordinary chat.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BotConfig {
  pub owner_id: DiscordId,
  pub enabled: bool,
  pub guild_id: Option<DiscordId>,
  pub control_channel_id: Option<DiscordId>,
  pub allow_dm: bool,
  pub prefix: String,
  /// Opaque `game.chat` v1 display-channel -> transport destination labels.
  pub channel_mappings: BTreeMap<String, String>,
  pub chat_type_names: BTreeMap<String, String>,
  pub deduplicate: bool,
  pub duplicate_ms: u64,
  pub embed: bool,
  pub sender: bool,
  pub default_name_avatar: bool,
  pub avatar: Option<AvatarUrl>,
  pub avatar_overrides: BTreeMap<String, AvatarUrl>,
  pub cf_prefix: String
}

impl BotConfig {
  pub fn new(owner_id: u64) -> Result<Self, ConfigError> {
    let owner_id = NonZeroU64::new(owner_id).ok_or(ConfigError::ZeroOwnerId)?;
    Ok(Self::with_owner(owner_id))
  }

  pub fn with_owner(owner_id: DiscordId) -> Self {
    Self {
      owner_id,
      // Activation is an explicit local deployment decision. There is no
      // command that can turn this flag on.
      enabled: false,
      guild_id: None,
      control_channel_id: None,
      allow_dm: false,
      prefix: DEFAULT_PREFIX.to_owned(),
      channel_mappings: BTreeMap::new(),
      chat_type_names: BTreeMap::new(),
      deduplicate: true,
      duplicate_ms: 1000,
      embed: false,
      sender: true,
      default_name_avatar: true,
      avatar: None,
      avatar_overrides: BTreeMap::new(),
      cf_prefix: "Duty Finder".to_owned()
    }
  }

  pub fn set_context(&mut self, guild_id: DiscordId, control_channel_id: DiscordId, allow_dm: bool) {
    self.guild_id = Some(guild_id);
    self.control_channel_id = Some(control_channel_id);
    self.allow_dm = allow_dm;
  }

  pub fn set_channel_mapping(&mut self, display_channel: &str, destination: &str) -> Result<bool, ConfigError> {
    validate_label(display_channel)?;
    validate_label(destination)?;
    let changed = self
      .channel_mappings
      .get(display_channel)
      .map_or(true, |current| current != destination);
    self
      .channel_mappings
      .insert(display_channel.to_owned(), destination.to_owned());
    Ok(changed)
  }

  fn unset_channel_mapping(&mut self, display_channel: &str) -> Result<bool, ConfigError> {
    validate_label(display_channel)?;
    Ok(self.channel_mappings.remove(display_channel).is_some())
  }

  fn set_chat_type_name(&mut self, chat_type: &str, name: &str) -> Result<bool, ConfigError> {
    validate_label(chat_type)?;
    validate_label(name)?;
    let changed = self
      .chat_type_names
      .get(chat_type)
      .map_or(true, |current| current != name);
    self.chat_type_names.insert(chat_type.to_owned(), name.to_owned());
    Ok(changed)
  }

  fn unset_chat_type_name(&mut self, chat_type: &str) -> Result<bool, ConfigError> {
    validate_label(chat_type)?;
    Ok(self.chat_type_names.remove(chat_type).is_some())
  }
}

fn validate_label(value: &str) -> Result<(), ConfigError> {
  if value.is_empty() || value.len() > MAX_LABEL_BYTES || value.chars().any(|c| c.is_control()) {
    return Err(ConfigError::InvalidLabel);
  }
  Ok(())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConfigError {
  ZeroOwnerId,
  InvalidPrefix,
  InvalidLabel,
  InvalidDuplicateWindow,
  InvalidAvatar
}

impl fmt::Display for ConfigError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter.write_str(match self {
      Self::ZeroOwnerId => "owner ID must be nonzero",
      Self::InvalidPrefix => "prefix must be nonempty, bounded, and contain no whitespace",
      Self::InvalidLabel => "label is empty, bounded incorrectly, or contains a control character",
      Self::InvalidDuplicateWindow => "duplicate window is outside the supported bound",
      Self::InvalidAvatar => "avatar URL is not an allowed Discord CDN URL"
    })
  }
}

impl std::error::Error for ConfigError {}

/// Identity and moderation flags supplied by the gateway adapter. The core
/// does not inspect message text to establish identity.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuthenticatedMessage {
  pub author_id: DiscordId,
  pub channel_id: DiscordId,
  pub guild_id: Option<DiscordId>,
  pub is_bot: bool,
  pub is_self: bool,
  pub is_webhook: bool,
  pub content: String
}

impl AuthenticatedMessage {
  pub fn new(
    author_id: u64,
    channel_id: u64,
    guild_id: Option<u64>,
    content: impl Into<String>
  ) -> Result<Self, ConfigError> {
    Ok(Self {
      author_id: NonZeroU64::new(author_id).ok_or(ConfigError::ZeroOwnerId)?,
      channel_id: NonZeroU64::new(channel_id).ok_or(ConfigError::ZeroOwnerId)?,
      guild_id: match guild_id {
        Some(id) => Some(NonZeroU64::new(id).ok_or(ConfigError::ZeroOwnerId)?),
        None => None
      },
      is_bot: false,
      is_self: false,
      is_webhook: false,
      content: content.into()
    })
  }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DenialReason {
  Disabled,
  BotMessage,
  SelfMessage,
  WebhookMessage,
  WrongContext,
  NotOwner
}

pub fn admit_message(config: &BotConfig, message: &AuthenticatedMessage) -> Result<(), DenialReason> {
  if !config.enabled {
    return Err(DenialReason::Disabled);
  }
  if message.is_bot {
    return Err(DenialReason::BotMessage);
  }
  if message.is_self {
    return Err(DenialReason::SelfMessage);
  }
  if message.is_webhook {
    return Err(DenialReason::WebhookMessage);
  }
  let in_guild_control = message.guild_id.is_some() &&
    config.guild_id == message.guild_id &&
    config.control_channel_id == Some(message.channel_id);
  let authorized_dm = message.guild_id.is_none() && config.allow_dm;
  if !in_guild_control && !authorized_dm {
    return Err(DenialReason::WrongContext);
  }
  Ok(())
}

/// Convenience entry point for callers that keep configuration separately
/// from the processor object.
pub fn process_command(config: &mut BotConfig, message: &AuthenticatedMessage) -> CommandOutcome {
  let mut processor = CommandProcessor::new(config.clone());
  let outcome = processor.process(message);
  *config = processor.config;
  outcome
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CommandName {
  SetChannel,
  UnsetChannel,
  ListChannel,
  SetPrefix,
  UnsetPrefix,
  SetChatTypeName,
  UnsetChatTypeName,
  SetDuplicateMs,
  ToggleDf,
  ToggleEmbed,
  ToggleDefaultNameAvatar,
  ToggleSender,
  SetCfPrefix,
  SetAvatar,
  UnsetAvatar,
  Help
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParsedCommand {
  pub name: CommandName,
  pub args: Vec<String>
}

pub fn parse_command(content: &str, prefix: &str) -> Option<ParsedCommand> {
  if prefix.is_empty() || content.len() > MAX_COMMAND_BYTES || !content.starts_with(prefix) {
    return None;
  }
  let mut words = content[prefix.len()..].split_whitespace();
  let name = match words.next()?.to_ascii_lowercase().as_str() {
    "setchannel" => CommandName::SetChannel,
    "unsetchannel" => CommandName::UnsetChannel,
    "listchannel" => CommandName::ListChannel,
    "setprefix" => CommandName::SetPrefix,
    "unsetprefix" => CommandName::UnsetPrefix,
    "setchattypename" => CommandName::SetChatTypeName,
    "unsetchattypename" => CommandName::UnsetChatTypeName,
    "setduplicatems" => CommandName::SetDuplicateMs,
    "toggledf" => CommandName::ToggleDf,
    "toggleembed" => CommandName::ToggleEmbed,
    "toggledefaultnameavatar" => CommandName::ToggleDefaultNameAvatar,
    "togglesender" => CommandName::ToggleSender,
    "setcfprefix" => CommandName::SetCfPrefix,
    "setavatar" => CommandName::SetAvatar,
    "unsetavatar" => CommandName::UnsetAvatar,
    "help" => CommandName::Help,
    _ => return None
  };
  Some(ParsedCommand {
    name,
    args: words.map(str::to_owned).collect()
  })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConfigField {
  Channel,
  Prefix,
  ChatTypeName,
  DuplicateMs,
  Embed,
  DefaultNameAvatar,
  Sender,
  CfPrefix,
  Avatar
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CommandEffect {
  ConfigurationChanged { field: ConfigField }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BotResponse {
  pub content: String
}

impl BotResponse {
  fn new(content: impl Into<String>) -> Self {
    Self {
      content: content.into()
    }
  }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CommandOutcome {
  Mutation {
    command: CommandName,
    changed: bool,
    response: Option<BotResponse>,
    effect: Option<CommandEffect>
  },
  Response {
    response: BotResponse
  },
  Denied(DenialReason),
  NoOp {
    command: Option<CommandName>,
    response: Option<BotResponse>
  }
}

impl CommandOutcome {
  pub fn is_denied(&self) -> bool {
    matches!(self, Self::Denied(_))
  }
  pub fn is_mutation(&self) -> bool {
    matches!(self, Self::Mutation { .. })
  }
}

pub struct CommandProcessor {
  config: BotConfig
}

impl CommandProcessor {
  pub fn new(config: BotConfig) -> Self {
    Self { config }
  }
  pub fn config(&self) -> &BotConfig {
    &self.config
  }
  pub fn config_mut(&mut self) -> &mut BotConfig {
    &mut self.config
  }

  pub fn process(&mut self, message: &AuthenticatedMessage) -> CommandOutcome {
    if let Err(reason) = admit_message(&self.config, message) {
      return CommandOutcome::Denied(reason);
    }
    let Some(command) = parse_command(&message.content, &self.config.prefix) else {
      return CommandOutcome::NoOp {
        command: None,
        response: None
      };
    };
    // Keep the upstream owner-gated command boundary for administrative
    // commands, even where this offline core returns a no-op (toggledf).
    let owner_command = !matches!(command.name, CommandName::Help);
    if owner_command && message.author_id != self.config.owner_id {
      return CommandOutcome::Denied(DenialReason::NotOwner);
    }
    self.apply(command)
  }

  fn apply(&mut self, parsed: ParsedCommand) -> CommandOutcome {
    let command = parsed.name.clone();
    let args = parsed.args;
    let mutation = |changed: bool, field: ConfigField| CommandOutcome::Mutation {
      command: command.clone(),
      changed,
      response: None,
      effect: changed.then_some(CommandEffect::ConfigurationChanged { field })
    };
    match command {
      CommandName::Help => CommandOutcome::Response {
        response: BotResponse::new(help_text())
      },
      CommandName::ListChannel => {
        let content = self
          .config
          .channel_mappings
          .iter()
          .map(|(source, target)| format!("{source}={target}"))
          .collect::<Vec<_>>()
          .join("\n");
        CommandOutcome::Response {
          response: BotResponse::new(content)
        }
      }
      CommandName::ToggleDf => CommandOutcome::NoOp {
        command: Some(CommandName::ToggleDf),
        response: Some(BotResponse::new("duty-finder source unavailable; no change"))
      },
      CommandName::SetChannel if args.len() == 2 => match self.config.set_channel_mapping(&args[0], &args[1]) {
        Ok(changed) => mutation(changed, ConfigField::Channel),
        Err(_) => CommandOutcome::NoOp {
          command: Some(command),
          response: None
        }
      },
      CommandName::UnsetChannel if args.len() == 1 => match self.config.unset_channel_mapping(&args[0]) {
        Ok(changed) => mutation(changed, ConfigField::Channel),
        Err(_) => CommandOutcome::NoOp {
          command: Some(command),
          response: None
        }
      },
      CommandName::SetPrefix if args.len() == 1 => {
        if valid_prefix(&args[0]) {
          let changed = self.config.prefix != args[0];
          self.config.prefix = args[0].clone();
          mutation(changed, ConfigField::Prefix)
        } else {
          CommandOutcome::NoOp {
            command: Some(command),
            response: None
          }
        }
      }
      CommandName::UnsetPrefix if args.is_empty() => {
        let changed = self.config.prefix != DEFAULT_PREFIX;
        self.config.prefix = DEFAULT_PREFIX.to_owned();
        mutation(changed, ConfigField::Prefix)
      }
      CommandName::SetChatTypeName if args.len() == 2 => match self.config.set_chat_type_name(&args[0], &args[1]) {
        Ok(changed) => mutation(changed, ConfigField::ChatTypeName),
        Err(_) => CommandOutcome::NoOp {
          command: Some(command),
          response: None
        }
      },
      CommandName::UnsetChatTypeName if args.len() == 1 => match self.config.unset_chat_type_name(&args[0]) {
        Ok(changed) => mutation(changed, ConfigField::ChatTypeName),
        Err(_) => CommandOutcome::NoOp {
          command: Some(command),
          response: None
        }
      },
      CommandName::SetDuplicateMs if args.len() == 1 => match args[0].parse::<u64>() {
        Ok(value) if value <= 86_400_000 => {
          let changed = self.config.duplicate_ms != value || self.config.deduplicate != (value != 0);
          self.config.duplicate_ms = value;
          // Zero is the persisted, explicit off state for the duplicate
          // filter; a positive window enables it again.
          self.config.deduplicate = value != 0;
          mutation(changed, ConfigField::DuplicateMs)
        }
        _ => CommandOutcome::NoOp {
          command: Some(command),
          response: None
        }
      },
      CommandName::ToggleEmbed if args.is_empty() => {
        self.config.embed = !self.config.embed;
        mutation(true, ConfigField::Embed)
      }
      CommandName::ToggleDefaultNameAvatar if args.is_empty() => {
        self.config.default_name_avatar = !self.config.default_name_avatar;
        mutation(true, ConfigField::DefaultNameAvatar)
      }
      CommandName::ToggleSender if args.is_empty() => {
        self.config.sender = !self.config.sender;
        mutation(true, ConfigField::Sender)
      }
      CommandName::SetCfPrefix if args.len() == 1 && validate_label(&args[0]).is_ok() => {
        let changed = self.config.cf_prefix != args[0];
        self.config.cf_prefix = args[0].clone();
        mutation(changed, ConfigField::CfPrefix)
      }
      CommandName::SetAvatar if args.len() == 1 || args.len() == 2 => {
        let (key, value) = if args.len() == 1 {
          (None, &args[0])
        } else {
          (Some(args[0].as_str()), &args[1])
        };
        let Ok(avatar) = AvatarUrl::parse(value) else {
          return CommandOutcome::NoOp {
            command: Some(command),
            response: None
          };
        };
        if let Some(key) = key {
          if validate_label(key).is_err() {
            return CommandOutcome::NoOp {
              command: Some(command),
              response: None
            };
          }
          let changed = self.config.avatar_overrides.get(key) != Some(&avatar);
          self.config.avatar_overrides.insert(key.to_owned(), avatar);
          mutation(changed, ConfigField::Avatar)
        } else {
          let changed = self.config.avatar.as_ref() != Some(&avatar);
          self.config.avatar = Some(avatar);
          mutation(changed, ConfigField::Avatar)
        }
      }
      CommandName::UnsetAvatar if args.is_empty() || args.len() == 1 => {
        if let Some(key) = args.first() {
          if validate_label(key).is_err() {
            return CommandOutcome::NoOp {
              command: Some(command),
              response: None
            };
          }
          let changed = self.config.avatar_overrides.remove(key).is_some();
          mutation(changed, ConfigField::Avatar)
        } else {
          let changed = self.config.avatar.take().is_some();
          mutation(changed, ConfigField::Avatar)
        }
      }
      _ => CommandOutcome::NoOp {
        command: Some(command),
        response: None
      }
    }
  }
}

fn valid_prefix(prefix: &str) -> bool {
  !prefix.is_empty() && prefix.len() <= MAX_PREFIX_BYTES && !prefix.chars().any(|c| c.is_whitespace() || c.is_control())
}

fn help_text() -> String {
  "setchannel unsetchannel listchannel setprefix unsetprefix setchattypename unsetchattypename setduplicatems toggledf toggleembed toggledefaultnameavatar togglesender setcfprefix setavatar unsetavatar help".to_owned()
}

/// The four owned strings in `game.chat` v1. `display_channel` remains opaque;
/// this type intentionally has no world, duty, retainer, or inferred kind.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GameChatEventV1 {
  pub source: String,
  pub display_channel: String,
  pub sender: String,
  pub text: String
}

impl GameChatEventV1 {
  pub fn new(
    source: impl Into<String>,
    display_channel: impl Into<String>,
    sender: impl Into<String>,
    text: impl Into<String>
  ) -> Self {
    Self {
      source: source.into(),
      display_channel: display_channel.into(),
      sender: sender.into(),
      text: text.into()
    }
  }
  pub fn channel(&self) -> &str {
    &self.display_channel
  }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FormattedWebhook {
  pub destination_label: String,
  pub content: String,
  pub embed: bool,
  pub default_name_avatar: bool,
  pub avatar: Option<AvatarUrl>,
  payload: Vec<u8>
}

impl FormattedWebhook {
  pub fn payload_json(&self) -> &[u8] {
    &self.payload
  }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FormatError {
  FieldTooLarge,
  EmptyText,
  Json
}

#[derive(Serialize)]
struct SafeWebhookPayload<'a> {
  content: &'a str,
  allowed_mentions: AllowedMentions
}

#[derive(Serialize)]
struct AllowedMentions {
  parse: &'static [&'static str]
}

pub fn format_game_chat(config: &BotConfig, event: GameChatEventV1) -> Result<Option<FormattedWebhook>, FormatError> {
  if !config.enabled {
    return Ok(None);
  }
  if event.text.is_empty() {
    return Err(FormatError::EmptyText);
  }
  if [&event.source, &event.display_channel, &event.sender, &event.text]
    .iter()
    .any(|value| value.len() > MAX_EVENT_FIELD_BYTES)
  {
    return Err(FormatError::FieldTooLarge);
  }
  let Some(destination_label) = config.channel_mappings.get(&event.display_channel) else {
    return Ok(None);
  };
  let prefix = if config.sender && !event.sender.is_empty() {
    format!("{}: ", event.sender)
  } else {
    String::new()
  };
  let content = truncate_utf8(&format!("{prefix}{}", event.text), MAX_WEBHOOK_CONTENT_BYTES);
  let payload = serde_json::to_vec(&SafeWebhookPayload {
    content: &content,
    allowed_mentions: AllowedMentions { parse: &[] }
  })
  .map_err(|_| FormatError::Json)?;
  Ok(Some(FormattedWebhook {
    destination_label: destination_label.clone(),
    content,
    embed: config.embed,
    default_name_avatar: config.default_name_avatar,
    avatar: config
      .avatar_overrides
      .get(&event.display_channel)
      .cloned()
      .or_else(|| config.avatar.clone()),
    payload
  }))
}

fn truncate_utf8(value: &str, max_bytes: usize) -> String {
  if value.len() <= max_bytes {
    return value.to_owned();
  }
  let mut end = max_bytes;
  while !value.is_char_boundary(end) {
    end -= 1;
  }
  value[..end].to_owned()
}

pub trait Clock {
  fn now_ms(&self) -> u64;
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
  fn now_ms(&self) -> u64 {
    SystemTime::now()
      .duration_since(UNIX_EPOCH)
      .map(|duration| duration.as_millis() as u64)
      .unwrap_or(0)
  }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ManualClock {
  now: u64
}

impl ManualClock {
  pub fn new(now: u64) -> Self {
    Self { now }
  }
  pub fn set(&mut self, now: u64) {
    self.now = now;
  }
  pub fn advance(&mut self, amount: u64) {
    self.now = self.now.saturating_add(amount);
  }
}

impl Clock for ManualClock {
  fn now_ms(&self) -> u64 {
    self.now
  }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReceiveResult {
  Accepted,
  Duplicate,
  DroppedOverflow,
  Disabled,
  Unroutable,
  TooLarge
}

struct SeenEvent {
  key: GameChatEventV1,
  at: u64
}

/// Bounded receiver and duplicate filter. It stores only owned events and
/// never invokes a transport.
pub struct ChatReceiver<C: Clock> {
  config: BotConfig,
  clock: C,
  queue: VecDeque<GameChatEventV1>,
  queue_bytes: usize,
  seen: VecDeque<SeenEvent>,
  max_events: usize,
  max_bytes: usize
}

impl<C: Clock> ChatReceiver<C> {
  pub fn new(config: BotConfig, clock: C, max_events: usize, max_bytes: usize) -> Result<Self, ConfigError> {
    if max_events == 0 || max_bytes == 0 {
      return Err(ConfigError::InvalidLabel);
    }
    Ok(Self {
      config,
      clock,
      queue: VecDeque::with_capacity(max_events),
      queue_bytes: 0,
      seen: VecDeque::with_capacity(max_events),
      max_events,
      max_bytes
    })
  }

  pub fn receive(&mut self, event: GameChatEventV1) -> ReceiveResult {
    if !self.config.enabled {
      return ReceiveResult::Disabled;
    }
    if !self.config.channel_mappings.contains_key(&event.display_channel) {
      return ReceiveResult::Unroutable;
    }
    let size = event
      .source
      .len()
      .saturating_add(event.display_channel.len())
      .saturating_add(event.sender.len())
      .saturating_add(event.text.len());
    if [&event.source, &event.display_channel, &event.sender, &event.text]
      .iter()
      .any(|field| field.len() > MAX_EVENT_FIELD_BYTES) ||
      size > self.max_bytes
    {
      return ReceiveResult::TooLarge;
    }
    let now = self.clock.now_ms();
    self
      .seen
      .retain(|entry| now.saturating_sub(entry.at) <= self.config.duplicate_ms);
    // Keep fields structurally separate. A delimiter-concatenated key would
    // allow distinct events containing that delimiter to collide.
    let key = event.clone();
    if self.config.deduplicate && self.seen.iter().any(|entry| entry.key == key) {
      return ReceiveResult::Duplicate;
    }
    if self.queue.len() >= self.max_events || self.queue_bytes.saturating_add(size) > self.max_bytes {
      return ReceiveResult::DroppedOverflow;
    }
    self.queue_bytes += size;
    self.queue.push_back(event);
    if self.config.deduplicate {
      self.seen.push_back(SeenEvent { key, at: now });
      while self.seen.len() > self.max_events {
        self.seen.pop_front();
      }
    }
    ReceiveResult::Accepted
  }

  pub fn pop(&mut self) -> Option<GameChatEventV1> {
    let event = self.queue.pop_front()?;
    self.queue_bytes = self
      .queue_bytes
      .saturating_sub(event.source.len() + event.display_channel.len() + event.sender.len() + event.text.len());
    Some(event)
  }
  pub fn len(&self) -> usize {
    self.queue.len()
  }
  pub fn is_empty(&self) -> bool {
    self.queue.is_empty()
  }
  pub fn clock_mut(&mut self) -> &mut C {
    &mut self.clock
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use serde_json::Value;

  fn configured() -> BotConfig {
    let mut config = BotConfig::new(42).unwrap();
    config.enabled = true;
    config.set_context(7.try_into().unwrap(), 8.try_into().unwrap(), false);
    config.set_channel_mapping("一般", "primary").unwrap();
    config
  }

  fn message(author: u64, channel: u64, content: &str) -> AuthenticatedMessage {
    AuthenticatedMessage::new(author, channel, Some(7), content).unwrap()
  }

  #[test]
  fn owner_toggle_sender_formats_exact_unicode_safe_json() {
    let mut processor = CommandProcessor::new(configured());
    let before = processor.config().clone();
    assert!(processor.process(&message(42, 8, "!togglesender")).is_mutation());
    assert!(!processor.config().sender);
    let event = GameChatEventV1::new("fixture.chat", "一般", "Élodie", "こんにちは 🌙 @everyone");
    let formatted = format_game_chat(processor.config(), event).unwrap().unwrap();
    assert_eq!(formatted.content, "こんにちは 🌙 @everyone");
    assert_eq!(formatted.destination_label, "primary");
    let value: Value = serde_json::from_slice(formatted.payload_json()).unwrap();
    assert_eq!(value["content"], "こんにちは 🌙 @everyone");
    assert_eq!(value["allowed_mentions"]["parse"], Value::Array(Vec::new()));
    assert_eq!(
      formatted.payload_json(),
      "{\"content\":\"こんにちは 🌙 @everyone\",\"allowed_mentions\":{\"parse\":[]}}".as_bytes()
    );
    let mut flipped = processor.config().clone();
    flipped.sender = true;
    let flipped_payload = format_game_chat(
      &flipped,
      GameChatEventV1::new("fixture.chat", "一般", "Élodie", "こんにちは 🌙 @everyone")
    )
    .unwrap()
    .unwrap();
    assert_ne!(formatted.payload_json(), flipped_payload.payload_json());
    let marker = before.sender && !processor.config().sender;
    assert!(marker);
  }

  #[test]
  fn new_channel_mapping_reports_change_and_repeated_value_is_noop() {
    let mut processor = CommandProcessor::new(configured());
    let first = processor.process(&message(42, 8, "!setchannel 新規 primary"));
    assert!(matches!(
      first,
      CommandOutcome::Mutation {
        changed: true,
        effect: Some(CommandEffect::ConfigurationChanged {
          field: ConfigField::Channel
        }),
        ..
      }
    ));
    assert_eq!(
      processor.config().channel_mappings.get("新規"),
      Some(&"primary".to_owned())
    );
    let repeated = processor.process(&message(42, 8, "!setchannel 新規 primary"));
    assert!(matches!(
      repeated,
      CommandOutcome::Mutation {
        changed: false,
        effect: None,
        ..
      }
    ));
    assert_eq!(
      processor.config().channel_mappings.get("新規"),
      Some(&"primary".to_owned())
    );
  }

  #[test]
  fn default_config_is_inactive_and_control_channel_does_not_authorize_dm() {
    let config = BotConfig::new(42).unwrap();
    assert!(!config.enabled);
    let mut processor = CommandProcessor::new(config.clone());
    let guild_message = message(42, 8, "!help");
    assert_eq!(
      processor.process(&guild_message),
      CommandOutcome::Denied(DenialReason::Disabled)
    );
    assert_eq!(
      format_game_chat(&config, GameChatEventV1::new("s", "一般", "n", "text")),
      Ok(None)
    );
    let receiver = ChatReceiver::new(config, ManualClock::new(0), 2, 100).unwrap();
    assert_eq!(receiver.config.enabled, false);

    let mut enabled = configured();
    enabled.allow_dm = false;
    let mut dm_processor = CommandProcessor::new(enabled);
    let dm = AuthenticatedMessage::new(42, 8, None, "!help").unwrap();
    assert_eq!(
      dm_processor.process(&dm),
      CommandOutcome::Denied(DenialReason::WrongContext)
    );
  }

  #[test]
  fn denial_paths_do_not_mutate_config_and_body_cannot_spoof_identity() {
    for (flags, author, channel, guild) in [
      ((true, false, false), 42, 8, Some(7)),
      ((false, true, false), 42, 8, Some(7)),
      ((false, false, true), 42, 8, Some(7)),
      ((false, false, false), 99, 8, Some(7)),
      ((false, false, false), 42, 99, Some(7)),
      ((false, false, false), 42, 8, Some(9))
    ] {
      let mut processor = CommandProcessor::new(configured());
      let before = processor.config().clone();
      let mut msg = AuthenticatedMessage::new(author, channel, guild, "!togglesender author=42").unwrap();
      msg.is_bot = flags.0;
      msg.is_self = flags.1;
      msg.is_webhook = flags.2;
      assert!(processor.process(&msg).is_denied());
      assert_eq!(processor.config(), &before);
    }
  }

  #[test]
  fn avatar_validation_rejects_private_userinfo_and_non_discord_hosts() {
    for value in [
      "https://127.0.0.1/avatar.png",
      "https://user:pass@cdn.discordapp.com/avatar.png",
      "https://cdn.discordapp.com.evil.invalid/avatar.png",
      "http://cdn.discordapp.com/avatar.png",
      "https://cdn.discordapp.com",
      "https://cdn.discordapp.com/avatar.png?size=1024",
      "https://cdn.discordapp.com/avatar.png#fragment"
    ] {
      assert!(AvatarUrl::parse(value).is_err(), "accepted {value}");
    }
    assert!(AvatarUrl::parse("https://cdn.discordapp.com/avatars/1/a.png").is_ok());
  }

  #[test]
  fn receiver_is_bounded_and_deduplicates_with_injected_clock() {
    let clock = ManualClock::new(10);
    let mut receiver = ChatReceiver::new(configured(), clock, 1, 1000).unwrap();
    let event = GameChatEventV1::new("s", "一般", "n", "text");
    assert_eq!(receiver.receive(event.clone()), ReceiveResult::Accepted);
    assert_eq!(receiver.receive(event.clone()), ReceiveResult::Duplicate);
    assert_eq!(
      receiver.receive(GameChatEventV1::new("s", "一般", "n", "other")),
      ReceiveResult::DroppedOverflow
    );
    assert_eq!(receiver.len(), 1);
  }
}
