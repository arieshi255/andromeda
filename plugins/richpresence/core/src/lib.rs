//! AGPL Rich Presence policy core.
//!
//! This crate is deliberately an offline/pure policy boundary. It owns copied
//! snapshots supplied by a future adapter; it never follows native pointers,
//! queries game services, or invents a fallback live state. Unknown input is
//! represented explicitly and stale/ambiguous snapshots clear presence.

use std::fmt;

use andromeda_richpresence_transport::{Activity, Assets, Party, Timestamps};
use serde::{Deserialize, Serialize};

pub const CONFIG_VERSION: u32 = 1;
pub const SNAPSHOT_VERSION: u16 = 1;
pub const MAX_TEMPLATE_BYTES: usize = 512;
pub const MAX_RENDERED_BYTES: usize = 1024;
/// Discord's Rich Presence limit for each details/state/asset-text field.
/// Discord's C# clients use `String.Length`, so this is counted as UTF-16
/// code units rather than UTF-8 bytes or Unicode scalar values.
pub const DISCORD_FIELD_MAX_UTF16_UNITS: usize = 128;
/// Compatibility alias for callers that used the original bound name. The
/// value is UTF-16 units, not Rust `char` count.
pub const DISCORD_FIELD_MAX_CHARS: usize = DISCORD_FIELD_MAX_UTF16_UNITS;
pub const AVAILABLE_TAGS: &[&str] = &[
  "playername",
  "fc",
  "world",
  "homeworld",
  "dc",
  "ward",
  "instance",
  "job",
  "level",
  "location",
  "status"
];

/// A value supplied by the adapter, with absence kept distinct from a zero
/// value or `false`.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum Known<T> {
  Known(T),
  Unknown(UnknownReason)
}

pub type Field<T> = Known<T>;

impl<T> Known<T> {
  pub const fn known(value: T) -> Self {
    Self::Known(value)
  }

  pub const fn unknown(reason: UnknownReason) -> Self {
    Self::Unknown(reason)
  }

  pub const fn as_ref(&self) -> Known<&T> {
    match self {
      Self::Known(value) => Known::Known(value),
      Self::Unknown(reason) => Known::Unknown(*reason)
    }
  }
}

