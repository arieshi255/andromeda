//! Copied FFXIV condition samples and change records.
//!
//! The producer calls [`ConditionStream::observe_complete`] once per Framework
//! observation, after copying a complete 112-byte sample.  This type owns no
//! native pointer and never calls into the game.  All public operations take
//! the stream lock for their complete operation; in particular, `subscribe`
//! returns the initial snapshot and its cursor from one lock acquisition.
//!
//! The stream is intentionally independent of delivery.  A later adapter layer
//! may poll [`ConditionSubscription`] on its selected delivery owner and copy
//! the returned records.  It must not hold any adapter or native lock while
//! calling `observe_complete`, `observe_missing`, `snapshot`, or `poll`.

use andromeda_abi::AnHeader;
use andromeda_ffxiv_api::condition::{
  AnFfxivConditionEventV1, AnFfxivConditionSnapshotV1, CONDITION_ABI_MAJOR, CONDITION_ABI_MINOR, CONDITION_FLAG_COUNT,
  EVENT_PRODUCER_READY, EVENT_RESYNC_REPLACEMENT, EVENT_STATE_KNOWN, KIND_CHANGED, KIND_RESYNC,
  RESYNC_REASON_MISSING_SAMPLE, RESYNC_REASON_NONE, RESYNC_REASON_OVERRUN, SNAPSHOT_PRODUCER_READY,
  SNAPSHOT_STATE_KNOWN
};
use std::sync::{Arc, Mutex};

/// The fixed ring capacity required by the condition contract.
pub(crate) const RETENTION: usize = 256;

/// A complete Framework observation.  A caller must not pass a partial or
/// incrementally updated condition table.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct FrameworkConditionSample {
  pub flags: [u8; CONDITION_FLAG_COUNT]
}

impl From<[u8; CONDITION_FLAG_COUNT]> for FrameworkConditionSample {
  fn from(flags: [u8; CONDITION_FLAG_COUNT]) -> Self {
    Self { flags }
  }
}

#[derive(Clone, Copy)]
struct State {
  owner_generation: u64,
  sequence: u64,
  continuity_epoch: u64,
  retention_overwrites: u64,
  condition_flags: [u8; CONDITION_FLAG_COUNT],
  producer_ready: bool,
  state_known: bool,
  needs_replacement: bool,
  closed: bool,
  events: [AnFfxivConditionEventV1; RETENTION]
}

impl State {
  fn new(owner_generation: u64) -> Self {
    Self {
      owner_generation,
      sequence: 0,
      continuity_epoch: 0,
      retention_overwrites: 0,
      condition_flags: [0; CONDITION_FLAG_COUNT],
      // The stream is ready to accept a copied Framework sample immediately,
      // but its state is unknown until the first complete sample arrives.
      producer_ready: true,
      state_known: false,
      needs_replacement: false,
      closed: false,
      events: [AnFfxivConditionEventV1::default(); RETENTION]
    }
  }

  fn flags(&self) -> u32 {
    (if self.producer_ready { SNAPSHOT_PRODUCER_READY } else { 0 }) |
      (if self.state_known { SNAPSHOT_STATE_KNOWN } else { 0 })
  }

  fn close(&mut self) {
    self.closed = true;
    self.producer_ready = false;
    self.state_known = false;
    self.needs_replacement = false;
    self.condition_flags = [0; CONDITION_FLAG_COUNT];
  }

  fn snapshot(&self) -> AnFfxivConditionSnapshotV1 {
    AnFfxivConditionSnapshotV1 {
      header: snapshot_header(),
      flags: self.flags(),
      reserved: 0,
      owner_generation: self.owner_generation,
      sequence: self.sequence,
      continuity_epoch: self.continuity_epoch,
      retention_overwrites: self.retention_overwrites,
      condition_flags: self.condition_flags
    }
  }

  /// Check every sequence and overwrite counter before changing the snapshot.
  /// This makes counter exhaustion fail closed rather than publishing a
  /// partially applied Framework sample.
  fn can_append(&self, count: usize) -> bool {
    let mut sequence = self.sequence;
    let mut overwrites = self.retention_overwrites;
    for _ in 0..count {
      let Some(next) = sequence.checked_add(1) else {
        return false;
      };
      sequence = next;
      if sequence > RETENTION as u64 {
        let Some(next_overwrites) = overwrites.checked_add(1) else {
          return false;
        };
        overwrites = next_overwrites;
      }
    }
    true
  }

