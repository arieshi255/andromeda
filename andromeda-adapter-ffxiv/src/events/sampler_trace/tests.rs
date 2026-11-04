use super::*;
use andromeda_native::support::ProviderError;
use std::{cell::RefCell, sync::Once};

struct Capture;
thread_local! { static RECORDS: RefCell<Option<Vec<String>>> = const { RefCell::new(None) }; }
impl log::Log for Capture {
  fn enabled(&self, _: &log::Metadata<'_>) -> bool {
    true
  }
  fn log(&self, record: &log::Record<'_>) {
    RECORDS.with(|slot| {
      if let Some(lines) = slot.borrow_mut().as_mut() {
        lines.push(format!("{} {}", record.level(), record.args()));
      }
    });
  }
  fn flush(&self) {}
}

fn capture(action: impl FnOnce()) -> Vec<String> {
  static START: Once = Once::new();
  static LOGGER: Capture = Capture;
  START.call_once(|| {
    log::set_logger(&LOGGER).expect("test log capture");
    log::set_max_level(log::LevelFilter::Info);
  });
  RECORDS.with(|slot| *slot.borrow_mut() = Some(Vec::new()));
  action();
  RECORDS.with(|slot| slot.borrow_mut().take().unwrap())
}

#[test]
fn first_error_is_logged_without_a_prior_ready_sample_and_repeats_are_quiet() {
  let lines = capture(|| {
    let trace = Trace::new();
    let now = Instant::now();
    let error = Error::Context(ContextError::Provider(ProviderError::ReadFailed));
    for _ in 0..500 {
      trace.tick();
      trace.report_at("character-copy", error, now);
    }
    trace.report_at("game-main", Error::Context(ContextError::SignatureNotFound), now);
    trace.report_at("native-sample-ready", Error::None, now);
  });
  assert_eq!(lines.len(), 3);
  assert!(
    lines[0].contains("WARN [presence-sampler-v1] stage=character-copy error=Context(Provider(ReadFailed)) ticks=1")
  );
  assert!(lines[1].contains("stage=game-main error=Context(SignatureNotFound) ticks=500"));
  assert!(lines[2].contains("INFO [presence-sampler-v1] stage=native-sample-ready"));
}

#[test]
fn heartbeat_shows_ticks_advancing_without_a_state_change_and_then_stops() {
  let lines = capture(|| {
    let trace = Trace::new();
    let now = Instant::now();
    trace.report_at("local-player-absent", Error::None, now);
    for step in 1..=MAX_HEARTBEATS + 3 {
      trace.tick();
      trace.report_at("local-player-absent", Error::None, now + HEARTBEAT_INTERVAL * step);
    }
  });
  assert_eq!(lines.len(), 1 + MAX_HEARTBEATS as usize);
  assert!(lines[0].contains("ticks=0 heartbeat=false"));
  assert!(lines[1].contains("ticks=1 heartbeat=true"));
  assert!(
    lines
      .last()
      .unwrap()
      .contains(&format!("ticks={} heartbeat=true", MAX_HEARTBEATS))
  );
}

#[test]
fn alternating_failures_are_capped_but_shutdown_keeps_the_last_stage() {
  let lines = capture(|| {
    let trace = Trace::new();
    let now = Instant::now();
    for index in 0..MAX_REPORTS * 2 {
      trace.tick();
      trace.report_at(
        if index % 2 == 0 { "game-main" } else { "territory-read" },
        Error::Context(ContextError::NotReadable),
        now
      );
    }
    trace.context("login-local-player", ContextError::Provider(ProviderError::Unavailable));
    trace.stopped();
  });
  assert_eq!(
    lines.len(),
    MAX_REPORTS as usize + 2,
    "capped messages + limit notice + fatal report"
  );
  assert!(lines[lines.len() - 2].contains("diagnostic report limit reached"));
  let last = lines.last().unwrap();
  assert!(last.contains("sampler-stopped ticks=192"));
  assert!(last.contains("login-local-player"));
  assert!(last.contains("Provider(Unavailable)"));
}

#[test]
fn diagnostic_lock_contention_does_not_block_sampling_or_shutdown_logging() {
  let lines = capture(|| {
    let trace = Trace::new();
    let _held = trace.state.lock().unwrap();
    trace.state("native-sample-ready");
    trace.stopped();
  });
  assert_eq!(lines.len(), 1);
  assert!(lines[0].contains("sampler-stopped ticks=0 last=None"));
}
