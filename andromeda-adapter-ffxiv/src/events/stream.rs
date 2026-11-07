//! Copied producer values only. No native receiver or parameter survives ingress.
use std::sync::Mutex;

pub(crate) const RETENTION: usize = 256;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum ClientState {
  #[default]
  Unknown,
  LoggedOut,
  LoggedIn
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct Event {
  pub sequence: u64,
  pub logout: bool,
  pub parameters: Option<(i32, i32)>,
  pub state: ClientState
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct Snapshot {
  pub sequence: u64,
  pub overwrites: u64,
  pub ready: bool,
  pub state: ClientState
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Pending {
  Empty,
  Event(Event),
  Resync { snapshot: Snapshot, lost: u64 }
}

struct State {
  snapshot: Snapshot,
  epoch: u64,
  armed: bool,
  closed: bool,
  events: [Event; RETENTION]
}

impl State {
  fn close(&mut self) {
    self.closed = true;
    self.armed = false;
    self.snapshot.ready = false;
    self.snapshot.state = ClientState::Unknown;
  }

  fn push(&mut self, logout: bool, parameters: Option<(i32, i32)>) {
    let Some(sequence) = self.snapshot.sequence.checked_add(1) else {
      self.close();
      return;
    };
    if sequence > RETENTION as u64 {
      let Some(overwrites) = self.snapshot.overwrites.checked_add(1) else {
        self.close();
        return;
      };
      self.snapshot.overwrites = overwrites;
    }
    self.snapshot.sequence = sequence;
    self.events[((sequence - 1) % RETENTION as u64) as usize] = Event {
      sequence,
      logout,
      parameters,
      state: self.snapshot.state
    };
  }
}

pub(crate) struct Stream(Mutex<State>);

impl Stream {
  pub fn new() -> Self {
    Self(Mutex::new(State {
      snapshot: Snapshot::default(),
      epoch: 0,
      armed: false,
      closed: false,
      events: [Event::default(); RETENTION]
    }))
  }

  pub fn snapshot(&self) -> Snapshot {
    self.0.lock().map(|state| state.snapshot).unwrap_or_default()
  }

  pub fn epoch(&self) -> Option<u64> {
    self.0.lock().ok().filter(|s| !s.closed).map(|s| s.epoch)
  }

  /// First reliable baseline is not a synthetic Login, even on a late load.
  pub fn baseline(&self, epoch: u64, logged_in: bool) {
    let Ok(mut state) = self.0.lock() else { return };
    if state.closed || state.epoch != epoch || state.snapshot.ready {
      return;
    }
    state.snapshot.ready = true;
    state.snapshot.state = if logged_in { ClientState::LoggedIn } else { ClientState::LoggedOut };
    state.armed = !logged_in;
  }

  pub fn sample(&self, epoch: u64, any_condition: bool, local_player: bool) {
    let Ok(mut state) = self.0.lock() else { return };
    if state.closed || !state.snapshot.ready || state.epoch != epoch || !state.armed || !any_condition || !local_player
    {
      return;
    }
    state.armed = false;
    state.snapshot.state = ClientState::LoggedIn;
    state.push(false, None);
  }

  pub fn logout(&self, parameters: Option<(i32, i32)>) {
    let Ok(mut state) = self.0.lock() else { return };
    if state.closed {
      return;
    }
    let Some(epoch) = state.epoch.checked_add(1) else {
      state.close();
      return;
    };
    state.epoch = epoch;
    state.armed = true;
    state.snapshot.ready = true;
    state.snapshot.state = ClientState::LoggedOut;
    state.push(true, parameters);
  }

  /// An authoritative lobby flag can supply both edges without a second native
  /// callback. First observation is a baseline; duplicate polls add no events.
  pub fn observe_lobby(&self, epoch: u64, logged_in: bool) -> Option<(u64, bool)> {
    let mut state = self.0.lock().ok()?;
    if state.closed || state.epoch != epoch {
      return None;
    }
    let next = if logged_in { ClientState::LoggedIn } else { ClientState::LoggedOut };
    if !state.snapshot.ready {
      state.snapshot.ready = true;
      state.snapshot.state = next;
      state.armed = !logged_in;
      return Some((state.epoch, false));
    }
    if state.snapshot.state == next {
      return Some((state.epoch, false));
    }
    if !logged_in {
      let Some(epoch) = state.epoch.checked_add(1) else {
        state.close();
        return None;
      };
      state.epoch = epoch;
    }
    state.snapshot.state = next;
    state.armed = !logged_in;
    state.push(!logged_in, None);
    (!state.closed).then_some((state.epoch, !logged_in))
  }

  pub fn close(&self) {
    if let Ok(mut state) = self.0.lock() {
      state.close();
    }
  }

  /// Read-only cursor lookup. Delivery, not ingress, advances a subscriber.
  pub fn pending(&self, next: u64) -> Pending {
    let Ok(state) = self.0.lock() else {
      return Pending::Empty;
    };
    let head = state.snapshot.sequence;
    if next == 0 || next > head {
      return Pending::Empty;
    }
    if head - next >= RETENTION as u64 {
      return Pending::Resync {
        snapshot: state.snapshot,
        lost: head - next + 1
      };
    }
    Pending::Event(state.events[((next - 1) % RETENTION as u64) as usize])
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn authoritative_lobby_edges_baseline_deduplicate_and_fence_previous_epochs() {
    let stream = Stream::new();
    assert_eq!(stream.observe_lobby(0, true), Some((0, false)));
    assert_eq!(stream.snapshot().sequence, 0);
    assert_eq!(stream.observe_lobby(0, false), Some((1, true)));
    assert_eq!(stream.observe_lobby(0, true), None);
    assert_eq!(stream.observe_lobby(1, false), Some((1, false)));
    assert_eq!(stream.observe_lobby(1, true), Some((1, false)));
    assert_eq!(stream.observe_lobby(1, true), Some((1, false)));
    assert_eq!(stream.snapshot().sequence, 2);
    assert_eq!(stream.snapshot().state, ClientState::LoggedIn);
    stream.close();
    assert_eq!(stream.observe_lobby(1, true), None);
    println!("RECOVERED_33_LOBBY_STREAM_BODY_DONE baseline=1 transitions=2");
  }

  #[test]
  fn late_baseline_and_condition_none_never_manufacture_login() {
    let stream = Stream::new();
    stream.baseline(0, true);
    stream.sample(0, false, false);
    stream.sample(0, true, true);
    assert_eq!(stream.snapshot().sequence, 0);
    assert_eq!(stream.snapshot().state, ClientState::LoggedIn);
    stream.logout(Some((2, 10000)));
    stream.sample(1, true, false);
    assert_eq!(stream.snapshot().sequence, 1);
    stream.sample(1, true, true);
    stream.sample(1, false, false);
    stream.sample(1, true, true);
    assert_eq!(stream.snapshot().sequence, 2);
    assert!(matches!(
      stream.pending(1),
      Pending::Event(Event {
        logout: true,
        parameters: Some((2, 10000)),
        ..
      })
    ));
    assert!(matches!(
      stream.pending(2),
      Pending::Event(Event {
        logout: false,
        parameters: None,
        ..
      })
    ));
  }

  #[test]
  fn unknown_samples_and_sample_racing_logout_are_rejected() {
    let stream = Stream::new();
    stream.sample(0, true, true);
    assert_eq!(stream.snapshot(), Snapshot::default());
    stream.baseline(0, false);
    let epoch = stream.epoch().unwrap();
    stream.logout(None);
    stream.sample(epoch, true, true);
    stream.baseline(epoch, true);
    assert_eq!(stream.snapshot().sequence, 1);
    assert_eq!(stream.snapshot().state, ClientState::LoggedOut);
    stream.sample(1, true, true);
    assert_eq!(stream.snapshot().sequence, 2);
  }

  #[test]
  fn fifo_overflow_requires_explicit_resync_without_consuming_a_cursor() {
    let stream = Stream::new();
    for code in 0..RETENTION + 4 {
      stream.logout(Some((2, code as i32)));
    }
    let snapshot = stream.snapshot();
    assert_eq!(snapshot.overwrites, 4);
    assert_eq!(stream.pending(1), Pending::Resync { snapshot, lost: 260 });
    assert!(matches!(
      stream.pending(5),
      Pending::Event(Event {
        sequence: 5,
        parameters: Some((2, 4)),
        ..
      })
    ));
    assert_eq!(stream.pending(261), Pending::Empty);
    assert_eq!(stream.snapshot(), snapshot);
  }

  #[test]
  fn close_and_counter_exhaustion_fail_closed_without_wrapping() {
    let stream = Stream::new();
    stream.0.lock().unwrap().snapshot.sequence = u64::MAX;
    stream.logout(None);
    assert_eq!(stream.epoch(), None);
    assert_eq!(stream.snapshot().sequence, u64::MAX);
    let stream = Stream::new();
    stream.0.lock().unwrap().epoch = u64::MAX;
    stream.logout(None);
    assert_eq!(stream.epoch(), None);
    assert_eq!(stream.snapshot().sequence, 0);
    let stream = Stream::new();
    stream.close();
    stream.baseline(0, false);
    stream.logout(None);
    assert_eq!(stream.snapshot().sequence, 0);
  }
}
