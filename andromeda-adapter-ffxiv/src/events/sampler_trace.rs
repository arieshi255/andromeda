//! Bounded diagnostic logging only; never used to authorize or suppress sampling.
use andromeda_native::support::{CallError, ContextError};
use std::{
  sync::{
    Mutex,
    atomic::{AtomicU64, Ordering}
  },
  time::{Duration, Instant}
};

const MAX_REPORTS: u32 = 96;
const MAX_HEARTBEATS: u32 = 12;
const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(10);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Error {
  None,
  Context(ContextError),
  Call(CallError)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Key {
  stage: &'static str,
  error: Error
}

struct State {
  last: Key,
  last_report: Instant,
  reports: u32,
  heartbeats: u32
}

pub(super) struct Trace {
  ticks: AtomicU64,
  state: Mutex<State>
}

impl Trace {
  pub fn new() -> Self {
    Self {
      ticks: AtomicU64::new(0),
      state: Mutex::new(State {
        last: Key {
          stage: "created",
          error: Error::None
        },
        last_report: Instant::now(),
        reports: 0,
        heartbeats: 0
      })
    }
  }

  pub fn tick(&self) {
    self.ticks.fetch_add(1, Ordering::Relaxed);
  }

  pub fn state(&self, stage: &'static str) {
    self.report(stage, Error::None);
  }

  pub fn context(&self, stage: &'static str, error: ContextError) {
    self.report(stage, Error::Context(error));
  }

  pub fn call(&self, stage: &'static str, error: CallError) {
    self.report(stage, Error::Call(error));
  }

  fn report(&self, stage: &'static str, error: Error) {
    self.report_at(stage, error, Instant::now());
  }

  fn report_at(&self, stage: &'static str, error: Error, now: Instant) {
    // Diagnostics must not block the Framework thread on another log report.
    let Ok(mut state) = self.state.try_lock() else { return };
    let key = Key { stage, error };
    let changed = state.last != key;
    state.last = key;
    let heartbeat = !changed &&
      state.heartbeats < MAX_HEARTBEATS &&
      now.saturating_duration_since(state.last_report) >= HEARTBEAT_INTERVAL;
    if (!changed && !heartbeat) || state.reports >= MAX_REPORTS {
      return;
    }
    state.reports += 1;
    state.heartbeats += u32::from(heartbeat);
    state.last_report = now;
    let capped = state.reports == MAX_REPORTS;
    drop(state);
    let ticks = self.ticks.load(Ordering::Relaxed);
    if error == Error::None {
      log::info!("[presence-sampler-v1] stage={stage} ticks={ticks} heartbeat={heartbeat}");
    } else {
      log::warn!("[presence-sampler-v1] stage={stage} error={error:?} ticks={ticks} heartbeat={heartbeat}");
    }
    if capped {
      log::warn!("[presence-sampler-v1] diagnostic report limit reached; shutdown report remains enabled");
    }
  }

  /// Caller logs this once on the active -> inactive transition, even if the
  /// ordinary diagnostic budget has already been exhausted.
  pub fn stopped(&self) {
    let last = self.state.try_lock().ok().map(|state| state.last);
    let ticks = self.ticks.load(Ordering::Relaxed);
    log::warn!("[presence-sampler-v1] sampler-stopped ticks={ticks} last={last:?}");
  }
}

#[cfg(test)]
mod tests;
