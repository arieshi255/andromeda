//! Explicit, mention-safe Discord HTTP transport.
//!
//! The transport has no global client and performs no work on import.  A
//! caller constructs it inside its worker and invokes `send` only after the
//! worker has been enabled.  Webhook tokens and message content are redacted
//! from `Debug` output.

use std::collections::HashSet;
use std::fmt;
use std::future::{Future, ready};
use std::num::NonZeroU64;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use andromeda_discord_bridge::bot_core::AvatarUrl;
use twilight_http::Client;
use twilight_http::api_error::ApiError;
use twilight_http::error::{Error, ErrorType};
use twilight_model::channel::{message::AllowedMentions, webhook::WebhookType};
use twilight_model::id::{
  Id,
  marker::{ChannelMarker, WebhookMarker}
};

const MAX_CONTENT_BYTES: usize = 2_000;
const MAX_USERNAME_BYTES: usize = 80;

/// A webhook destination consisting only of a numeric ID and its opaque token.
#[derive(Clone, Eq, PartialEq)]
pub struct WebhookTarget {
  pub id: u64,
  pub token: String
}

/// Bounded persisted webhook identity. Only this numeric value belongs in
/// plugin configuration; the token remains in the returned target in memory.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct WebhookId(NonZeroU64);

impl WebhookId {
  pub fn new(value: u64) -> Option<Self> {
    NonZeroU64::new(value).map(Self)
  }

  pub const fn get(self) -> u64 {
    self.0.get()
  }
}

/// Stable route identity used for persisted IDs and per-destination creation
/// serialization. No endpoint or token is part of this type.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct WebhookRoute {
  channel_id: NonZeroU64,
  bot_user_id: NonZeroU64
}

impl WebhookRoute {
  pub fn new(channel_id: u64, bot_user_id: u64) -> Option<Self> {
    Some(Self {
      channel_id: NonZeroU64::new(channel_id)?,
      bot_user_id: NonZeroU64::new(bot_user_id)?
    })
  }

  pub const fn channel_id(self) -> u64 {
    self.channel_id.get()
  }

  pub const fn bot_user_id(self) -> u64 {
    self.bot_user_id.get()
  }
}

/// Persist only the verified numeric hook ID. Implementations must use the
/// per-user configuration store with atomic writes; bot-token plaintext policy
/// is owned by that configuration boundary. This trait never receives a
/// webhook token or URL.
pub trait WebhookIdStore: Send + Sync {
  fn load(&self, route: &WebhookRoute) -> Result<Option<WebhookId>, WebhookStoreError>;
  fn store(&self, route: &WebhookRoute, id: WebhookId) -> Result<(), WebhookStoreError>;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WebhookStoreError {
  Unavailable,
  Rejected
}

/// A response model reduced to the fields needed for positive ownership and
/// channel verification. Its token is intentionally omitted from `Debug`.
#[derive(Clone, Eq, PartialEq)]
pub struct WebhookMetadata {
  id: WebhookId,
  channel_id: u64,
  owner_id: Option<u64>,
  kind: WebhookType,
  token: Option<String>
}

impl WebhookMetadata {
  pub fn new(id: WebhookId, channel_id: u64, owner_id: Option<u64>, kind: WebhookType, token: Option<String>) -> Self {
    Self {
      id,
      channel_id,
      owner_id,
      kind,
      token
    }
  }

  fn is_owned_by(self: &Self, route: WebhookRoute) -> bool {
    self.id.get() != 0 &&
      self.channel_id == route.channel_id() &&
      self.owner_id == Some(route.bot_user_id()) &&
      self.kind == WebhookType::Incoming
  }
}

impl fmt::Debug for WebhookMetadata {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("WebhookMetadata")
      .field("id", &self.id)
      .field("channel_id", &self.channel_id)
      .field("owner_id", &self.owner_id)
      .field("kind", &self.kind)
      .field("token_present", &self.token.is_some())
      .finish()
  }
}

/// The lifecycle service is injected so all policy can be tested without
/// opening a network connection. The Twilight implementation is below.
pub trait WebhookService: Send + Sync {
  fn inspect<'a>(
    &'a self,
    id: WebhookId
  ) -> Pin<Box<dyn Future<Output = Result<WebhookMetadata, DeliveryOutcome>> + Send + 'a>>;
  fn preflight<'a>(
    &'a self,
    route: WebhookRoute
  ) -> Pin<Box<dyn Future<Output = Result<(), DeliveryOutcome>> + Send + 'a>>;
  fn create<'a>(
    &'a self,
    route: WebhookRoute,
    name: &'a str
  ) -> Pin<Box<dyn Future<Output = Result<WebhookMetadata, DeliveryOutcome>> + Send + 'a>>;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WebhookResolution {
  DefinitiveFallback,
  Unknown
}

/// Result of lifecycle resolution. A ready target owns an ephemeral token;
/// only its numeric ID has been handed to the store before this is returned.
#[derive(Clone, Eq, PartialEq)]
pub enum WebhookResolutionResult {
  Ready(WebhookTarget),
  Status(WebhookResolution)
}