impl<T> Default for Known<T> {
  fn default() -> Self {
    Self::Unknown(UnknownReason::NotReady)
  }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum UnknownReason {
  NotReady,
  Stale,
  Unavailable,
  OmittedInDuty,
  Disconnected,
  Redacted,
  Invalid
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Continuity {
  /// Adapter-owned generation. It must change when the native copied-state
  /// producer starts a new session or character context.
  pub generation: u64,
  /// An adapter-owned character identity. No native layout is assumed here.
  pub character: Field<u64>
}

impl Continuity {
  pub fn new(generation: u64, character: Field<u64>) -> Self {
    Self { generation, character }
  }
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct PlayerSnapshot {
  pub player_name: Field<String>,
  pub fc_tag: Field<Option<String>>,
  pub current_world: Field<String>,
  pub home_world: Field<String>,
  pub data_center: Field<String>,
  pub territory: Field<String>,
  pub territory_loading_image_id: Field<u32>,
  pub ward: Field<i32>,
  pub instance: Field<u32>,
  pub class_job_id: Field<u32>,
  pub class_job: Field<String>,
  pub class_job_abbreviation: Field<String>,
  pub level: Field<i32>,
  /// This is the event/territory identity used for timestamp resets. It is
  /// separate from display territory because housing can remap display data.
  pub zone_id: Field<u32>
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct StatusSnapshot {
  pub afk: Field<bool>,
  pub watching_cutscene: Field<bool>,
  pub status_name: Field<String>
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct PartySnapshot {
  pub in_party: Field<bool>,
  pub in_duty: Field<bool>,
  pub cross_realm: Field<bool>,
  pub size: Field<i32>,
  pub max_size: Field<i32>,
  /// This must be a source-backed, already-hashed party identifier.
  pub hashed_id: Field<String>
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum SessionMode {
  Menu,
  LoginQueue {
    position: Field<i32>,
    estimate_seconds: Field<i64>
  },
  InGame
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct PresenceSnapshot {
  pub version: u16,
  pub sequence: u64,
  pub captured_at: Field<i64>,
  pub continuity: Continuity,
  pub mode: Field<SessionMode>,
  pub player: PlayerSnapshot,
  pub status: StatusSnapshot,
  pub party: PartySnapshot
}

impl PresenceSnapshot {
  /// Constructs the pre-first-sample state. This is intentionally not a menu
  /// snapshot: no activity can be emitted from it.
  pub fn not_ready(sequence: u64, captured_at: i64, continuity: Continuity) -> Self {
    Self {
      version: SNAPSHOT_VERSION,
      sequence,
      captured_at: Field::Known(captured_at),
      continuity,
      mode: Field::Unknown(UnknownReason::NotReady),
      player: PlayerSnapshot::default(),
      status: StatusSnapshot::default(),
      party: PartySnapshot::default()
    }
  }

  pub fn is_fresh(&self, now: i64, max_age_seconds: i64) -> bool {
    if self.version != SNAPSHOT_VERSION || self.sequence == 0 || max_age_seconds < 0 {
      return false;
    }
    let Field::Known(captured_at) = self.captured_at else {
      return false;
    };
    captured_at <= now && now.saturating_sub(captured_at) <= max_age_seconds
  }
}

impl Default for PresenceSnapshot {
  fn default() -> Self {
    Self::not_ready(0, 0, Continuity::new(0, Field::Unknown(UnknownReason::NotReady)))
  }
}

/// Versioned user configuration. Consent is deliberately disabled when a
/// field is absent from a decoded config.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Config {
  #[serde(default = "default_config_version")]
  pub version: u32,
  #[serde(default)]
  pub consent_granted: bool,
  #[serde(default = "default_detail")]
  pub detail_template: String,
  #[serde(default = "default_state")]
  pub state_template: String,
  #[serde(default = "default_small_image_text")]
  pub small_image_text_template: String,
  #[serde(default = "default_large_image_text")]
  pub large_image_text_template: String,
  #[serde(default = "default_true")]
  pub display_timestamp: bool,
  #[serde(default = "default_true")]
  pub show_login_queue_position: bool,
  #[serde(default = "default_true")]
  pub reset_time_when_changing_zones: bool,
  #[serde(default = "default_true")]
  pub abbreviate_job: bool,
  #[serde(default = "default_true")]
  pub show_job_icon: bool,
  #[serde(default = "default_true")]
  pub show_party_data: bool,
  #[serde(default = "default_true")]
  pub show_afk: bool,
  #[serde(default)]
  pub hide_entirely_when_afk: bool,
  #[serde(default)]
  pub hide_in_cutscene: bool,
  #[serde(default = "default_snapshot_max_age")]
  pub snapshot_max_age_seconds: i64
}

const fn default_config_version() -> u32 {
  CONFIG_VERSION
}
fn default_detail() -> String {
  "{playername} {fc}".to_owned()
}
fn default_state() -> String {
  "{world}".to_owned()
}
fn default_small_image_text() -> String {
  "{job} Lv. {level}".to_owned()
}
fn default_large_image_text() -> String {
  "{location} {ward}".to_owned()
}
const fn default_true() -> bool {
  true
}
const fn default_snapshot_max_age() -> i64 {
  5
}

impl Default for Config {
  fn default() -> Self {
    Self {
      version: CONFIG_VERSION,
      consent_granted: false,
      detail_template: default_detail(),
      state_template: default_state(),
      small_image_text_template: default_small_image_text(),
      large_image_text_template: default_large_image_text(),
      display_timestamp: true,
      show_login_queue_position: true,
      reset_time_when_changing_zones: true,
      abbreviate_job: true,
      show_job_icon: true,
      show_party_data: true,
      show_afk: true,
      hide_entirely_when_afk: false,
      hide_in_cutscene: false,
      snapshot_max_age_seconds: default_snapshot_max_age()
    }
  }
}

impl Config {
  pub fn validate(&self) -> Result<(), ConfigError> {
    if self.version != CONFIG_VERSION {
      return Err(ConfigError::UnsupportedVersion(self.version));
    }
    if self.snapshot_max_age_seconds < 0 {
      return Err(ConfigError::Invalid("snapshot_max_age_seconds must not be negative"));
    }
    for template in [
      &self.detail_template,
      &self.state_template,
      &self.small_image_text_template,
      &self.large_image_text_template
    ] {
      validate_template(template)?;
    }
    Ok(())
  }

  pub fn from_json(input: &str) -> Result<Self, ConfigError> {
    let config: Self = serde_json::from_str(input).map_err(|error| ConfigError::Json(error.to_string()))?;
    config.validate()?;
    Ok(config)
  }

  pub fn to_json(&self) -> Result<String, ConfigError> {
    self.validate()?;
    serde_json::to_string_pretty(self).map_err(|error| ConfigError::Json(error.to_string()))
  }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConfigError {
  UnsupportedVersion(u32),
  Invalid(&'static str),
  Template(TemplateError),
  Json(String)
}

impl fmt::Display for ConfigError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::UnsupportedVersion(version) => write!(f, "unsupported rich presence config version {version}"),
      Self::Invalid(message) => f.write_str(message),
      Self::Template(error) => error.fmt(f),
      Self::Json(message) => write!(f, "config JSON error: {message}")
    }
  }
}

impl std::error::Error for ConfigError {}

impl From<TemplateError> for ConfigError {
  fn from(error: TemplateError) -> Self {
    Self::Template(error)
  }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TemplateError {
  TooLong { actual: usize, maximum: usize },
  UnclosedTag,
  UnknownTag(String),
  RenderedTooLong { actual: usize, maximum: usize }
}

impl fmt::Display for TemplateError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::TooLong { actual, maximum } => write!(f, "template is {actual} bytes; maximum is {maximum}"),
      Self::UnclosedTag => f.write_str("template contains an unclosed tag"),
      Self::UnknownTag(tag) => write!(f, "unknown rich presence tag {tag:?}"),
      Self::RenderedTooLong { actual, maximum } => {
        write!(f, "rendered template is {actual} bytes; maximum is {maximum}")
      }
    }
  }
}

impl std::error::Error for TemplateError {}

pub fn validate_template(template: &str) -> Result<(), TemplateError> {
  if template.len() > MAX_TEMPLATE_BYTES {
    return Err(TemplateError::TooLong {
      actual: template.len(),
      maximum: MAX_TEMPLATE_BYTES
    });
  }
  let mut rest = template;
  while let Some(open) = rest.find('{') {
    let after_open = &rest[open + 1..];
    let Some(close) = after_open.find('}') else {
      return Err(TemplateError::UnclosedTag);
    };
    let tag = &after_open[..close];
    if !AVAILABLE_TAGS.iter().any(|known| *known == tag.to_ascii_lowercase()) {
      return Err(TemplateError::UnknownTag(tag.to_owned()));
    }
    rest = &after_open[close + 1..];
  }
  Ok(())
}

fn render_template<F>(template: &str, mut resolve: F) -> Result<String, TemplateError>
where
  F: FnMut(&str) -> Result<String, TemplateError>
{
  validate_template(template)?;
  let mut output = String::with_capacity(template.len());
  let mut rest = template;
  while let Some(open) = rest.find('{') {
    output.push_str(&rest[..open]);
    let after_open = &rest[open + 1..];
    let close = after_open.find('}').expect("validated template has a closing brace");
    output.push_str(&resolve(&after_open[..close].to_ascii_lowercase())?);
    rest = &after_open[close + 1..];
  }
  output.push_str(rest);
  if output.len() > MAX_RENDERED_BYTES {
    return Err(TemplateError::RenderedTooLong {
      actual: output.len(),
      maximum: MAX_RENDERED_BYTES
    });
  }
  Ok(output)
}

fn render_value<F>(template: &str, resolve: F) -> Result<String, Policy>
where
  F: FnMut(&str) -> Result<String, TemplateError>
{
  match render_template(template, resolve) {
    Ok(value) => Ok(value),
    Err(TemplateError::UnknownTag(_)) => Err(Policy::Clear(ClearReason::UnknownSnapshot)),
    Err(error) => Err(Policy::Error(PolicyError::Template(error)))
  }
}

/// The transport activity is the complete outbound value. In particular,
/// party is stored on `Activity` itself so the transport serializer cannot
/// accidentally discard it.
pub type OutboundActivity = Activity;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ClearReason {
  ConsentRequired,
  NotReady,
  StaleSnapshot,
  UnknownSnapshot,
  HiddenAfk,
  HiddenCutscene,
  InvalidConfiguration
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ActivityField {
  Details,
  State,
  LargeImageText,
  SmallImageText
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PolicyError {
  InvalidConfiguration,
  Template(TemplateError),
  FieldLimitExceeded {
    field: ActivityField,
    characters: usize,
    maximum: usize
  }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Policy {
  Clear(ClearReason),
  Activity(OutboundActivity),
  Error(PolicyError)
}

#[derive(Clone, Debug)]
struct FcCache {
  continuity: Continuity,
  value: String
}

/// Stateful only for deterministic continuity/timestamp policy. It does not
/// own or fetch live game state.
#[derive(Clone, Debug, Default)]
pub struct PolicyReducer {
  start_time: Option<i64>,
  last_zone: Option<u32>,
  last_sequence: Option<u64>,
  last_snapshot: Option<PresenceSnapshot>,
  fc_cache: Option<FcCache>,
  upstream_fc_tag: Option<String>
}

impl PolicyReducer {
  pub fn new() -> Self {
    Self::default()
  }

  /// Bronya-Rand/Dalamud.RichPresence Plugin.UpdatePresence behavior. Its
  /// caller skips absent players and catches collection errors; it has no
  /// snapshot-age, loading-state or sequence watchdog.
  pub fn reduce_upstream(&mut self, config: &Config, snapshot: &PresenceSnapshot, now: i64) -> Policy {
    if !config.consent_granted {
      return Policy::Clear(ClearReason::ConsentRequired);
    }
    if config.validate().is_err() {
      return Policy::Error(PolicyError::InvalidConfiguration);
    }
    if !matches!(snapshot.mode, Field::Known(SessionMode::InGame)) {
      return Policy::Clear(ClearReason::UnknownSnapshot);
    }
    if let Field::Known(Some(tag)) = &snapshot.player.fc_tag {
      self.collect_upstream_fc_tag(Some(tag));
    }
    let mut collected = snapshot.clone();
    collected.player.fc_tag = Field::Known(self.upstream_fc_tag.clone());
    if self.start_time.is_none() {
      self.start_time = Some(now);
    }
    if config.reset_time_when_changing_zones {
      if let Field::Known(zone) = collected.player.zone_id {
        if self.last_zone != Some(zone) {
          self.start_time = Some(now);
        }
        self.last_zone = Some(zone);
      }
    }
    self.build_game(config, &collected, now)
  }

  pub fn collect_upstream_fc_tag(&mut self, tag: Option<&str>) {
    if let Some(tag) = tag.filter(|tag| !tag.is_empty()) {
      self.upstream_fc_tag = Some(tag.to_owned());
    }
  }

  /// SetDefaultPresence on load/logout. Upstream's default has no timestamp;
  /// logout clears the FC cache, not the plugin-load clock/last territory.
  pub fn upstream_menu(&mut self, now: i64) -> OutboundActivity {
    self.upstream_fc_tag = None;
    self.fc_cache = None;
    if self.start_time.is_none() {
      self.start_time = Some(now);
    }
    Activity::new("In Menus").assets(default_assets())
  }

  pub fn reduce(&mut self, config: &Config, snapshot: &PresenceSnapshot, now: i64) -> Policy {
    if !config.consent_granted {
      return Policy::Clear(ClearReason::ConsentRequired);
    }
    if config.validate().is_err() {
      return Policy::Error(PolicyError::InvalidConfiguration);
    }
    if snapshot.sequence == 0 || !snapshot.is_fresh(now, config.snapshot_max_age_seconds) {
      return Policy::Clear(if snapshot.sequence == 0 {
        ClearReason::NotReady
      } else {
        ClearReason::StaleSnapshot
      });
    }
    let Field::Known(mode) = &snapshot.mode else {
      return Policy::Clear(ClearReason::UnknownSnapshot);
    };
    if let Some(last) = self.last_sequence {
      if snapshot.sequence < last || (snapshot.sequence == last && self.last_snapshot.as_ref() != Some(snapshot)) {
        return Policy::Clear(ClearReason::StaleSnapshot);
      }
    }
    let continuity_changed = self
      .last_snapshot
      .as_ref()
      .is_some_and(|last| last.continuity != snapshot.continuity);
    if continuity_changed {
      self.fc_cache = None;
      self.start_time = None;
      self.last_zone = None;
    }
    self.last_sequence = Some(snapshot.sequence);
    self.last_snapshot = Some(snapshot.clone());
    self.sync_continuity(&snapshot.continuity);

    match mode {
      SessionMode::Menu => self.build_menu(config, now),
      SessionMode::LoginQueue {
        position,
        estimate_seconds
      } => self.build_queue(config, position, estimate_seconds, now),
      SessionMode::InGame => self.build_game(config, snapshot, now)
    }
  }

  fn sync_continuity(&mut self, continuity: &Continuity) {
    if let Some(cache) = &self.fc_cache {
      if cache.continuity != *continuity {
        self.fc_cache = None;
      }
    }
  }

  fn timestamp(&mut self, config: &Config, now: i64, zone: &Field<u32>) -> Option<Timestamps> {
    if self.start_time.is_none() {
      self.start_time = Some(now);
      self.last_zone = None;
    }
    if config.reset_time_when_changing_zones {
      if let Field::Known(zone) = zone {
        if self.last_zone.is_some_and(|last| last != *zone) {
          self.start_time = Some(now);
        }
        self.last_zone = Some(*zone);
      }
    }
    config.display_timestamp.then(|| Timestamps {
      start: self.start_time,
      end: None
    })
  }

  fn build_menu(&mut self, config: &Config, now: i64) -> Policy {
    let timestamp = self.timestamp(config, now, &Field::Unknown(UnknownReason::Unavailable));
    finish_activity(base_activity("In menus", None, timestamp, default_assets()))
  }

  fn build_queue(&mut self, config: &Config, position: &Field<i32>, estimate: &Field<i64>, now: i64) -> Policy {
    if !config.show_login_queue_position {
      return self.build_menu(config, now);
    }
    let Field::Known(position) = position else {
      return Policy::Clear(ClearReason::UnknownSnapshot);
    };
    if *position < 0 {
      return Policy::Clear(ClearReason::UnknownSnapshot);
    }
    let state = match estimate {
      Field::Known(seconds) if *seconds >= 1 => Some(format!("Estimated {seconds}s remaining")),
      _ => None
    };
    let timestamp = self.timestamp(config, now, &Field::Unknown(UnknownReason::Unavailable));
    finish_activity(base_activity(
      format!("In login queue ({position})"),
      state,
      timestamp,
      default_assets()
    ))
  }

  fn build_game(&mut self, config: &Config, snapshot: &PresenceSnapshot, now: i64) -> Policy {
    let Field::Known(afk) = snapshot.status.afk else {
      return Policy::Clear(ClearReason::UnknownSnapshot);
    };
    let Field::Known(cutscene) = snapshot.status.watching_cutscene else {
      return Policy::Clear(ClearReason::UnknownSnapshot);
    };
    if cutscene && config.hide_in_cutscene {
      return Policy::Clear(ClearReason::HiddenCutscene);
    }
    if afk && config.hide_entirely_when_afk {
      return Policy::Clear(ClearReason::HiddenAfk);
    }

    match &snapshot.player.fc_tag {
      Field::Known(Some(fc)) if !fc.is_empty() => {
        if matches!(&snapshot.continuity.character, Field::Known(_)) {
          self.fc_cache = Some(FcCache {
            continuity: snapshot.continuity.clone(),
            value: fc.clone()
          });
        }
      }
      Field::Known(Some(_)) | Field::Known(None) => self.fc_cache = None,
      Field::Unknown(_) => {}
    }

    let resolve = |tag: &str, this: &Self| this.resolve_tag(tag, snapshot, config);
    let detail = match render_value(&config.detail_template, |tag| resolve(tag, self)) {
      Ok(value) => value,
      Err(policy) => return policy
    };
    let mut state = match render_value(&config.state_template, |tag| resolve(tag, self)) {
      Ok(value) => value,
      Err(policy) => return policy
    };
    let large_text = match render_value(&config.large_image_text_template, |tag| resolve(tag, self)) {
      Ok(value) => value,
      Err(policy) => return policy
    };
    let small_text = match render_value(&config.small_image_text_template, |tag| resolve(tag, self)) {
      Ok(value) => value,
      Err(policy) => return policy
    };

    let large_id = match snapshot.player.territory_loading_image_id {
      Field::Known(value) => value,
      // The upstream builder uses li_1 as its safe fallback for an absent
      // loading image. Unknown native metadata is not a player identity.
      Field::Unknown(_) => 0
    };
    let job_id = match snapshot.player.class_job_id {
      Field::Known(value) => value,
      Field::Unknown(_) if !config.show_job_icon => 0,
      Field::Unknown(_) => return Policy::Clear(ClearReason::UnknownSnapshot)
    };
    let assets = Assets {
      large_image: Some(if large_id == 0 {
        "li_1".to_owned()
      } else {
        format!("li_{large_id}")
      }),
      large_text: Some(large_text),
      small_image: Some(if config.show_job_icon {
        format!("class_{job_id}")
      } else {
        "class_0".to_owned()
      }),
      small_text: Some(small_text)
    };
    let timestamp = self.timestamp(config, now, &snapshot.player.zone_id);
    let mut party = None;
    if config.show_party_data && matches!(snapshot.party.in_party, Field::Known(true)) {
      if let (Field::Known(size), Field::Known(max_size), Field::Known(id)) = (
        &snapshot.party.size,
        &snapshot.party.max_size,
        &snapshot.party.hashed_id
      ) {
        if *size <= 0 || *max_size <= 0 || *size > *max_size || !is_sha256_hex(id) {
          return Policy::Clear(ClearReason::UnknownSnapshot);
        }
        party = Some(Party::new(id.clone(), *size as u32, *max_size as u32));
        if matches!(snapshot.party.in_duty, Field::Known(true)) {
          state = "In a duty".to_owned();
        }
      } else {
        return Policy::Clear(ClearReason::UnknownSnapshot);
      }
    }
    if afk && config.show_afk {
      let Field::Known(status) = &snapshot.status.status_name else {
        return Policy::Clear(ClearReason::UnknownSnapshot);
      };
      state = status.clone();
      return finish_activity(
        Activity::new(detail)
          .state(state)
          .timestamps_opt(timestamp)
          .assets(Assets {
            small_image: Some("away".to_owned()),
            ..assets
          })
          .party_opt(party)
      );
    }
    finish_activity(
      Activity::new(detail)
        .state(state)
        .timestamps_opt(timestamp)
        .assets(assets)
        .party_opt(party)
    )
  }

  fn resolve_tag(&self, tag: &str, snapshot: &PresenceSnapshot, config: &Config) -> Result<String, TemplateError> {
    let value = match tag {
      "playername" => known_string(&snapshot.player.player_name)?,
      "world" => known_string(&snapshot.player.current_world)?,
      "homeworld" => known_string(&snapshot.player.home_world)?,
      "dc" => known_string(&snapshot.player.data_center)?,
      "location" => known_string(&snapshot.player.territory)?,
      "job" => {
        if config.abbreviate_job {
          known_string(&snapshot.player.class_job_abbreviation)?
        } else {
          known_string(&snapshot.player.class_job)?
        }
      }
      "level" => match &snapshot.player.level {
        Field::Known(level) if *level > 0 => level.to_string(),
        Field::Known(_) => String::new(),
        Field::Unknown(_) => return Err(TemplateError::UnknownTag("unknown level".to_owned()))
      },
      "ward" => match &snapshot.player.ward {
        Field::Known(ward) if *ward >= 0 => format!("Ward {}", ward + 1),
        Field::Known(_) => String::new(),
        Field::Unknown(_) => return Err(TemplateError::UnknownTag("unknown ward".to_owned()))
      },
      "instance" => match &snapshot.player.instance {
        Field::Known(instance) if *instance > 0 => instance.to_string(),
        Field::Known(_) => String::new(),
        Field::Unknown(_) => return Err(TemplateError::UnknownTag("unknown instance".to_owned()))
      },
      "fc" => self.resolve_fc(snapshot)?,
      "status" => known_string(&snapshot.status.status_name)?,
      _ => return Err(TemplateError::UnknownTag(tag.to_owned()))
    };
    Ok(value)
  }

  fn resolve_fc(&self, snapshot: &PresenceSnapshot) -> Result<String, TemplateError> {
    match &snapshot.player.fc_tag {
      Field::Known(Some(tag)) => Ok(format!("«{tag}»")),
      Field::Known(None) => Ok(String::new()),
      Field::Unknown(UnknownReason::OmittedInDuty) => self
        .fc_cache
        .as_ref()
        .filter(|cache| cache.continuity == snapshot.continuity)
        .map(|cache| format!("«{}»", cache.value))
        .ok_or_else(|| TemplateError::UnknownTag("unknown fc".to_owned())),
      Field::Unknown(_) => Err(TemplateError::UnknownTag("unknown fc".to_owned()))
    }
  }
}

fn known_string(value: &Field<String>) -> Result<String, TemplateError> {
  match value {
    Field::Known(value) => Ok(value.clone()),
    Field::Unknown(_) => Err(TemplateError::UnknownTag("unknown value".to_owned()))
  }
}

fn is_sha256_hex(value: &str) -> bool {
  value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn default_assets() -> Assets {
  Assets {
    large_image: Some("li_1".to_owned()),
    large_text: None,
    small_image: Some("class_0".to_owned()),
    small_text: None
  }
}

fn base_activity(
  details: impl Into<String>,
  state: Option<String>,
  timestamps: Option<Timestamps>,
  assets: Assets
) -> Activity {
  let mut activity = Activity::new(details).assets(assets);
  if let Some(state) = state {
    activity = activity.state(state);
  }
  if let Some(timestamps) = timestamps {
    activity = activity.timestamps(timestamps);
  }
  activity
}

fn finish_activity(activity: Activity) -> Policy {
  match validate_activity_fields(&activity) {
    Ok(()) => Policy::Activity(activity),
    Err(error) => Policy::Error(error)
  }
}

fn validate_activity_fields(activity: &Activity) -> Result<(), PolicyError> {
  let fields = [
    (ActivityField::Details, activity.details.as_deref()),
    (ActivityField::State, activity.state.as_deref()),
    (
      ActivityField::LargeImageText,
      activity.assets.as_ref().and_then(|assets| assets.large_text.as_deref())
    ),
    (
      ActivityField::SmallImageText,
      activity.assets.as_ref().and_then(|assets| assets.small_text.as_deref())
    )
  ];
  for (field, value) in fields {
    if let Some(value) = value {
      let characters = value.encode_utf16().count();
      if characters > DISCORD_FIELD_MAX_UTF16_UNITS {
        return Err(PolicyError::FieldLimitExceeded {
          field,
          characters,
          maximum: DISCORD_FIELD_MAX_UTF16_UNITS
        });
      }
    }
  }
  Ok(())
}

trait ActivityExt {
  fn timestamps_opt(self, timestamps: Option<Timestamps>) -> Self;
  fn party_opt(self, party: Option<Party>) -> Self;
}

impl ActivityExt for Activity {
  fn timestamps_opt(self, timestamps: Option<Timestamps>) -> Self {
    match timestamps {
      Some(timestamps) => self.timestamps(timestamps),
      None => self
    }
  }

  fn party_opt(self, party: Option<Party>) -> Self {
    match party {
      Some(party) => self.party(party),
      None => self
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use andromeda_richpresence_transport::{
    DiscordIpc, EnqueueStatus, HARD_MAX_PAYLOAD_BYTES, IpcStream, OP_FRAME, OP_HANDSHAKE, PresenceSample,
    TransportConfig, read_frame, write_frame
  };
  use serde_json::{Value, json};
  use std::net::{TcpListener, TcpStream};
  use std::sync::mpsc;
  use std::thread;
  use std::time::Duration;

  fn game_snapshot(sequence: u64, captured_at: i64, character: u64, zone: u32) -> PresenceSnapshot {
    PresenceSnapshot {
      version: SNAPSHOT_VERSION,
      sequence,
      captured_at: Field::Known(captured_at),
      continuity: Continuity::new(1, Field::Known(character)),
      mode: Field::Known(SessionMode::InGame),
      player: PlayerSnapshot {
        player_name: Field::Known("Y'shtola Rhul".to_owned()),
        fc_tag: Field::Known(Some("FFXIV".to_owned())),
        current_world: Field::Known("Balmung".to_owned()),
        home_world: Field::Known("Goblin".to_owned()),
        data_center: Field::Known("Aether".to_owned()),
        territory: Field::Known("New Gridania".to_owned()),
        territory_loading_image_id: Field::Known(3),
        ward: Field::Known(19),
        instance: Field::Known(1),
        class_job_id: Field::Known(25),
        class_job: Field::Known("Black Mage".to_owned()),
        class_job_abbreviation: Field::Known("BLM".to_owned()),
        level: Field::Known(100),
        zone_id: Field::Known(zone)
      },
      status: StatusSnapshot {
        afk: Field::Known(false),
        watching_cutscene: Field::Known(false),
        status_name: Field::Known("Online".to_owned())
      },
      party: PartySnapshot {
        in_party: Field::Known(false),
        in_duty: Field::Known(false),
        cross_realm: Field::Known(false),
        size: Field::Known(0),
        max_size: Field::Known(8),
        hashed_id: Field::Known(String::new())
      }
    }
  }

  fn consented() -> Config {
    Config {
      consent_granted: true,
      ..Config::default()
    }
  }

  fn send_json(stream: &mut TcpStream, value: Value) {
    let bytes = serde_json::to_vec(&value).unwrap();
    write_frame(stream, OP_FRAME, &bytes, HARD_MAX_PAYLOAD_BYTES).unwrap();
  }

  fn receive_json(stream: &mut TcpStream) -> Value {
    let (opcode, bytes) = read_frame(stream, HARD_MAX_PAYLOAD_BYTES).unwrap();
    assert_eq!(opcode, OP_FRAME);
    serde_json::from_slice(&bytes).unwrap()
  }

  fn serve_handshake(stream: &mut TcpStream, client_id: &str) {
    let (opcode, bytes) = read_frame(stream, HARD_MAX_PAYLOAD_BYTES).unwrap();
    assert_eq!(opcode, OP_HANDSHAKE);
    let handshake: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(handshake["client_id"], client_id);
    send_json(stream, json!({"evt": "READY", "data": {}, "nonce": Value::Null}));
  }

  #[test]
  fn config_is_versioned_and_consent_defaults_disabled() {
    let config = Config::from_json("{}").unwrap();
    assert_eq!(config.version, CONFIG_VERSION);
    assert!(!config.consent_granted);
    assert!(Config::from_json(r#"{"version":1,"consent_granted":true,"detail_template":"{status}"}"#).is_ok());
    assert!(Config::from_json(r#"{"version":99}"#).is_err());
    assert!(Config::from_json(r#"{"detail_template":"{not-a-tag}"}"#).is_err());
  }

  #[test]
  fn all_upstream_tags_validate() {
    for tag in AVAILABLE_TAGS {
      assert!(validate_template(&format!("{{{tag}}}")).is_ok(), "{tag}");
    }
    assert!(validate_template(&"x".repeat(MAX_TEMPLATE_BYTES + 1)).is_err());
  }

  #[test]
  fn consent_and_unknown_state_are_negative_observables() {
    let snapshot = game_snapshot(1, 10, 7, 10);
    let mut reducer = PolicyReducer::new();
    assert_eq!(
      reducer.reduce(&Config::default(), &snapshot, 10),
      Policy::Clear(ClearReason::ConsentRequired)
    );
    let config = consented();
    let not_ready = PresenceSnapshot::not_ready(1, 10, snapshot.continuity.clone());
    assert_eq!(
      reducer.reduce(&config, &not_ready, 10),
      Policy::Clear(ClearReason::UnknownSnapshot)
    );
    assert_eq!(
      reducer.reduce(&config, &snapshot, 20),
      Policy::Clear(ClearReason::StaleSnapshot)
    );
  }

  #[test]
  fn not_ready_sample_does_not_poison_the_first_real_sequence() {
    let config = consented();
    let snapshot = game_snapshot(1, 10, 7, 10);
    let mut reducer = PolicyReducer::new();
    let not_ready = PresenceSnapshot::not_ready(1, 10, snapshot.continuity.clone());
    assert_eq!(
      reducer.reduce(&config, &not_ready, 10),
      Policy::Clear(ClearReason::UnknownSnapshot)
    );
    assert!(matches!(reducer.reduce(&config, &snapshot, 10), Policy::Activity(_)));
  }

  #[test]
  fn positive_activity_contains_full_outbound_equality() {
    let config = consented();
    let snapshot = game_snapshot(1, 10, 7, 10);
    let mut reducer = PolicyReducer::new();
    let first = reducer.reduce(&config, &snapshot, 10);
    assert!(
      matches!(&first, Policy::Activity(activity) if activity.details.as_deref() == Some("Y'shtola Rhul «FFXIV»"))
    );
    let second = reducer.reduce(&config, &snapshot, 10);
    assert_eq!(first, second);
  }

  #[test]
  fn optional_fc_and_ward_absence_is_not_a_false_clear() {
    let config = consented();
    let mut snapshot = game_snapshot(1, 10, 7, 10);
    snapshot.player.fc_tag = Field::Known(None);
    snapshot.player.ward = Field::Known(-1);
    let mut reducer = PolicyReducer::new();
    let Policy::Activity(activity) = reducer.reduce(&config, &snapshot, 10) else {
      panic!("known absence of optional display fields must remain renderable");
    };
    assert_eq!(activity.details.as_deref(), Some("Y'shtola Rhul "));
    assert_eq!(
      activity.assets.as_ref().unwrap().large_text.as_deref(),
      Some("New Gridania ")
    );
  }

  fn field_config(field: ActivityField) -> Config {
    let mut config = consented();
    config.detail_template = "safe".to_owned();
    config.state_template = "safe".to_owned();
    config.large_image_text_template = "safe".to_owned();
    config.small_image_text_template = "safe".to_owned();
    match field {
      ActivityField::Details => config.detail_template = "{playername}".to_owned(),
      ActivityField::State => config.state_template = "{playername}".to_owned(),
      ActivityField::LargeImageText => config.large_image_text_template = "{playername}".to_owned(),
      ActivityField::SmallImageText => config.small_image_text_template = "{playername}".to_owned()
    }
    config
  }

  fn selected_activity_field<'a>(activity: &'a Activity, field: ActivityField) -> Option<&'a str> {
    match field {
      ActivityField::Details => activity.details.as_deref(),
      ActivityField::State => activity.state.as_deref(),
      ActivityField::LargeImageText => activity.assets.as_ref().and_then(|assets| assets.large_text.as_deref()),
      ActivityField::SmallImageText => activity.assets.as_ref().and_then(|assets| assets.small_text.as_deref())
    }
  }

  fn reduce_field(field: ActivityField, value: String) -> Policy {
    let mut snapshot = game_snapshot(1, 10, 7, 10);
    snapshot.player.player_name = Field::Known(value);
    let mut reducer = PolicyReducer::new();
    reducer.reduce(&field_config(field), &snapshot, 10)
  }

  #[test]
  fn discord_field_limits_use_utf16_units_and_never_truncate() {
    for field in [
      ActivityField::Details,
      ActivityField::State,
      ActivityField::LargeImageText,
      ActivityField::SmallImageText
    ] {
      let supplementary_allowed = "🙂".repeat(64);
      assert_eq!(supplementary_allowed.encode_utf16().count(), 128);
      let Policy::Activity(activity) = reduce_field(field, supplementary_allowed.clone()) else {
        panic!("64 supplementary emoji must fit the UTF-16 limit for {field:?}");
      };
      assert_eq!(
        selected_activity_field(&activity, field),
        Some(supplementary_allowed.as_str())
      );

      let supplementary_rejected = "🙂".repeat(65);
      assert_eq!(supplementary_rejected.encode_utf16().count(), 130);
      assert_eq!(
        reduce_field(field, supplementary_rejected),
        Policy::Error(PolicyError::FieldLimitExceeded {
          field,
          characters: 130,
          maximum: 128
        })
      );

      let ascii_allowed = "a".repeat(128);
      assert_eq!(
        selected_activity_field(
          &match reduce_field(field, ascii_allowed.clone()) {
            Policy::Activity(activity) => activity,
            other => panic!("128 ASCII characters must fit for {field:?}: {other:?}")
          },
          field
        ),
        Some(ascii_allowed.as_str())
      );

      assert_eq!(
        reduce_field(field, "a".repeat(129)),
        Policy::Error(PolicyError::FieldLimitExceeded {
          field,
          characters: 129,
          maximum: 128
        })
      );
    }
  }

  #[test]
  fn party_is_on_transport_activity_and_payload_contains_only_hashed_id() {
    let hashed_id = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
    let raw_party_id = "raw-party-id";
    let config = consented();
    let mut snapshot = game_snapshot(1, 10, 7, 10);
    snapshot.party.in_party = Field::Known(true);
    snapshot.party.in_duty = Field::Known(true);
    snapshot.party.size = Field::Known(3);
    snapshot.party.max_size = Field::Known(8);
    snapshot.party.hashed_id = Field::Known(hashed_id.to_owned());
    let mut reducer = PolicyReducer::new();
    let Policy::Activity(activity) = reducer.reduce(&config, &snapshot, 10) else {
      panic!("party snapshot should produce an activity");
    };
    let party = activity.party.as_ref().expect("party belongs on Activity");
    assert_eq!(party.id, hashed_id);
    assert_eq!(party.size, 3);
    assert_eq!(party.max, 8);
    assert!(!format!("{activity:?}").contains(hashed_id));
    assert!(!format!("{activity:?}").contains(raw_party_id));
    let mut raw_snapshot = snapshot.clone();
    raw_snapshot.sequence = 2;
    raw_snapshot.captured_at = Field::Known(11);
    raw_snapshot.party.hashed_id = Field::Known(raw_party_id.to_owned());
    assert_eq!(
      reducer.reduce(&config, &raw_snapshot, 11),
      Policy::Clear(ClearReason::UnknownSnapshot)
    );

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let (done_tx, done_rx) = mpsc::channel();
    let server = thread::spawn(move || {
      let (mut stream, _) = listener.accept().unwrap();
      stream.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
      serve_handshake(&mut stream, "123456789012345678");
      let payload = receive_json(&mut stream);
      let activity_payload = &payload["args"]["activity"];
      assert_eq!(activity_payload["party"]["id"], hashed_id);
      assert_eq!(activity_payload["party"]["size"], json!([3, 8]));
      assert!(activity_payload["party"]["max"].is_null());
      assert!(!payload.to_string().contains(raw_party_id));
      let nonce = payload["nonce"].as_str().unwrap();
      send_json(&mut stream, json!({"evt": Value::Null, "data": {}, "nonce": nonce}));
      done_tx.send(()).unwrap();
    });

    let mut transport_config = TransportConfig::new("123456789012345678");
    transport_config.io_timeout = Duration::from_secs(2);
    transport_config.reconnect_initial = Duration::from_millis(5);
    transport_config.reconnect_max = Duration::from_millis(20);
    let client = DiscordIpc::with_connector(transport_config, move || {
      TcpStream::connect(address).map(|stream| Box::new(stream) as Box<dyn IpcStream>)
    })
    .unwrap();
    assert_eq!(client.heartbeat("core-party-source", 1).unwrap(), EnqueueStatus::Queued);
    assert!(matches!(
      client.publish(PresenceSample::new("core-party-source", 1, activity)),
      Ok(EnqueueStatus::Queued)
    ));
    done_rx.recv_timeout(Duration::from_secs(2)).unwrap();
    server.join().unwrap();
  }

  #[test]
  fn afk_cutscene_party_and_zone_reset_follow_policy() {
    let mut config = consented();
    let mut reducer = PolicyReducer::new();
    let mut snapshot = game_snapshot(1, 100, 7, 10);
    let first = reducer.reduce(&config, &snapshot, 100);
    let first_start = match first {
      Policy::Activity(activity) => activity.timestamps.unwrap().start,
      _ => None
    };
    snapshot.sequence = 2;
    snapshot.captured_at = Field::Known(101);
    snapshot.player.zone_id = Field::Known(11);
    let second = reducer.reduce(&config, &snapshot, 101);
    let second_start = match second {
      Policy::Activity(activity) => activity.timestamps.unwrap().start,
      _ => None
    };
    assert!(second_start > first_start);

    snapshot.sequence = 3;
    snapshot.captured_at = Field::Known(102);
    snapshot.status.afk = Field::Known(true);
    config.hide_entirely_when_afk = true;
    assert_eq!(
      reducer.reduce(&config, &snapshot, 102),
      Policy::Clear(ClearReason::HiddenAfk)
    );

    config.hide_entirely_when_afk = false;
    config.hide_in_cutscene = true;
    snapshot.sequence = 4;
    snapshot.captured_at = Field::Known(103);
    snapshot.status.afk = Field::Known(false);
    snapshot.status.watching_cutscene = Field::Known(true);
    assert_eq!(
      reducer.reduce(&config, &snapshot, 103),
      Policy::Clear(ClearReason::HiddenCutscene)
    );
    snapshot.status.watching_cutscene = Field::unknown(UnknownReason::Unavailable);
    assert_eq!(
      reducer.reduce_upstream(&config, &snapshot, 103),
      Policy::Clear(ClearReason::UnknownSnapshot)
    );
    config.hide_in_cutscene = false;
    assert_eq!(
      reducer.reduce_upstream(&config, &snapshot, 103),
      Policy::Clear(ClearReason::UnknownSnapshot)
    );
    assert!(matches!(snapshot.status.watching_cutscene, Field::Unknown(_)));
  }

  #[test]
  fn fc_cache_is_scoped_to_continuity_and_does_not_leak_unknown_data() {
    let config = consented();
    let mut reducer = PolicyReducer::new();
    let snapshot = game_snapshot(1, 10, 7, 10);
    assert!(matches!(reducer.reduce(&config, &snapshot, 10), Policy::Activity(_)));
    let mut duty = snapshot.clone();
    duty.sequence = 2;
    duty.captured_at = Field::Known(11);
    duty.player.fc_tag = Field::Unknown(UnknownReason::OmittedInDuty);
    duty.party.in_party = Field::Known(true);
    duty.party.in_duty = Field::Known(true);
    duty.party.size = Field::Known(4);
    duty.party.max_size = Field::Known(4);
    duty.party.hashed_id = Field::Known("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".to_owned());
    assert!(matches!(reducer.reduce(&config, &duty, 11), Policy::Activity(_)));

    let mut other_character = duty;
    other_character.sequence = 3;
    other_character.captured_at = Field::Known(12);
    other_character.continuity = Continuity::new(2, Field::Known(99));
    assert_eq!(
      reducer.reduce(&config, &other_character, 12),
      Policy::Clear(ClearReason::UnknownSnapshot)
    );
  }

  #[test]
  fn menu_queue_and_party_are_positive_observables() {
    let config = consented();
    let mut reducer = PolicyReducer::new();
    let mut menu = game_snapshot(1, 10, 7, 10);
    menu.mode = Field::Known(SessionMode::Menu);
    assert!(matches!(reducer.reduce(&config, &menu, 10), Policy::Activity(_)));
    let mut queue = menu;
    queue.sequence = 2;
    queue.captured_at = Field::Known(11);
    queue.mode = Field::Known(SessionMode::LoginQueue {
      position: Field::Known(42),
      estimate_seconds: Field::Known(30)
    });
    assert!(
      matches!(reducer.reduce(&config, &queue, 11), Policy::Activity(activity) if activity.details.as_deref() == Some("In login queue (42)"))
    );
  }
}
