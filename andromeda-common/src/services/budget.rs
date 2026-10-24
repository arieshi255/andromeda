//! Bounded active-scan accounting.

use std::sync::atomic::{AtomicU64, Ordering};

pub(super) const MAX_ACTIVE_SCAN_BYTES: u64 = 256 * 1024 * 1024;

pub(super) struct ScanBudget<'a> {
  pub(super) active: &'a AtomicU64,
  pub(super) length: u64
}

impl Drop for ScanBudget<'_> {
  fn drop(&mut self) {
    self.active.fetch_sub(self.length, Ordering::AcqRel);
  }
}

pub(super) fn reserve_scan_bytes(active: &AtomicU64, length: u64) -> Option<()> {
  let mut current = active.load(Ordering::Acquire);
  loop {
    let next = current.checked_add(length)?;
    if next > MAX_ACTIVE_SCAN_BYTES {
      return None;
    }
    match active.compare_exchange_weak(current, next, Ordering::AcqRel, Ordering::Acquire) {
      Ok(_) => return Some(()),
      Err(observed) => current = observed
    }
  }
}