impl fmt::Debug for WebhookResolutionResult {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::Ready(target) => formatter.debug_tuple("Ready").field(target).finish(),
      Self::Status(status) => formatter.debug_tuple("Status").field(status).finish()
    }
  }
}

/// Shared gate/state for one destination set. The gate serializes all
/// creation attempts for this lifecycle instance, and an ambiguous route is
/// blocked thereafter so a later worker pass cannot create a duplicate hook.
pub const MAX_AMBIGUOUS_ROUTES: usize = 128;

#[derive(Default)]
struct AmbiguousRoutes {
  routes: HashSet<WebhookRoute>,
  closed: bool
}

#[derive(Clone, Default)]
pub struct WebhookCreationGate {
  lock: Arc<tokio::sync::Mutex<()>>,
  ambiguous_routes: Arc<Mutex<AmbiguousRoutes>>
}

fn mark_ambiguous(gate: &WebhookCreationGate, route: WebhookRoute) {
  if let Ok(mut state) = gate.ambiguous_routes.lock() {
    if state.closed || state.routes.contains(&route) {
      return;
    }
    if state.routes.len() >= MAX_AMBIGUOUS_ROUTES {
      // A bounded gate must fail closed rather than forget an ambiguous route
      // and risk creating a duplicate hook later.
      state.closed = true;
    } else {
      state.routes.insert(route);
    }
  }
}

fn is_ambiguous(gate: &WebhookCreationGate, route: WebhookRoute) -> bool {
  gate
    .ambiguous_routes
    .lock()
    .map(|state| state.closed || state.routes.contains(&route))
    .unwrap_or(true)
}

/// Resolve a persisted numeric hook ID, or explicitly preflight and create a
/// new owned hook. Creation is never attempted after an ambiguous lookup,
/// preflight, or create response; the caller receives `Unknown` and must not
/// retry or use a bot-message fallback for that operation.
pub async fn resolve_webhook<S: WebhookService, P: WebhookIdStore>(
  service: &S,
  store: &P,
  gate: &WebhookCreationGate,
  route: WebhookRoute,
  configured_id: Option<WebhookId>,
  allow_create: bool,
  webhook_name: &str
) -> WebhookResolutionResult {
  let _creation_lock = gate.lock.lock().await;
  if is_ambiguous(gate, route) {
    return WebhookResolutionResult::Status(WebhookResolution::Unknown);
  }

  let stored_id = match configured_id {
    Some(id) => Some(id),
    None => match store.load(&route) {
      Ok(id) => id,
      Err(_) => return WebhookResolutionResult::Status(WebhookResolution::DefinitiveFallback)
    }
  };

  if let Some(id) = stored_id {
    match service.inspect(id).await {
      Ok(metadata) if metadata.is_owned_by(route) => {
        let Some(token) = metadata.token else {
          mark_ambiguous(gate, route);
          return WebhookResolutionResult::Status(WebhookResolution::Unknown);
        };
        let Some(target) = WebhookTarget::new(id.get(), token) else {
          mark_ambiguous(gate, route);
          return WebhookResolutionResult::Status(WebhookResolution::Unknown);
        };
        return WebhookResolutionResult::Ready(target);
      }
      Ok(_) | Err(DeliveryOutcome::DefinitivelyRejected) => {}
      Err(_) => {
        mark_ambiguous(gate, route);
        return WebhookResolutionResult::Status(WebhookResolution::Unknown);
      }
    }
  }

  if !allow_create || webhook_name.is_empty() || webhook_name.len() > MAX_USERNAME_BYTES {
    return WebhookResolutionResult::Status(WebhookResolution::DefinitiveFallback);
  }
  if let Err(outcome) = service.preflight(route).await {
    if outcome != DeliveryOutcome::DefinitivelyRejected {
      mark_ambiguous(gate, route);
      return WebhookResolutionResult::Status(WebhookResolution::Unknown);
    }
    return WebhookResolutionResult::Status(WebhookResolution::DefinitiveFallback);
  }
  let metadata = match service.create(route, webhook_name).await {
    Ok(metadata) => metadata,
    Err(outcome) => {
      if outcome != DeliveryOutcome::DefinitivelyRejected {
        mark_ambiguous(gate, route);
        return WebhookResolutionResult::Status(WebhookResolution::Unknown);
      }
      return WebhookResolutionResult::Status(WebhookResolution::DefinitiveFallback);
    }
  };
  if !metadata.is_owned_by(route) {
    mark_ambiguous(gate, route);
    return WebhookResolutionResult::Status(WebhookResolution::Unknown);
  }
  let Some(token) = metadata.token else {
    mark_ambiguous(gate, route);
    return WebhookResolutionResult::Status(WebhookResolution::Unknown);
  };
  let Some(target) = WebhookTarget::new(metadata.id.get(), token) else {
    mark_ambiguous(gate, route);
    return WebhookResolutionResult::Status(WebhookResolution::Unknown);
  };
  if store.store(&route, metadata.id).is_err() {
    mark_ambiguous(gate, route);
    return WebhookResolutionResult::Status(WebhookResolution::Unknown);
  }
  WebhookResolutionResult::Ready(target)
}

