//! Bounded DX11 lifecycle diagnostics; the observer never touches COM or host locks.

use std::{
  cell::RefCell,
  sync::{
    Once,
    atomic::{AtomicU64, Ordering}
  },
  time::{Duration, Instant}
};

pub(crate) static PRESENT: AtomicU64 = AtomicU64::new(0);
pub(crate) static PRESENT1: AtomicU64 = AtomicU64::new(0);
pub(crate) static ACCEPTED: AtomicU64 = AtomicU64::new(0);
pub(crate) static REJECTED: AtomicU64 = AtomicU64::new(0);
pub(crate) static FRAMES: AtomicU64 = AtomicU64::new(0);
pub(crate) static ERRORS: AtomicU64 = AtomicU64::new(0);
static START: Once = Once::new();
const INTERVAL: Duration = Duration::from_secs(5);

thread_local! {
  static DETAILS: RefCell<[Option<(usize, &'static str, Instant)>; 4]> = const { RefCell::new([None; 4]) };
}

pub(crate) fn count(counter: &AtomicU64) {
  counter.fetch_add(1, Ordering::Relaxed);
}

/// Separate selection, host and candidate lanes prevent per-frame stage alternation
/// from producing log spam. Details are formatted only when a report is emitted.
pub(crate) fn detail(lane: usize, key: usize, state: &'static str, message: impl FnOnce() -> String) {
  let emit = DETAILS.with(|details| {
    let mut details = details.borrow_mut();
    let slot = &mut details[lane];
    if let Some((previous_key, previous_state, at)) = slot {
      if (*previous_key == key && *previous_state == state) || at.elapsed() < INTERVAL {
        return false;
      }
    }
    *slot = Some((key, state, Instant::now()));
    true
  });
  if emit {
    log::debug!(
      "DX11 lifecycle: chain={key:#x} thread={:?} state={state} {}",
      std::thread::current().id(),
      message()
    );
  }
}

pub(crate) fn start() {
  START.call_once(|| {
    if let Err(error) = std::thread::Builder::new().name("dx11-diagnostics".into()).spawn(|| {
      let mut previous = [0; 6];
      loop {
        std::thread::sleep(INTERVAL);
        let current = [&PRESENT, &PRESENT1, &ACCEPTED, &REJECTED, &FRAMES, &ERRORS]
          .map(|counter| counter.load(Ordering::Relaxed));
        // Stay quiet until the first outer application Present, then keep reporting
        // even if callbacks cease. Zero callbacks can also mean minimized/idle.
        if current[0] == 0 && current[1] == 0 {
          continue;
        }
        let delta: [u64; 6] = std::array::from_fn(|i| current[i].wrapping_sub(previous[i]));
        log::debug!("DX11 activity (~5s): Present={} Present1={} accepted={} rejected={} completed_frames={} errors={} (zero Presents may mean idle/minimized or lost interception)", delta[0], delta[1], delta[2], delta[3], delta[4], delta[5]);
        previous = current;
      }
    }) {
      log::warn!("DX11 activity observer unavailable: {error}");
    }
  });
}
