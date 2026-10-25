//! Generic typed hook/session teardown protocol.
//!
//! Admission closure is atomic and callback paths never take a state lock.
//! Teardown is deliberately nonblocking: it disables/unregisters first, then
//! releases the trampoline only when both admitted work and an explicit native
//! entry-quiescence proof are present. Without that proof the lifecycle is
//! permanently failed-resident.

use core::sync::atomic::{AtomicU8, Ordering};

use crate::Admission;

const ACTIVE: u8 = 0;
const FAILED_RESIDENT: u8 = 1;
const QUIESCENT: u8 = 2;
const TEARING_DOWN: u8 = 3;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TeardownResult {
  Quiescent,
  FailedResident
}

/// Opaque proof supplied by a native hook backend after it has established
/// that no thread can newly enter the detour. Constructing one is unsafe and
/// must remain backend-specific; an active-count observation alone is not a
/// sufficient proof for MinHook instruction-pointer races.
#[derive(Debug)]
pub struct EntryQuiescenceToken(());

impl EntryQuiescenceToken {
  /// # Safety
  ///
  /// The caller must have established a real native entry barrier (for
  /// example, a backend-specific thread/IP rendezvous), not merely observed
  /// that the admission count is zero.
  pub unsafe fn from_backend_proof() -> Self {
    Self(())
  }
}

/// Owns admission and records failed-resident teardown. The lifecycle state
/// is intentionally independent of any OS hook backend.
pub struct HookLifecycle {
  admission: Admission,
  state: AtomicU8
}

impl HookLifecycle {
  pub fn new() -> Self {
    Self {
      admission: Admission::new(),
      state: AtomicU8::new(ACTIVE)
    }
  }

  pub fn admission(&self) -> &Admission {
    &self.admission
  }

  pub fn is_failed_resident(&self) -> bool {
    self.state.load(Ordering::Acquire) == FAILED_RESIDENT
  }

  pub fn can_release(&self) -> bool {
    self.state.load(Ordering::Acquire) == QUIESCENT
  }

  /// Begin teardown without waiting. A caller executing inside an admitted
  /// callback can therefore call this safely; it gets FailedResident rather
  /// than deadlocking on itself.
  pub fn begin_teardown(&self) -> bool {
    if self
      .state
      .compare_exchange(ACTIVE, TEARING_DOWN, Ordering::AcqRel, Ordering::Acquire)
      .is_err()
    {
      return false;
    }
    self.admission.close();
    true
  }

  /// Complete a begun teardown. The release callback is never called unless
  /// an explicit entry token exists and the admitted count is zero.
  pub fn finish_teardown<D>(&self, token: Option<EntryQuiescenceToken>, release: D) -> TeardownResult
  where
    D: FnOnce()
  {
    if self.state.load(Ordering::Acquire) != TEARING_DOWN {
      return if self.can_release() {
        TeardownResult::Quiescent
      } else {
        TeardownResult::FailedResident
      };
    }
    if token.is_none() || !self.admission.is_quiescent() {
      self.state.store(FAILED_RESIDENT, Ordering::Release);
      return TeardownResult::FailedResident;
    }
    release();
    self.state.store(QUIESCENT, Ordering::Release);
    TeardownResult::Quiescent
  }

  /// Compatibility teardown path. It performs the supplied disable/unregister
  /// operation but conservatively never releases a trampoline without the
  /// explicit entry proof.
  pub fn teardown<U, D>(&self, before_release: U, release: D) -> TeardownResult
  where
    U: FnOnce(),
    D: FnOnce()
  {
    if !self.begin_teardown() {
      return TeardownResult::FailedResident;
    }
    before_release();
    self.finish_teardown(None, release)
  }

  /// Permanently retain all owners after a backend error.
  pub fn fail_resident(&self) {
    self.state.store(FAILED_RESIDENT, Ordering::Release);
    self.admission.close();
  }
}

impl Default for HookLifecycle {
  fn default() -> Self {
    Self::new()
  }
}