  fn append(&mut self, mut event: AnFfxivConditionEventV1) -> bool {
    let Some(sequence) = self.sequence.checked_add(1) else {
      self.close();
      return false;
    };
    if sequence > RETENTION as u64 {
      let Some(overwrites) = self.retention_overwrites.checked_add(1) else {
        self.close();
        return false;
      };
      self.retention_overwrites = overwrites;
    }
    self.sequence = sequence;
    event.sequence = sequence;
    self.events[((sequence - 1) % RETENTION as u64) as usize] = event;
    true
  }
}

/// A stream of copied condition records.  The mutex is the publication
/// boundary: a complete snapshot is installed before any records for it are
/// appended to the ring.
pub(crate) struct ConditionStream(Mutex<State>);

impl ConditionStream {
  pub(crate) fn new(owner_generation: u64) -> Self {
    Self(Mutex::new(State::new(owner_generation)))
  }

  /// Copy the current state.  This does not read the game or publish an event.
  /// A poisoned stream fails closed and returns an unknown snapshot.
  pub(crate) fn snapshot(&self) -> AnFfxivConditionSnapshotV1 {
    self
      .0
      .lock()
      .map(|state| state.snapshot())
      .unwrap_or_else(|_| unknown_snapshot())
  }

  /// Install one complete sample from one Framework observation.
  ///
  /// The first sample seeds quietly.  Later samples emit one CHANGED record
  /// per normalized byte, in ascending index order.  Every record contains a
  /// copy of the complete post-sample snapshot.
  pub(crate) fn observe_complete(&self, sample: FrameworkConditionSample) -> bool {
    let Ok(mut state) = self.0.lock() else { return false };
    if state.closed {
      return false;
    }

    let mut normalized = [0; CONDITION_FLAG_COUNT];
    for (out, input) in normalized.iter_mut().zip(sample.flags) {
      *out = u8::from(input != 0);
    }

    if !state.state_known {
      let replacement = state.needs_replacement;
      if replacement && !state.can_append(1) {
        state.close();
        return false;
      }
      state.condition_flags = normalized;
      state.state_known = true;
      state.needs_replacement = false;
      if replacement {
        let event = state_event(&state, KIND_RESYNC, RESYNC_REASON_MISSING_SAMPLE, true, 0, 0);
        return state.append(event);
      }
      return true;
    }

    let mut changed = [false; CONDITION_FLAG_COUNT];
    let mut count = 0;
    for index in 0..CONDITION_FLAG_COUNT {
      changed[index] = state.condition_flags[index] != normalized[index];
      count += usize::from(changed[index]);
    }
    if count == 0 {
      return true;
    }
    if !state.can_append(count) {
      state.close();
      return false;
    }

    // Publish the entire copied sample before appending any change record.
    state.condition_flags = normalized;
    for index in 0..CONDITION_FLAG_COUNT {
      if changed[index] {
        let event = state_event(
          &state,
          KIND_CHANGED,
          RESYNC_REASON_NONE,
          false,
          index as u32,
          normalized[index]
        );
        if !state.append(event) {
          return false;
        }
      }
    }
    true
  }

  /// Record one missing Framework sample after readiness.  The first missing
  /// sample invalidates once, advances the continuity epoch, and emits an
  /// unknown RESYNC.  Repeated missing samples while already unknown are quiet.
  pub(crate) fn observe_missing(&self) -> bool {
    let Ok(mut state) = self.0.lock() else { return false };
    if state.closed || !state.state_known {
      return !state.closed;
    }
    let Some(epoch) = state.continuity_epoch.checked_add(1) else {
      state.close();
      return false;
    };
    if !state.can_append(1) {
      state.close();
      return false;
    }
    state.continuity_epoch = epoch;
    state.condition_flags = [0; CONDITION_FLAG_COUNT];
    state.state_known = false;
    state.needs_replacement = true;
    let event = state_event(&state, KIND_RESYNC, RESYNC_REASON_MISSING_SAMPLE, true, 0, 0);
    state.append(event)
  }

  /// Close admission without publishing a final event.  All later samples and
  /// subscriptions are rejected; snapshots are unknown and zeroed.
  pub(crate) fn close(&self) {
    if let Ok(mut state) = self.0.lock() {
      state.close();
    }
  }

  /// Alias used by failure paths so failure and ordinary close share the same
  /// unknown/no-post-close-events behavior.
  pub(crate) fn fail(&self) {
    self.close();
  }