impl WebhookTarget {
  pub fn new(id: u64, token: impl Into<String>) -> Option<Self> {
    let token = token.into();
    (id != 0 &&
      !token.is_empty() &&
      token.len() <= 512 &&
      !token
        .chars()
        .any(|character| character.is_control() || character.is_whitespace()))
    .then_some(Self { id, token })
  }
}

impl fmt::Debug for WebhookTarget {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("WebhookTarget")
      .field("id", &self.id)
      .field("token", &"<redacted>")
      .finish()
  }
}

/// Destination selected by the owner/config layer.  A channel destination is
/// a deliberate bot-token fallback, never an automatic timeout fallback.
#[derive(Clone, Eq, PartialEq)]
pub enum OutboundDestination {
  Webhook(WebhookTarget),
  Channel(u64)
}

impl fmt::Debug for OutboundDestination {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::Webhook(target) => formatter.debug_tuple("Webhook").field(target).finish(),
      Self::Channel(id) => formatter.debug_tuple("Channel").field(id).finish()
    }
  }
}

/// Owned outbound payload. `avatar_url` is checked again immediately before
/// sending so direct struct construction cannot bypass the URL boundary.
#[derive(Clone, Eq, PartialEq)]
pub struct OutboundMessage {
  pub destination: OutboundDestination,
  pub content: String,
  pub username: Option<String>,
  pub avatar_url: Option<String>
}

impl OutboundMessage {
  pub fn new(destination: OutboundDestination, content: impl Into<String>) -> Self {
    Self {
      destination,
      content: content.into(),
      username: None,
      avatar_url: None
    }
  }

  pub fn with_username(mut self, username: impl Into<String>) -> Self {
    self.username = Some(username.into());
    self
  }

  pub fn with_avatar_url(mut self, avatar_url: impl Into<String>) -> Self {
    self.avatar_url = Some(avatar_url.into());
    self
  }
}

impl fmt::Debug for OutboundMessage {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("OutboundMessage")
      .field("destination", &self.destination)
      .field("content_bytes", &self.content.len())
      .field("username_bytes", &self.username.as_ref().map(String::len))
      .field("avatar_present", &self.avatar_url.is_some())
      .finish()
  }
}

/// Delivery classification. `Ambiguous` is terminal: callers must not retry
/// it and must not fall back to another destination.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeliveryOutcome {
  Succeeded,
  RateLimited { retry_after: Duration },
  DefinitivelyRejected,
  Ambiguous
}

/// A transport abstraction used by the worker and offline recording fakes.
pub trait HttpSender: Send + Sync {
  fn send<'a>(&'a self, message: &'a OutboundMessage) -> Pin<Box<dyn Future<Output = DeliveryOutcome> + Send + 'a>>;
}

/// Send to an explicit fallback only after a definitive primary rejection.
/// There is intentionally no fallback path for rate limits or ambiguous
/// cancellation/timeouts.
pub async fn send_with_explicit_fallback<S: HttpSender>(
  sender: &S,
  primary: &OutboundMessage,
  fallback: Option<&OutboundMessage>
) -> DeliveryOutcome {
  let outcome = sender.send(primary).await;
  if outcome != DeliveryOutcome::DefinitivelyRejected {
    return outcome;
  }
  let Some(fallback) = fallback else {
    return outcome;
  };
  sender.send(fallback).await
}

/// Classify Twilight failures without exposing response bodies, URLs, headers,
/// or token-bearing diagnostics.
pub fn classify_http_error(error: &Error) -> DeliveryOutcome {
  match error.kind() {
    ErrorType::RequestTimedOut | ErrorType::RequestCanceled | ErrorType::RequestError => DeliveryOutcome::Ambiguous,
    ErrorType::Response {
      error: ApiError::Ratelimited(rate),
      ..
    } => {
      let seconds = if rate.retry_after.is_finite() {
        rate.retry_after.clamp(0.0, 86_400.0)
      } else {
        0.0
      };
      DeliveryOutcome::RateLimited {
        retry_after: Duration::from_secs_f64(seconds)
      }
    }
    // Request construction/validation failures are known to have happened
    // before dispatch. Every transport or server-side failure is treated
    // conservatively as ambiguous, so an explicit fallback cannot duplicate
    // a message that may already have been accepted.
    ErrorType::BuildingRequest | ErrorType::CreatingHeader { .. } | ErrorType::Json | ErrorType::Validation => {
      DeliveryOutcome::DefinitivelyRejected
    }
    _ => DeliveryOutcome::Ambiguous
  }
}

/// Twilight-backed sender. Construct this only inside an explicitly enabled
/// worker; the constructor itself does not perform I/O.
pub struct TwilightHttpSender {
  client: Client,
  webhook_client: Client
}

impl TwilightHttpSender {
  pub fn new(bot_token: String) -> Self {
    // Webhook execution authenticates with the typed webhook token in the
    // request path. Keep that client tokenless so a webhook request never
    // carries the bot credential as an Authorization header.
    Self {
      client: Client::new(bot_token),
      webhook_client: Client::builder().build()
    }
  }

