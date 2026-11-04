use super::{AN_STATUS_NOT_READY, AN_STATUS_REVOKED, AN_STATUS_STALE};
use super::{ClearCause, DataClientError};
use std::sync::OnceLock;
use std::time::Instant;

pub(super) fn classify_data_error(stage: MetadataStage, error: &DataClientError) -> MetadataFailure {
  let class = match error {
    DataClientError::Schema => MetadataErrorClass::Schema,
    DataClientError::Malformed => MetadataErrorClass::Malformed,
    DataClientError::MissingRow => MetadataErrorClass::MissingRow,
    DataClientError::MissingJoin => MetadataErrorClass::MissingJoin,
    DataClientError::UnsupportedLanguage => MetadataErrorClass::Unsupported,
    DataClientError::Status(status) if *status == andromeda_abi::AN_STATUS_NOT_FOUND => MetadataErrorClass::MissingRow,
    DataClientError::Status(status) if *status == andromeda_abi::AN_STATUS_VERSION => MetadataErrorClass::Schema,
    DataClientError::Status(status) if *status == AN_STATUS_NOT_READY => MetadataErrorClass::NotReady,
    DataClientError::Status(status) if *status == AN_STATUS_STALE => MetadataErrorClass::Stale,
    DataClientError::Status(status) if *status == AN_STATUS_REVOKED => MetadataErrorClass::Revoked,
    DataClientError::Status(_) => MetadataErrorClass::Malformed
  };
  MetadataFailure {
    stage: if matches!(stage, MetadataStage::Territory) && class == MetadataErrorClass::MissingJoin {
      MetadataStage::PlaceNameJoin
    } else {
      stage
    },
    class,
    origin: if stage == MetadataStage::Territory && matches!(error, DataClientError::MissingRow) {
      MetadataFailureOrigin::TerritoryTypeRowMissing
    } else {
      MetadataFailureOrigin::Generic
    }
  }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum MetadataStage {
  CurrentWorld,
  HomeWorld,
  Territory,
  PlaceNameJoin,
  ClassJob,
  OnlineStatus
}

impl MetadataStage {
  pub(super) fn label(self) -> &'static str {
    match self {
      Self::CurrentWorld => "current-world",
      Self::HomeWorld => "home-world",
      Self::Territory => "territory",
      Self::PlaceNameJoin => "place-name-join",
      Self::ClassJob => "job",
      Self::OnlineStatus => "status"
    }
  }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum MetadataErrorClass {
  MissingRow,
  MissingJoin,
  NotReady,
  Stale,
  Revoked,
  Schema,
  Malformed,
  Unsupported
}

impl MetadataErrorClass {
  pub(super) fn label(self) -> &'static str {
    match self {
      Self::MissingRow => "missing-row",
      Self::MissingJoin => "missing-join",
      Self::NotReady => "not-ready",
      Self::Stale => "stale",
      Self::Revoked => "revoked",
      Self::Schema => "schema",
      Self::Malformed => "malformed",
      Self::Unsupported => "unsupported"
    }
  }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct MetadataFailure {
  pub(super) stage: MetadataStage,
  pub(super) class: MetadataErrorClass,
  pub(super) origin: MetadataFailureOrigin
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum MetadataFailureOrigin {
  Generic,
  TerritoryTypeRowMissing
}

impl MetadataFailure {
  pub(super) fn is_typed_territory_row_missing(self) -> bool {
    self.origin == MetadataFailureOrigin::TerritoryTypeRowMissing
  }
}

#[derive(Clone, Copy)]
struct ClearContext {
  sequence: u64,
  input_age_millis: u64,
  hold_authorized: bool,
  metadata: Option<MetadataFailure>
}

impl Default for ClearContext {
  fn default() -> Self {
    Self {
      sequence: 0,
      input_age_millis: 0,
      hold_authorized: false,
      metadata: None
    }
  }
}

#[derive(Clone, Copy)]
struct ClearRecord {
  occurred_millis: u64,
  sequence: u64,
  input_age_millis: u64,
  hold_authorized: bool,
  cause: ClearCause,
  metadata: Option<MetadataFailure>
}

#[derive(Clone, Copy)]
pub(super) struct ClearDiagnostics {
  pub(super) latest: Option<ClearCause>,
  pub(super) event_count: u64,
  deferred_territory_missing_row_count: u64,
  deferred_territory_missing_row_at: Option<u64>,
  records: [Option<ClearRecord>; 4],
  next: usize,
  last: Option<ClearRecord>,
  context: ClearContext
}

impl Default for ClearDiagnostics {
  fn default() -> Self {
    Self {
      latest: None,
      event_count: 0,
      deferred_territory_missing_row_count: 0,
      deferred_territory_missing_row_at: None,
      records: [None; 4],
      next: 0,
      last: None,
      context: ClearContext::default()
    }
  }
}

fn now_millis() -> u64 {
  static ORIGIN: OnceLock<Instant> = OnceLock::new();
  ORIGIN
    .get_or_init(Instant::now)
    .elapsed()
    .as_millis()
    .min(u64::MAX as u128) as u64
}

impl ClearDiagnostics {
  pub(super) fn set_input(&mut self, sequence: u64, input_age_millis: u64, hold_authorized: bool) {
    self.context.sequence = sequence;
    self.context.input_age_millis = input_age_millis;
    self.context.hold_authorized = hold_authorized;
    self.context.metadata = None;
  }

  pub(super) fn set_metadata(&mut self, metadata: MetadataFailure) {
    self.context.metadata = Some(metadata);
  }

  pub(super) fn record_held_territory_missing_row_deferred(&mut self) {
    self.deferred_territory_missing_row_count = self.deferred_territory_missing_row_count.saturating_add(1);
    self.deferred_territory_missing_row_at = Some(now_millis());
    self.context.metadata = None;
  }

  pub(super) fn record(&mut self, cause: ClearCause) {
    let record = ClearRecord {
      occurred_millis: now_millis(),
      sequence: self.context.sequence,
      input_age_millis: self.context.input_age_millis,
      hold_authorized: self.context.hold_authorized,
      cause,
      metadata: self.context.metadata
    };
    self.records[self.next] = Some(record);
    self.next = (self.next + 1) % self.records.len();
    self.last = Some(record);
    self.latest = Some(cause);
    self.event_count = self.event_count.saturating_add(1);
    self.context.metadata = None;
  }

  pub(super) fn status(&self) -> String {
    let deferred = self.deferred_territory_missing_row_at.map_or_else(
      || "; held territory missing-row deferred: none".to_owned(),
      |occurred| {
        format!(
          "; held territory missing-row deferred: {}ms ago; count: {}",
          now_millis().saturating_sub(occurred),
          self.deferred_territory_missing_row_count
        )
      }
    );
    let Some(record) = self.last else {
      return format!("last clear: none; event count: 0{deferred}");
    };
    let metadata = record.metadata.map_or_else(String::new, |failure| {
      format!(
        "; metadata stage: {}; class: {}",
        failure.stage.label(),
        failure.class.label()
      )
    });
    format!(
      "last clear: {}ms ago; sequence: {}; input age: {}ms; held before: {}; cause: {}{}; event count: {}{}",
      now_millis().saturating_sub(record.occurred_millis),
      record.sequence,
      record.input_age_millis,
      record.hold_authorized,
      record.cause.label(),
      metadata,
      self.event_count,
      deferred
    )
  }
}
