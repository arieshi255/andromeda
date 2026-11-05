use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::thread::ThreadId;

static LANE: OnceLock<Mutex<()>> = OnceLock::new();
static PENDING_HANDOFF: OnceLock<Mutex<VecDeque<(ThreadId, ThreadId)>>> = OnceLock::new();

fn lane() -> &'static Mutex<()> {
  LANE.get_or_init(|| Mutex::new(()))
}

fn pending() -> &'static Mutex<VecDeque<(ThreadId, ThreadId)>> {
  PENDING_HANDOFF.get_or_init(|| Mutex::new(VecDeque::new()))
}

pub(super) struct RenderLaneGuard {
  _guard: MutexGuard<'static, ()>
}

/// The render lane is deliberately nonblocking.  A concurrent owner change is
/// queued and is consumed by the replacement thread after the current lane
/// invocation returns.
pub(super) fn try_enter() -> Option<RenderLaneGuard> {
  let guard = lane().try_lock().ok()?;
  Some(RenderLaneGuard { _guard: guard })
}

pub(super) fn defer(previous: ThreadId, replacement: ThreadId) {
  if previous == replacement {
    return;
  }
  let mut desired = pending().lock().unwrap_or_else(|poisoned| poisoned.into_inner());
  if desired.back().is_some_and(|last| *last == (previous, replacement)) {
    return;
  }
  desired.push_back((previous, replacement));
}

pub(super) fn peek() -> Option<(ThreadId, ThreadId)> {
  pending()
    .lock()
    .unwrap_or_else(|poisoned| poisoned.into_inner())
    .front()
    .copied()
}

pub(super) fn commit(previous: ThreadId, replacement: ThreadId) -> bool {
  let mut desired = pending().lock().unwrap_or_else(|poisoned| poisoned.into_inner());
  if desired.front().copied() == Some((previous, replacement)) {
    desired.pop_front();
    true
  } else {
    false
  }
}

pub(super) fn discard_stale(previous: ThreadId, replacement: ThreadId) -> bool {
  commit(previous, replacement)
}

pub(super) fn has_pending_for(replacement: ThreadId, previous: Option<ThreadId>) -> bool {
  let Some(mut expected) = previous else {
    return false;
  };
  let desired = pending().lock().unwrap_or_else(|poisoned| poisoned.into_inner());
  for (from, to) in desired.iter() {
    if *from != expected {
      break;
    }
    if *to == replacement {
      return true;
    }
    expected = *to;
  }
  false
}

#[cfg(test)]
pub(super) fn clear() {
  pending()
    .lock()
    .unwrap_or_else(|poisoned| poisoned.into_inner())
    .clear();
}