  pub async fn send_message(&self, message: &OutboundMessage) -> DeliveryOutcome {
    if !valid_payload(message) {
      return DeliveryOutcome::DefinitivelyRejected;
    }
    let mentions = AllowedMentions::default();
    match &message.destination {
      OutboundDestination::Webhook(target) => {
        let mut request = self
          .webhook_client
          .execute_webhook(Id::<WebhookMarker>::new(target.id), &target.token)
          .content(&message.content)
          .allowed_mentions(Some(&mentions));
        if let Some(username) = message.username.as_deref() {
          request = request.username(username);
        }
        if let Some(avatar) = message.avatar_url.as_deref() {
          request = request.avatar_url(avatar);
        }
        request
          .await
          .map(|_| DeliveryOutcome::Succeeded)
          .unwrap_or_else(|error| classify_http_error(&error))
      }
      OutboundDestination::Channel(channel_id) => self
        .client
        .create_message(Id::<ChannelMarker>::new(*channel_id))
        .content(&message.content)
        .allowed_mentions(Some(&mentions))
        .await
        .map(|_| DeliveryOutcome::Succeeded)
        .unwrap_or_else(|error| classify_http_error(&error))
    }
  }

  pub fn client(&self) -> &Client {
    &self.client
  }
}

impl HttpSender for TwilightHttpSender {
  fn send<'a>(&'a self, message: &'a OutboundMessage) -> Pin<Box<dyn Future<Output = DeliveryOutcome> + Send + 'a>> {
    Box::pin(self.send_message(message))
  }
}

/// Authenticated bot-token lifecycle service. Webhook inspection, permission
/// preflight, and creation all use this client; execution still uses the
/// tokenless webhook client in `TwilightHttpSender`.
pub struct TwilightWebhookService<'a> {
  client: &'a Client
}

impl<'a> TwilightWebhookService<'a> {
  pub fn new(client: &'a Client) -> Self {
    Self { client }
  }
}

fn lookup_error(error: &Error) -> DeliveryOutcome {
  match error.kind() {
    ErrorType::Response { status, .. } if status.get() == 404 => DeliveryOutcome::DefinitivelyRejected,
    _ => classify_http_error(error)
  }
}

fn metadata_from_model(webhook: twilight_model::channel::Webhook) -> Option<WebhookMetadata> {
  let id = WebhookId::new(webhook.id.get())?;
  Some(WebhookMetadata::new(
    id,
    webhook.channel_id.get(),
    webhook.user.map(|user| user.id.get()),
    webhook.kind,
    webhook.token
  ))
}

impl WebhookService for TwilightWebhookService<'_> {
  fn inspect<'a>(
    &'a self,
    id: WebhookId
  ) -> Pin<Box<dyn Future<Output = Result<WebhookMetadata, DeliveryOutcome>> + Send + 'a>> {
    Box::pin(async move {
      let response = self
        .client
        .webhook(Id::<WebhookMarker>::new(id.get()))
        .await
        .map_err(|error| lookup_error(&error))?;
      let model = response
        .model()
        .await
        // A response/model failure is not evidence that the remote hook is
        // absent. Treat it as ambiguous and never permit blind replacement.
        .map_err(|_| DeliveryOutcome::Ambiguous)?;
      metadata_from_model(model).ok_or(DeliveryOutcome::Ambiguous)
    })
  }

  fn preflight<'a>(
    &'a self,
    route: WebhookRoute
  ) -> Pin<Box<dyn Future<Output = Result<(), DeliveryOutcome>> + Send + 'a>> {
    Box::pin(async move {
      let response = self
        .client
        .channel_webhooks(Id::<ChannelMarker>::new(route.channel_id()))
        .await
        .map_err(|error| classify_http_error(&error))?;
      response
        .models()
        .await
        .map(|_| ())
        .map_err(|_| DeliveryOutcome::DefinitivelyRejected)
    })
  }

  fn create<'a>(
    &'a self,
    route: WebhookRoute,
    name: &'a str
  ) -> Pin<Box<dyn Future<Output = Result<WebhookMetadata, DeliveryOutcome>> + Send + 'a>> {
    Box::pin(async move {
      let response = self
        .client
        .create_webhook(Id::<ChannelMarker>::new(route.channel_id()), name)
        .await
        .map_err(|error| classify_http_error(&error))?;
      let model = response
        .model()
        .await
        // The create request may already have succeeded before a response
        // body/model failure. Treat that as ambiguous and never permit a
        // caller to create a second hook.
        .map_err(|_| DeliveryOutcome::Ambiguous)?;
      metadata_from_model(model).ok_or(DeliveryOutcome::Ambiguous)
    })
  }
}