  /// Atomically capture both the current head and a quiet initial snapshot.
  pub(crate) fn subscribe(
    self: &Arc<Self>
  ) -> Result<(ConditionSubscription, AnFfxivConditionSnapshotV1), SubscribeError> {
    let Ok(state) = self.0.lock() else {
      return Err(SubscribeError::Closed);
    };
    if state.closed {
      return Err(SubscribeError::Closed);
    }
    let Some(next_sequence) = state.sequence.checked_add(1) else {
      drop(state);
      self.close();
      return Err(SubscribeError::Closed);
    };
    let snapshot = state.snapshot();
    Ok((
      ConditionSubscription {
        stream: Arc::clone(self),
        next_sequence,
        lost_total: 0,
        closed: false
      },
      snapshot
    ))
  }
}

/// Subscription cursor.  Its cursor is delivery-owned; the producer never
/// advances it.  Polling updates the cursor only after copying a complete
/// record from the stream lock.
pub(crate) struct ConditionSubscription {
  stream: Arc<ConditionStream>,
  next_sequence: u64,
  lost_total: u64,
  closed: bool
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Poll {
  Empty,
  Event(AnFfxivConditionEventV1),
  Closed
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum SubscribeError {
  Closed
}

impl ConditionSubscription {
  pub(crate) fn poll(&mut self) -> Poll {
    if self.closed {
      return Poll::Closed;
    }
    let Ok(state) = self.stream.0.lock() else {
      self.closed = true;
      return Poll::Closed;
    };
    if state.closed {
      self.closed = true;
      return Poll::Closed;
    }
    let head = state.sequence;
    if self.next_sequence == 0 || self.next_sequence > head {
      return Poll::Empty;
    }

    let Some(distance) = head.checked_sub(self.next_sequence) else {
      self.closed = true;
      return Poll::Closed;
    };
    if distance >= RETENTION as u64 {
      // RESYNC replaces the entire pending interval through the captured
      // head, including records that still exist in the ring.  The count is
      // therefore the complete skipped interval, not just overwritten slots.
      let Some(lost_count) = distance.checked_add(1) else {
        self.closed = true;
        return Poll::Closed;
      };
      let Some(lost_total) = self.lost_total.checked_add(lost_count) else {
        self.closed = true;
        return Poll::Closed;
      };
      let snapshot = state.snapshot();
      let event = AnFfxivConditionEventV1 {
        header: event_header(),
        kind: KIND_RESYNC,
        owner_generation: snapshot.owner_generation,
        sequence: head,
        continuity_epoch: snapshot.continuity_epoch,
        lost_count,
        lost_total,
        flags: snapshot.flags | EVENT_RESYNC_REPLACEMENT,
        reason: RESYNC_REASON_OVERRUN,
        changed_index: 0,
        changed_value: 0,
        reserved: [0; 3],
        condition_flags: snapshot.condition_flags
      };
      self.lost_total = lost_total;
      self.next_sequence = match head.checked_add(1) {
        Some(next) => next,
        None => {
          self.closed = true;
          0
        }
      };
      return Poll::Event(event);
    }

    let mut event = state.events[((self.next_sequence - 1) % RETENTION as u64) as usize];
    // Producer records are copied with lost_total == 0.  Loss is a
    // subscription property, so every subsequently delivered retained record
    // carries this subscription's checked cumulative total.
    event.lost_total = self.lost_total;
    self.next_sequence = match self.next_sequence.checked_add(1) {
      Some(next) => next,
      None => {
        self.closed = true;
        0
      }
    };
    Poll::Event(event)
  }

  pub(crate) fn lost_total(&self) -> u64 {
    self.lost_total
  }
}

fn snapshot_header() -> AnHeader {
  AnHeader {
    struct_size: std::mem::size_of::<AnFfxivConditionSnapshotV1>() as u32,
    major: CONDITION_ABI_MAJOR,
    minor: CONDITION_ABI_MINOR
  }
}

fn event_header() -> AnHeader {
  AnHeader {
    struct_size: std::mem::size_of::<AnFfxivConditionEventV1>() as u32,
    major: CONDITION_ABI_MAJOR,
    minor: CONDITION_ABI_MINOR
  }
}

fn unknown_snapshot() -> AnFfxivConditionSnapshotV1 {
  AnFfxivConditionSnapshotV1 {
    header: snapshot_header(),
    ..AnFfxivConditionSnapshotV1::default()
  }
}

fn state_event(
  state: &State,
  kind: u32,
  reason: u32,
  replacement: bool,
  changed_index: u32,
  changed_value: u8
) -> AnFfxivConditionEventV1 {
  let flags = state.flags();
  AnFfxivConditionEventV1 {
    header: event_header(),
    kind,
    owner_generation: state.owner_generation,
    sequence: 0,
    continuity_epoch: state.continuity_epoch,
    lost_count: 0,
    lost_total: 0,
    flags: (if flags & SNAPSHOT_PRODUCER_READY != 0 {
      EVENT_PRODUCER_READY
    } else {
      0
    }) | (if flags & SNAPSHOT_STATE_KNOWN != 0 { EVENT_STATE_KNOWN } else { 0 }) |
      (if replacement { EVENT_RESYNC_REPLACEMENT } else { 0 }),
    reason,
    changed_index,
    changed_value,
    reserved: [0; 3],
    condition_flags: state.condition_flags
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn sample(indices: &[(usize, u8)]) -> FrameworkConditionSample {
    let mut flags = [0; CONDITION_FLAG_COUNT];
    for &(index, value) in indices {
      flags[index] = value;
    }
    flags.into()
  }

  #[test]
  fn seed_normalizes_quietly_and_changes_are_complete_ascending_records() {
    let stream = Arc::new(ConditionStream::new(41));
    let (mut subscription, initial) = stream.subscribe().unwrap();
    assert_eq!(initial.sequence, 0);
    assert_eq!(initial.flags, SNAPSHOT_PRODUCER_READY);

    assert!(stream.observe_complete(sample(&[(0, 2), (111, 1)])));
    assert_eq!(stream.snapshot().sequence, 0);
    assert_eq!(stream.snapshot().condition_flags[0], 1);
    assert_eq!(stream.snapshot().condition_flags[111], 1);

    // 1 -> 2 is not a transition because both values normalize to one.
    assert!(stream.observe_complete(sample(&[(0, 1), (111, 2)])));
    assert_eq!(stream.snapshot().sequence, 0);

    assert!(stream.observe_complete(sample(&[(111, 0)])));
    assert_eq!(stream.snapshot().sequence, 2);
    let Poll::Event(first) = subscription.poll() else {
      panic!("first event missing")
    };
    let Poll::Event(second) = subscription.poll() else {
      panic!("second event missing")
    };
    assert_eq!((first.sequence, first.changed_index, first.changed_value), (1, 0, 0));
    assert_eq!(
      (second.sequence, second.changed_index, second.changed_value),
      (2, 111, 0)
    );
    assert_eq!(first.kind, KIND_CHANGED);
    assert_eq!(second.kind, KIND_CHANGED);
    assert_eq!(first.reason, RESYNC_REASON_NONE);
    assert_eq!(first.condition_flags, stream.snapshot().condition_flags);
    assert_eq!(second.condition_flags, [0; CONDITION_FLAG_COUNT]);
    assert!(matches!(subscription.poll(), Poll::Empty));
  }

  #[test]
  fn missing_invalidates_once_and_resume_is_replacement_not_changed() {
    let stream = Arc::new(ConditionStream::new(9));
    let (mut subscription, _) = stream.subscribe().unwrap();
    stream.observe_complete(sample(&[(0, 1), (111, 1)]));
    assert!(stream.observe_missing());
    let missing = stream.snapshot();
    assert_eq!(missing.sequence, 1);
    assert_eq!(missing.continuity_epoch, 1);
    assert_eq!(missing.flags, SNAPSHOT_PRODUCER_READY);
    assert_eq!(missing.condition_flags, [0; CONDITION_FLAG_COUNT]);
    assert!(stream.observe_missing());
    assert_eq!(stream.snapshot().sequence, 1);
    assert_eq!(stream.snapshot().continuity_epoch, 1);

    assert!(stream.observe_complete(sample(&[(0, 0), (111, 1)])));
    let resumed = stream.snapshot();
    assert_eq!(resumed.sequence, 2);
    assert_eq!(resumed.flags, SNAPSHOT_PRODUCER_READY | SNAPSHOT_STATE_KNOWN);
    let Poll::Event(missing_event) = subscription.poll() else {
      panic!("missing event absent")
    };
    let Poll::Event(resume_event) = subscription.poll() else {
      panic!("resume event absent")
    };
    assert_eq!(missing_event.kind, KIND_RESYNC);
    assert_eq!(missing_event.reason, RESYNC_REASON_MISSING_SAMPLE);
    assert_eq!(resume_event.kind, KIND_RESYNC);
    assert_eq!(resume_event.reason, RESYNC_REASON_MISSING_SAMPLE);
    assert_ne!(resume_event.kind, KIND_CHANGED);
    assert_eq!(resume_event.condition_flags, resumed.condition_flags);
  }

  #[test]
  fn overrun_returns_atomic_head_snapshot_and_cumulative_loss() {
    let stream = Arc::new(ConditionStream::new(3));
    let (mut subscription, _) = stream.subscribe().unwrap();
    stream.observe_complete(sample(&[]));
    for index in 0..300 {
      stream.observe_complete(sample(&[(0, u8::from(index % 2 == 0))]));
    }
    let snapshot = stream.snapshot();
    assert_eq!(snapshot.sequence, 300);
    assert_eq!(snapshot.retention_overwrites, 44);
    let Poll::Event(overrun) = subscription.poll() else {
      panic!("overrun absent")
    };
    assert_eq!(overrun.kind, KIND_RESYNC);
    assert_eq!(overrun.reason, RESYNC_REASON_OVERRUN);
    assert_eq!(overrun.sequence, snapshot.sequence);
    assert_eq!(overrun.lost_count, 300);
    assert_eq!(overrun.lost_total, 300);
    assert_eq!(overrun.condition_flags, snapshot.condition_flags);
    assert_eq!(subscription.lost_total(), 300);
    assert!(matches!(subscription.poll(), Poll::Empty));

    // A retained ordinary change inherits the subscription loss total.
    stream.observe_complete(sample(&[(0, 1)]));
    let Poll::Event(after_first_overrun) = subscription.poll() else {
      panic!("post-overrun change absent")
    };
    assert_eq!(after_first_overrun.kind, KIND_CHANGED);
    assert_eq!(after_first_overrun.lost_count, 0);
    assert_eq!(after_first_overrun.lost_total, 300);

    for index in 0..300 {
      stream.observe_complete(sample(&[(0, u8::from(index % 2 == 1))]));
    }
    let second_snapshot = stream.snapshot();
    assert_eq!(second_snapshot.sequence, 601);
    let Poll::Event(second_overrun) = subscription.poll() else {
      panic!("second overrun absent")
    };
    assert_eq!(second_overrun.sequence, second_snapshot.sequence);
    assert_eq!(second_overrun.lost_count, 300);
    assert_eq!(second_overrun.lost_total, 600);
    assert_eq!(subscription.lost_total(), 600);

    stream.observe_missing();
    let Poll::Event(missing) = subscription.poll() else {
      panic!("post-overrun missing event absent")
    };
    assert_eq!(missing.kind, KIND_RESYNC);
    assert_eq!(missing.lost_total, 600);
    stream.observe_complete(sample(&[(0, 1)]));
    let Poll::Event(resumed) = subscription.poll() else {
      panic!("post-overrun resume event absent")
    };
    assert_eq!(resumed.kind, KIND_RESYNC);
    assert_eq!(resumed.lost_total, 600);
  }

  #[test]
  fn close_and_counter_exhaustion_fail_closed() {
    let stream = Arc::new(ConditionStream::new(1));
    let (mut subscription, _) = stream.subscribe().unwrap();
    stream.observe_complete(sample(&[]));
    stream.close();
    let closed = stream.snapshot();
    assert_eq!(closed.flags, 0);
    assert_eq!(closed.condition_flags, [0; CONDITION_FLAG_COUNT]);
    assert!(matches!(subscription.poll(), Poll::Closed));
    assert!(!stream.observe_complete(sample(&[(0, 1)])));

    let stream = Arc::new(ConditionStream::new(2));
    stream.observe_complete(sample(&[]));
    stream.0.lock().unwrap().sequence = u64::MAX;
    assert!(!stream.observe_complete(sample(&[(0, 1)])));
    assert_eq!(stream.snapshot().flags, 0);

    let stream = Arc::new(ConditionStream::new(3));
    stream.observe_complete(sample(&[]));
    stream.0.lock().unwrap().continuity_epoch = u64::MAX;
    assert!(!stream.observe_missing());
    assert_eq!(stream.snapshot().flags, 0);
  }

  #[test]
  fn caller_mutation_after_seed_cannot_mutate_copied_snapshot() {
    let stream = ConditionStream::new(5);
    let mut copied = [0; CONDITION_FLAG_COUNT];
    copied[0] = 7;
    stream.observe_complete(copied.into());
    copied[0] = 0;
    assert_eq!(copied[0], 0);
    assert_eq!(stream.snapshot().condition_flags[0], 1);
  }
}
