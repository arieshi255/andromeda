//! Small, allocation-free admission gate used by native sessions.
//!
//! The gate deliberately has no mutex on the callback path.  Closing the gate
//! is a single atomic operation; work which won the race remains admitted and
//! keeps its guard until it returns.

use core::sync::atomic::{AtomicUsize, Ordering};
use std::{any::Any, sync::Arc};

const CLOSED: usize = 1usize << (usize::BITS - 1);
const COUNT_MASK: usize = !CLOSED;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AdmissionError;

struct Inner {
  state: AtomicUsize,
  /// Session/module ownership is attached to the gate itself. Every guard
  /// clones `Inner`, so admitted work retains this owner without allocating a
  /// per-call owner object.
  _owner: Option<Arc<dyn Any + Send + Sync>>
}

/// A cloneable owner of an admission gate.  Cloning does not open a closed
/// gate and is intended for a session/provider, not for individual calls.
#[derive(Clone)]
pub struct Admission {
  inner: Arc<Inner>
}

impl Admission {
  pub fn new() -> Self {
    Self {
      inner: Arc::new(Inner {
        state: AtomicUsize::new(0),
        _owner: None
      })
    }
  }

  /// Construct a gate whose admitted guards retain `owner` for their full
  /// lifetime. This is used by providers to keep loader/session state alive
  /// across provider drop and revocation.
  pub fn with_owner<T>(owner: Arc<T>) -> Self
  where
    T: Any + Send + Sync + 'static
  {
    Self {
      inner: Arc::new(Inner {
        state: AtomicUsize::new(0),
        _owner: Some(owner)
      })
    }
  }

  pub fn admit(&self) -> Result<AdmissionGuard, AdmissionError> {
    let mut state = self.inner.state.load(Ordering::Acquire);
    loop {
      if state & CLOSED != 0 {
        return Err(AdmissionError);
      }
      let count = state & COUNT_MASK;
      if count == COUNT_MASK {
        return Err(AdmissionError);
      }
      match self
        .inner
        .state
        .compare_exchange_weak(state, state + 1, Ordering::Acquire, Ordering::Acquire)
      {
        Ok(_) => {
          return Ok(AdmissionGuard {
            inner: Arc::clone(&self.inner)
          });
        }
        Err(next) => state = next
      }
    }
  }

  /// Close admission. Already admitted guards are intentionally unaffected.
  pub fn close(&self) {
    self.inner.state.fetch_or(CLOSED, Ordering::AcqRel);
  }

  pub fn is_closed(&self) -> bool {
    self.inner.state.load(Ordering::Acquire) & CLOSED != 0
  }

  pub fn active(&self) -> usize {
    self.inner.state.load(Ordering::Acquire) & COUNT_MASK
  }

  pub fn is_quiescent(&self) -> bool {
    self.active() == 0
  }

  /// Teardown-only operation. Never call this while executing a native
  /// callback; callbacks should observe `is_quiescent` and return instead.
  pub fn wait_for_quiescence(&self) {
    while !self.is_quiescent() {
      std::thread::yield_now();
    }
  }
}

impl Default for Admission {
  fn default() -> Self {
    Self::new()
  }
}

/// An admitted operation. Dropping it releases one active operation.
pub struct AdmissionGuard {
  inner: Arc<Inner>
}

impl Drop for AdmissionGuard {
  fn drop(&mut self) {
    self.inner.state.fetch_sub(1, Ordering::Release);
  }
}