fn valid_payload(message: &OutboundMessage) -> bool {
  if message.content.is_empty() ||
    message.content.len() > MAX_CONTENT_BYTES ||
    message.content.chars().any(char::is_control)
  {
    return false;
  }
  if message.username.as_ref().is_some_and(|name| {
    name.is_empty() || name.len() > MAX_USERNAME_BYTES || name.chars().any(|character| character.is_control())
  }) {
    return false;
  }
  if let Some(avatar) = message.avatar_url.as_deref() {
    if AvatarUrl::parse(avatar.to_owned()).is_err() {
      return false;
    }
  }
  match &message.destination {
    OutboundDestination::Webhook(target) => target.id != 0 && !target.token.is_empty(),
    OutboundDestination::Channel(channel_id) => *channel_id != 0
  }
}

/// Minimal offline representation of the message body sent by either
/// destination path. This is intentionally not presented as a Twilight HTTP
/// request; it lets tests assert the security-critical body policy without
/// opening a network client.
#[cfg(test)]
#[derive(Clone, Eq, PartialEq)]
struct RecordedBody {
  content: String,
  allowed_mentions: AllowedMentions
}

#[cfg(test)]
fn serialize_recording_body(message: &OutboundMessage) -> Option<RecordedBody> {
  if !valid_payload(message) {
    return None;
  }
  Some(RecordedBody {
    content: message.content.clone(),
    allowed_mentions: AllowedMentions::default()
  })
}

/// Verify ownership before a stored webhook is reused or deleted.
pub async fn verify_owned_webhook(
  client: &Client,
  target: &WebhookTarget,
  channel_id: u64,
  bot_user_id: u64
) -> Result<bool, DeliveryOutcome> {
  if channel_id == 0 || bot_user_id == 0 {
    return Ok(false);
  }
  let response = client
    .webhook(Id::<WebhookMarker>::new(target.id))
    .await
    .map_err(|error| classify_http_error(&error))?;
  let webhook = response
    .model()
    .await
    .map_err(|_| DeliveryOutcome::DefinitivelyRejected)?;
  Ok(
    webhook.id.get() == target.id &&
      webhook.channel_id.get() == channel_id &&
      webhook.kind == WebhookType::Incoming &&
      webhook.user.as_ref().is_some_and(|user| user.id.get() == bot_user_id)
  )
}

/// Create a webhook and return credentials only when the response positively
/// identifies it as an incoming hook owned by this bot in the requested
/// channel.
pub async fn create_owned_webhook(
  client: &Client,
  channel_id: u64,
  name: &str,
  bot_user_id: u64
) -> Result<Option<WebhookTarget>, DeliveryOutcome> {
  if channel_id == 0 || bot_user_id == 0 || name.is_empty() || name.len() > MAX_USERNAME_BYTES {
    return Ok(None);
  }
  let response = client
    .create_webhook(Id::<ChannelMarker>::new(channel_id), name)
    .await
    .map_err(|error| classify_http_error(&error))?;
  let webhook = response
    .model()
    .await
    .map_err(|_| DeliveryOutcome::DefinitivelyRejected)?;
  if webhook.channel_id.get() != channel_id ||
    webhook.kind != WebhookType::Incoming ||
    webhook.user.as_ref().map_or(true, |user| user.id.get() != bot_user_id)
  {
    return Err(DeliveryOutcome::Ambiguous);
  }
  let Some(token) = webhook.token else {
    return Err(DeliveryOutcome::Ambiguous);
  };
  let Some(target) = WebhookTarget::new(webhook.id.get(), token) else {
    return Err(DeliveryOutcome::Ambiguous);
  };
  Ok(Some(target))
}

