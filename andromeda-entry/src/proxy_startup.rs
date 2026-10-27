//! Delayed startup participant for the optional dinput8 proxy profile.

use log::error;
use std::{
  ffi::c_void,
  sync::atomic::{AtomicBool, AtomicU8, Ordering}
};
use windows::Win32::{
  Foundation::CloseHandle,
  Foundation::GetLastError,
  System::Threading::{CreateThread, THREAD_CREATION_FLAGS}
};

use crate::initialization::pin_entry_module;

const IDLE: u8 = 0;
const CLAIMED: u8 = 1;
const PUBLISHED: u8 = 2;
const FAILED: u8 = 3;

static SCHEDULE_STATE: AtomicU8 = AtomicU8::new(IDLE);
static MODULE_PINNED: AtomicBool = AtomicBool::new(false);

pub(crate) fn schedule_once() {
  let _ = schedule_once_with(
    &SCHEDULE_STATE,
    || {
      let result = pin_entry_module(proxy_worker as *const () as usize).is_ok();
      if result {
        MODULE_PINNED.store(true, Ordering::Release);
      } else {
        error!("dinput8 proxy worker pin failed; win32_error={}", unsafe {
          GetLastError().0
        });
      }
      result
    },
    || unsafe {
      match CreateThread(None, 0, Some(proxy_worker), None, THREAD_CREATION_FLAGS(0), None) {
        Ok(handle) => {
          let _ = CloseHandle(handle);
          true
        }
        Err(_) => {
          error!("dinput8 proxy worker creation failed; win32_error={}", unsafe {
            GetLastError().0
          });
          false
        }
      }
    }
  );
}

pub(crate) fn module_pinned() -> bool {
  MODULE_PINNED.load(Ordering::Acquire)
}

fn schedule_once_with<Pin, Spawn>(state: &AtomicU8, pin: Pin, spawn: Spawn) -> bool
where
  Pin: FnOnce() -> bool,
  Spawn: FnOnce() -> bool
{
  if state
    .compare_exchange(IDLE, CLAIMED, Ordering::AcqRel, Ordering::Acquire)
    .is_err()
  {
    return false;
  }
  if !pin() {
    state.store(FAILED, Ordering::Release);
    return false;
  }
  // Publish before CreateThread: the worker may execute before that call
  // returns to the caller.
  state.store(PUBLISHED, Ordering::Release);
  if !spawn() {
    state.store(FAILED, Ordering::Release);
    return false;
  }
  true
}

unsafe extern "system" fn proxy_worker(_parameter: *mut c_void) -> u32 {
  unsafe { crate::AndromedaInitialize(std::ptr::null_mut()) };
  0
}

#[cfg(test)]
mod tests {
  use super::{CLAIMED, FAILED, IDLE, PUBLISHED, schedule_once_with};
  use std::sync::atomic::{AtomicU8, AtomicUsize, Ordering};
  use std::sync::{Arc, Barrier};
  use std::thread;

  #[test]
  fn concurrent_first_calls_claim_one_attempt() {
    let state = Arc::new(AtomicU8::new(IDLE));
    let pins = Arc::new(AtomicUsize::new(0));
    let spawns = Arc::new(AtomicUsize::new(0));
    let barrier = Arc::new(Barrier::new(8));
    let mut workers = Vec::new();
    for _ in 0..8 {
      let state = state.clone();
      let pins = pins.clone();
      let spawns = spawns.clone();
      let barrier = barrier.clone();
      workers.push(thread::spawn(move || {
        barrier.wait();
        schedule_once_with(
          &state,
          || {
            pins.fetch_add(1, Ordering::SeqCst);
            true
          },
          || {
            spawns.fetch_add(1, Ordering::SeqCst);
            true
          }
        )
      }));
    }
    let results = workers
      .into_iter()
      .map(|worker| worker.join().unwrap())
      .filter(|result| *result)
      .count();
    assert_eq!(results, 1);
    assert_eq!(pins.load(Ordering::SeqCst), 1);
    assert_eq!(spawns.load(Ordering::SeqCst), 1);
    assert_eq!(state.load(Ordering::Acquire), PUBLISHED);
  }

  #[test]
  fn reentrant_claim_and_failures_do_not_retry() {
    let state = AtomicU8::new(IDLE);
    let reentrant = std::cell::Cell::new(true);
    assert!(schedule_once_with(
      &state,
      || {
        let nested = if reentrant.replace(false) {
          schedule_once_with(&state, || true, || true)
        } else {
          false
        };
        !nested
      },
      || true
    ));
    assert_eq!(state.load(Ordering::Acquire), PUBLISHED);

    let failed_pin = AtomicU8::new(IDLE);
    assert!(!schedule_once_with(&failed_pin, || false, || true));
    assert_eq!(failed_pin.load(Ordering::Acquire), FAILED);
    assert!(!schedule_once_with(&failed_pin, || true, || true));

    let failed_spawn = AtomicU8::new(IDLE);
    assert!(!schedule_once_with(&failed_spawn, || true, || false));
    assert_eq!(failed_spawn.load(Ordering::Acquire), FAILED);
    assert!(!schedule_once_with(&failed_spawn, || true, || true));
    assert_ne!(CLAIMED, PUBLISHED);
  }
}