/// Delete only a positively identified plugin-owned hook.
pub async fn delete_owned_webhook(
  client: &Client,
  target: &WebhookTarget,
  channel_id: u64,
  bot_user_id: u64
) -> DeliveryOutcome {
  match verify_owned_webhook(client, target, channel_id, bot_user_id).await {
    Ok(true) => client
      .delete_webhook(Id::<WebhookMarker>::new(target.id))
      .await
      .map(|_| DeliveryOutcome::Succeeded)
      .unwrap_or_else(|error| classify_http_error(&error)),
    Ok(false) => DeliveryOutcome::DefinitivelyRejected,
    Err(outcome) => outcome
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::sync::{Arc, Mutex};

  struct FakeService {
    inspect_results: Mutex<Vec<Result<WebhookMetadata, DeliveryOutcome>>>,
    preflight_result: Mutex<Result<(), DeliveryOutcome>>,
    create_result: Mutex<Result<WebhookMetadata, DeliveryOutcome>>,
    inspect_calls: Mutex<usize>,
    preflight_calls: Mutex<usize>,
    create_calls: Mutex<usize>
  }

  impl FakeService {
    fn new(
      inspect_results: Vec<Result<WebhookMetadata, DeliveryOutcome>>,
      preflight_result: Result<(), DeliveryOutcome>,
      create_result: Result<WebhookMetadata, DeliveryOutcome>
    ) -> Self {
      Self {
        inspect_results: Mutex::new(inspect_results),
        preflight_result: Mutex::new(preflight_result),
        create_result: Mutex::new(create_result),
        inspect_calls: Mutex::new(0),
        preflight_calls: Mutex::new(0),
        create_calls: Mutex::new(0)
      }
    }
  }

  impl WebhookService for FakeService {
    fn inspect<'a>(
      &'a self,
      _id: WebhookId
    ) -> Pin<Box<dyn Future<Output = Result<WebhookMetadata, DeliveryOutcome>> + Send + 'a>> {
      *self.inspect_calls.lock().expect("inspect calls lock") += 1;
      let result = self
        .inspect_results
        .lock()
        .expect("inspect lock")
        .pop()
        .unwrap_or(Err(DeliveryOutcome::DefinitivelyRejected));
      Box::pin(ready(result))
    }

    fn preflight<'a>(
      &'a self,
      _route: WebhookRoute
    ) -> Pin<Box<dyn Future<Output = Result<(), DeliveryOutcome>> + Send + 'a>> {
      *self.preflight_calls.lock().expect("preflight lock") += 1;
      let result = self.preflight_result.lock().expect("preflight result lock").clone();
      Box::pin(ready(result))
    }

    fn create<'a>(
      &'a self,
      _route: WebhookRoute,
      _name: &'a str
    ) -> Pin<Box<dyn Future<Output = Result<WebhookMetadata, DeliveryOutcome>> + Send + 'a>> {
      *self.create_calls.lock().expect("create lock") += 1;
      let result = self.create_result.lock().expect("create result lock").clone();
      Box::pin(ready(result))
    }
  }

  #[derive(Default)]
  struct FakeStore {
    load_id: Option<WebhookId>,
    stored: Mutex<Vec<WebhookId>>,
    store_error: Option<WebhookStoreError>
  }

  impl WebhookIdStore for FakeStore {
    fn load(&self, _route: &WebhookRoute) -> Result<Option<WebhookId>, WebhookStoreError> {
      Ok(self.load_id)
    }

    fn store(&self, _route: &WebhookRoute, id: WebhookId) -> Result<(), WebhookStoreError> {
      if let Some(error) = self.store_error {
        return Err(error);
      }
      self.stored.lock().expect("store lock").push(id);
      Ok(())
    }
  }

  fn route() -> WebhookRoute {
    WebhookRoute::new(10, 20).expect("synthetic route")
  }

  fn metadata(id: u64, route: WebhookRoute, owner_id: u64, token: Option<&str>) -> WebhookMetadata {
    WebhookMetadata::new(
      WebhookId::new(id).expect("synthetic webhook ID"),
      route.channel_id(),
      Some(owner_id),
      WebhookType::Incoming,
      token.map(str::to_owned)
    )
  }

  #[derive(Clone)]
  struct RecordingSender {
    sent: Arc<Mutex<Vec<RecordedBody>>>,
    outcome: DeliveryOutcome
  }

  impl HttpSender for RecordingSender {
    fn send<'a>(&'a self, message: &'a OutboundMessage) -> Pin<Box<dyn Future<Output = DeliveryOutcome> + Send + 'a>> {
      if let Some(body) = serialize_recording_body(message) {
        self.sent.lock().expect("recording lock").push(body);
      }
      Box::pin(ready(self.outcome))
    }
  }

  #[test]
  fn mention_safe_unicode_payload_is_recorded_exactly() {
    let sent = Arc::new(Mutex::new(Vec::new()));
    let sender = RecordingSender {
      sent: Arc::clone(&sent),
      outcome: DeliveryOutcome::Succeeded
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
      .enable_time()
      .build()
      .expect("test runtime");
    let channel = OutboundMessage::new(OutboundDestination::Channel(7), "こんにちは @everyone — <@42>");
    let webhook = OutboundMessage::new(
      OutboundDestination::Webhook(WebhookTarget::new(9, "opaque-token").expect("synthetic webhook")),
      "こんにちは @everyone — <@42>"
    );
    assert_eq!(runtime.block_on(sender.send(&channel)), DeliveryOutcome::Succeeded);
    assert_eq!(runtime.block_on(sender.send(&webhook)), DeliveryOutcome::Succeeded);
    let recorded = sent.lock().expect("recording lock");
    assert_eq!(recorded.len(), 2);
    for body in recorded.iter() {
      assert_eq!(body.content, "こんにちは @everyone — <@42>");
      assert_eq!(body.allowed_mentions.parse, Vec::new());
      assert!(!body.allowed_mentions.replied_user);
    }
  }

  #[test]
  fn ambiguous_timeout_never_uses_fallback() {
    let sent = Arc::new(Mutex::new(Vec::new()));
    let sender = RecordingSender {
      sent: Arc::clone(&sent),
      outcome: DeliveryOutcome::Ambiguous
    };
    let primary = OutboundMessage::new(OutboundDestination::Channel(1), "primary");
    let fallback = OutboundMessage::new(OutboundDestination::Channel(2), "fallback");
    let runtime = tokio::runtime::Builder::new_current_thread()
      .enable_time()
      .build()
      .expect("test runtime");
    let outcome = runtime.block_on(send_with_explicit_fallback(&sender, &primary, Some(&fallback)));
    assert_eq!(outcome, DeliveryOutcome::Ambiguous);
    assert_eq!(sent.lock().expect("recording lock").len(), 1);
  }

  #[test]
  fn existing_owned_webhook_is_reused_ephemerally() {
    let route = route();
    let service = FakeService::new(
      vec![Ok(metadata(11, route, 20, Some("ephemeral")))],
      Ok(()),
      Ok(metadata(22, route, 20, Some("new")))
    );
    let store = FakeStore {
      load_id: Some(WebhookId::new(11).expect("stored ID")),
      stored: Mutex::new(Vec::new()),
      store_error: None
    };
    let gate = WebhookCreationGate::default();
    let runtime = tokio::runtime::Builder::new_current_thread()
      .enable_time()
      .build()
      .expect("test runtime");
    let result = runtime.block_on(resolve_webhook(&service, &store, &gate, route, None, true, "Andromeda"));
    assert!(matches!(result, WebhookResolutionResult::Ready(target) if target.id == 11 && target.token == "ephemeral"));
    assert_eq!(*service.preflight_calls.lock().expect("preflight lock"), 0);
    assert_eq!(*service.create_calls.lock().expect("create lock"), 0);
    assert!(store.stored.lock().expect("store lock").is_empty());
  }

  #[test]
  fn new_owned_webhook_is_stored_before_return() {
    let route = route();
    let service = FakeService::new(vec![], Ok(()), Ok(metadata(22, route, 20, Some("ephemeral"))));
    let store = FakeStore::default();
    let gate = WebhookCreationGate::default();
    let runtime = tokio::runtime::Builder::new_current_thread()
      .enable_time()
      .build()
      .expect("test runtime");
    let result = runtime.block_on(resolve_webhook(&service, &store, &gate, route, None, true, "Andromeda"));
    assert!(matches!(result, WebhookResolutionResult::Ready(target) if target.id == 22 && target.token == "ephemeral"));
    assert_eq!(
      store.stored.lock().expect("store lock").as_slice(),
      &[WebhookId::new(22).expect("stored ID")]
    );
    assert_eq!(*service.preflight_calls.lock().expect("preflight lock"), 1);
    assert_eq!(*service.create_calls.lock().expect("create lock"), 1);
  }

  #[test]
  fn owner_mismatch_requires_preflight_and_new_owned_hook() {
    let route = route();
    let service = FakeService::new(
      vec![Ok(metadata(11, route, 999, Some("not-owned")))],
      Ok(()),
      Ok(metadata(22, route, 20, Some("owned")))
    );
    let store = FakeStore {
      load_id: Some(WebhookId::new(11).expect("stored ID")),
      stored: Mutex::new(Vec::new()),
      store_error: None
    };
    let gate = WebhookCreationGate::default();
    let runtime = tokio::runtime::Builder::new_current_thread()
      .enable_time()
      .build()
      .expect("test runtime");
    let result = runtime.block_on(resolve_webhook(&service, &store, &gate, route, None, true, "Andromeda"));
    assert!(matches!(result, WebhookResolutionResult::Ready(target) if target.id == 22));
    assert_eq!(*service.preflight_calls.lock().expect("preflight lock"), 1);
    assert_eq!(*service.create_calls.lock().expect("create lock"), 1);
    assert_eq!(
      store.stored.lock().expect("store lock").as_slice(),
      &[WebhookId::new(22).expect("stored ID")]
    );
  }

  #[test]
  fn missing_token_is_unknown_and_never_creates() {
    let route = route();
    let service = FakeService::new(
      vec![Ok(metadata(11, route, 20, None))],
      Ok(()),
      Ok(metadata(22, route, 20, Some("new")))
    );
    let store = FakeStore {
      load_id: Some(WebhookId::new(11).expect("stored ID")),
      stored: Mutex::new(Vec::new()),
      store_error: None
    };
    let gate = WebhookCreationGate::default();
    let runtime = tokio::runtime::Builder::new_current_thread()
      .enable_time()
      .build()
      .expect("test runtime");
    let result = runtime.block_on(resolve_webhook(&service, &store, &gate, route, None, true, "Andromeda"));
    assert_eq!(result, WebhookResolutionResult::Status(WebhookResolution::Unknown));
    assert_eq!(*service.create_calls.lock().expect("create lock"), 0);
    assert!(store.stored.lock().expect("store lock").is_empty());
  }

  #[test]
  fn ambiguous_lookup_blocks_duplicate_creation_and_fallback() {
    let route = route();
    let service = FakeService::new(
      vec![Err(DeliveryOutcome::Ambiguous)],
      Ok(()),
      Ok(metadata(22, route, 20, Some("new")))
    );
    let store = FakeStore {
      load_id: Some(WebhookId::new(11).expect("stored ID")),
      stored: Mutex::new(Vec::new()),
      store_error: None
    };
    let gate = WebhookCreationGate::default();
    let runtime = tokio::runtime::Builder::new_current_thread()
      .enable_time()
      .build()
      .expect("test runtime");
    let first = runtime.block_on(resolve_webhook(&service, &store, &gate, route, None, true, "Andromeda"));
    let second = runtime.block_on(resolve_webhook(&service, &store, &gate, route, None, true, "Andromeda"));
    assert_eq!(first, WebhookResolutionResult::Status(WebhookResolution::Unknown));
    assert_eq!(second, WebhookResolutionResult::Status(WebhookResolution::Unknown));
    assert_eq!(*service.preflight_calls.lock().expect("preflight lock"), 0);
    assert_eq!(*service.create_calls.lock().expect("create lock"), 0);
    assert!(store.stored.lock().expect("store lock").is_empty());
    println!("DISCORDBRIDGE_HTTP_WEBHOOK_LIFECYCLE_ASSERTIONS_DONE");
  }

  #[test]
  fn post_create_model_failure_is_unknown_and_never_recreates() {
    let route = route();
    // The fake represents a create request whose response body could not be
    // decoded after the remote request was accepted.
    let service = FakeService::new(vec![], Ok(()), Err(DeliveryOutcome::Ambiguous));
    let store = FakeStore::default();
    let gate = WebhookCreationGate::default();
    let runtime = tokio::runtime::Builder::new_current_thread()
      .enable_time()
      .build()
      .expect("test runtime");
    let first = runtime.block_on(resolve_webhook(&service, &store, &gate, route, None, true, "Andromeda"));
    let second = runtime.block_on(resolve_webhook(&service, &store, &gate, route, None, true, "Andromeda"));
    assert_eq!(first, WebhookResolutionResult::Status(WebhookResolution::Unknown));
    assert_eq!(second, WebhookResolutionResult::Status(WebhookResolution::Unknown));
    assert_eq!(*service.create_calls.lock().expect("create lock"), 1);
    assert!(store.stored.lock().expect("store lock").is_empty());
  }

  #[test]
  fn post_create_id_persist_failure_is_unknown_and_never_recreates() {
    let route = route();
    let service = FakeService::new(vec![], Ok(()), Ok(metadata(22, route, 20, Some("ephemeral"))));
    let store = FakeStore {
      load_id: None,
      stored: Mutex::new(Vec::new()),
      store_error: Some(WebhookStoreError::Unavailable)
    };
    let gate = WebhookCreationGate::default();
    let runtime = tokio::runtime::Builder::new_current_thread()
      .enable_time()
      .build()
      .expect("test runtime");
    let first = runtime.block_on(resolve_webhook(&service, &store, &gate, route, None, true, "Andromeda"));
    let second = runtime.block_on(resolve_webhook(&service, &store, &gate, route, None, true, "Andromeda"));
    assert_eq!(first, WebhookResolutionResult::Status(WebhookResolution::Unknown));
    assert_eq!(second, WebhookResolutionResult::Status(WebhookResolution::Unknown));
    assert_eq!(*service.create_calls.lock().expect("create lock"), 1);
    assert!(store.stored.lock().expect("store lock").is_empty());
  }

  #[test]
  fn ambiguous_route_cap_closes_gate_without_unbounded_growth() {
    let base_route = route();
    let service = FakeService::new(
      (0..=MAX_AMBIGUOUS_ROUTES)
        .map(|_| Err(DeliveryOutcome::Ambiguous))
        .collect(),
      Ok(()),
      Ok(metadata(22, base_route, 20, Some("never-used")))
    );
    let store = FakeStore::default();
    let gate = WebhookCreationGate::default();
    let runtime = tokio::runtime::Builder::new_current_thread()
      .enable_time()
      .build()
      .expect("test runtime");
    for index in 0..=MAX_AMBIGUOUS_ROUTES {
      let route = WebhookRoute::new(1_000 + index as u64, 20).expect("bounded route");
      let result = runtime.block_on(resolve_webhook(
        &service,
        &store,
        &gate,
        route,
        Some(WebhookId::new(11).expect("stored ID")),
        true,
        "Andromeda"
      ));
      assert_eq!(result, WebhookResolutionResult::Status(WebhookResolution::Unknown));
    }
    let closed_route = WebhookRoute::new(99_999, 20).expect("closed route");
    let closed_result = runtime.block_on(resolve_webhook(
      &service,
      &store,
      &gate,
      closed_route,
      Some(WebhookId::new(11).expect("stored ID")),
      true,
      "Andromeda"
    ));
    assert_eq!(
      closed_result,
      WebhookResolutionResult::Status(WebhookResolution::Unknown)
    );
    assert_eq!(
      *service.inspect_calls.lock().expect("inspect calls lock"),
      MAX_AMBIGUOUS_ROUTES + 1
    );
    assert_eq!(*service.preflight_calls.lock().expect("preflight lock"), 0);
    assert_eq!(*service.create_calls.lock().expect("create lock"), 0);
    println!("DISCORDBRIDGE_HTTP_WEBHOOK_GATE_CAP_ASSERTIONS_DONE");
  }

  #[test]
  fn unsafe_avatar_is_rejected_before_send() {
    let message =
      OutboundMessage::new(OutboundDestination::Channel(1), "safe").with_avatar_url("http://127.0.0.1/avatar");
    assert!(!valid_payload(&message));
    assert!(AvatarUrl::parse("https://cdn.discordapp.com/avatars/1/hash.png".to_owned()).is_ok());
    assert!(AvatarUrl::parse("https://evil.example/cdn".to_owned()).is_err());
  }
}
