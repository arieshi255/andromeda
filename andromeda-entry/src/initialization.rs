use std::ffi::c_void;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicU64, Ordering};

use windows::Win32::System::LibraryLoader::{
  GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_PIN, GetModuleHandleExW
};
use windows::core::PCWSTR;

pub(crate) const STATUS_SIZE: u32 = 16;
pub(crate) const ABI_VERSION: u32 = 1;
pub(crate) const RESULT_OK: u32 = 0;
pub(crate) const RESULT_INVALID_ARGUMENT: u32 = 1;
pub(crate) const RESULT_ABI_MISMATCH: u32 = 2;
pub(crate) const RESULT_IN_PROGRESS: u32 = 3;
pub(crate) const RESULT_FAILED_RESIDENT: u32 = 4;
pub(crate) const RESULT_PIN_FAILED: u32 = 5;

pub(crate) const ERROR_NONE: u32 = 0;
pub(crate) const ERROR_PRELOAD_GATE: u32 = 1;
pub(crate) const ERROR_PAYLOAD_LOAD: u32 = 2;
pub(crate) const ERROR_MISSING_PAYLOAD_EXPORT: u32 = 3;
pub(crate) const ERROR_PAYLOAD_REJECTED: u32 = 4;
pub(crate) const ERROR_PANIC: u32 = 5;
pub(crate) const ERROR_INTERNAL: u32 = 6;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct AndromedaStatus {
  pub struct_size: u32,
  pub abi_version: u32,
  pub state: u32,
  pub error_code: u32
}

const _: [(); STATUS_SIZE as usize] = [(); std::mem::size_of::<AndromedaStatus>()];
const _: [(); 4] = [(); std::mem::align_of::<AndromedaStatus>()];

#[repr(u32)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum InitializationState {
  Idle = 0,
  Initializing = 1,
  Ready = 2,
  FailedResident = 3
}

impl InitializationState {
  fn from_raw(value: u32) -> Option<Self> {
    match value {
      0 => Some(Self::Idle),
      1 => Some(Self::Initializing),
      2 => Some(Self::Ready),
      3 => Some(Self::FailedResident),
      _ => None
    }
  }

  /// Idle is handled by the claim path, never as a completed call result.
  fn call_result(self) -> Option<u32> {
    match self {
      Self::Idle => None,
      Self::Initializing => Some(RESULT_IN_PROGRESS),
      Self::Ready => Some(RESULT_OK),
      Self::FailedResident => Some(RESULT_FAILED_RESIDENT)
    }
  }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct StartupFailure {
  pub(crate) error_code: u32,
  pub(crate) diagnostic: String
}

impl StartupFailure {
  pub(crate) fn new(error_code: u32, diagnostic: impl Into<String>) -> Self {
    Self {
      error_code,
      diagnostic: diagnostic.into()
    }
  }
}

/// Process-wide explicit-startup state. The callback runs outside the atomic
/// transition and may perform configuration, native setup, loading, and a
/// payload callback without blocking Query.
pub(crate) struct Coordinator {
  snapshot: AtomicU64
}

impl Coordinator {
  pub(crate) const fn new() -> Self {
    Self {
      snapshot: AtomicU64::new(pack(InitializationState::Idle, ERROR_NONE))
    }
  }

  /// # Safety
  /// `status` must be null or point to aligned, writable caller-owned storage
  /// whose first two fields contain the supported size and ABI version.
  pub(crate) unsafe fn query(&self, status: *mut AndromedaStatus) -> u32 {
    if status.is_null() {
      return RESULT_INVALID_ARGUMENT;
    }
    if (status as usize) % std::mem::align_of::<AndromedaStatus>() != 0 {
      return RESULT_ABI_MISMATCH;
    }
    let struct_size = unsafe { std::ptr::addr_of!((*status).struct_size).read() };
    if struct_size != STATUS_SIZE {
      return RESULT_ABI_MISMATCH;
    }
    let abi_version = unsafe { std::ptr::addr_of!((*status).abi_version).read() };
    if abi_version != ABI_VERSION {
      return RESULT_ABI_MISMATCH;
    }
    let Some((state, error_code)) = decode_snapshot(self.snapshot.load(Ordering::Acquire)) else {
      return RESULT_FAILED_RESIDENT;
    };
    unsafe {
      status.write(AndromedaStatus {
        struct_size: STATUS_SIZE,
        abi_version: ABI_VERSION,
        state: state as u32,
        error_code
      });
    }
    RESULT_OK
  }

  pub(crate) fn initialize<Pin, Startup>(&self, reserved: *mut c_void, pin: Pin, startup: Startup) -> u32
  where
    Pin: FnOnce() -> Result<(), ()>,
    Startup: FnOnce() -> Result<(), StartupFailure>
  {
    if !reserved.is_null() {
      return RESULT_INVALID_ARGUMENT;
    }
    let current = self.snapshot.load(Ordering::Acquire);
    let Some((state, _)) = decode_snapshot(current) else {
      return RESULT_FAILED_RESIDENT;
    };
    if let Some(result) = state.call_result() {
      return result;
    }

    // Pin rejection is a preflight result and must not alter Idle.
    if !matches!(catch_unwind(AssertUnwindSafe(pin)), Ok(Ok(()))) {
      return RESULT_PIN_FAILED;
    }
    if self
      .snapshot
      .compare_exchange(
        pack(InitializationState::Idle, ERROR_NONE),
        pack(InitializationState::Initializing, ERROR_NONE),
        Ordering::AcqRel,
        Ordering::Acquire
      )
      .is_err()
    {
      return decode_snapshot(self.snapshot.load(Ordering::Acquire))
        .and_then(|(state, _)| state.call_result())
        .unwrap_or(RESULT_FAILED_RESIDENT);
    }

    match catch_unwind(AssertUnwindSafe(startup)) {
      Ok(Ok(())) => {
        self
          .snapshot
          .store(pack(InitializationState::Ready, ERROR_NONE), Ordering::Release);
        RESULT_OK
      }
      Ok(Err(failure)) => {
        self.snapshot.store(
          pack(InitializationState::FailedResident, failure.error_code),
          Ordering::Release
        );
        RESULT_FAILED_RESIDENT
      }
      Err(_) => {
        self.snapshot.store(
          pack(InitializationState::FailedResident, ERROR_PANIC),
          Ordering::Release
        );
        RESULT_FAILED_RESIDENT
      }
    }
  }

  #[cfg(test)]
  pub(crate) fn snapshot(&self) -> AndromedaStatus {
    let (state, error_code) =
      decode_snapshot(self.snapshot.load(Ordering::Acquire)).expect("Coordinator only writes valid packed states");
    AndromedaStatus {
      struct_size: STATUS_SIZE,
      abi_version: ABI_VERSION,
      state: state as u32,
      error_code
    }
  }
}

const fn pack(state: InitializationState, error_code: u32) -> u64 {
  state as u64 | ((error_code as u64) << 32)
}

fn decode_snapshot(value: u64) -> Option<(InitializationState, u32)> {
  let error_code = (value >> 32) as u32;
  if error_code > ERROR_INTERNAL {
    return None;
  }
  InitializationState::from_raw(value as u32).map(|state| (state, error_code))
}

pub(crate) fn pin_entry_module(address: usize) -> Result<(), ()> {
  let mut module = windows::Win32::Foundation::HMODULE::default();
  let flags = GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_PIN;
  unsafe { GetModuleHandleExW(flags, PCWSTR::from_raw(address as *const u16), &mut module).map_err(|_| ()) }
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::sync::Arc;
  use std::sync::atomic::{AtomicUsize, Ordering};
  use std::sync::mpsc::channel;
  use std::thread;
  use std::time::Duration;

  fn valid_status() -> AndromedaStatus {
    AndromedaStatus {
      struct_size: STATUS_SIZE,
      abi_version: ABI_VERSION,
      state: 99,
      error_code: 99
    }
  }

  #[test]
  fn initialization_is_successful_exactly_once() {
    let coordinator = Coordinator::new();
    let calls = AtomicUsize::new(0);
    assert_eq!(
      coordinator.initialize(
        std::ptr::null_mut(),
        || Ok(()),
        || {
          calls.fetch_add(1, Ordering::SeqCst);
          Ok(())
        }
      ),
      RESULT_OK
    );
    assert_eq!(
      coordinator.initialize(std::ptr::null_mut(), || panic!(), || Ok(())),
      RESULT_OK
    );
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(coordinator.snapshot().state, InitializationState::Ready as u32);
  }

  #[test]
  fn invalid_input_and_pin_rejection_do_not_accept_work() {
    let coordinator = Coordinator::new();
    assert_eq!(
      coordinator.initialize(1usize as *mut c_void, || panic!(), || panic!()),
      RESULT_INVALID_ARGUMENT
    );
    assert_eq!(
      coordinator.initialize(std::ptr::null_mut(), || Err(()), || panic!()),
      RESULT_PIN_FAILED
    );
    assert_eq!(
      unsafe { coordinator.query(1usize as *mut AndromedaStatus) },
      RESULT_ABI_MISMATCH
    );
    assert_eq!(coordinator.snapshot().state, InitializationState::Idle as u32);
    assert_eq!(
      coordinator.initialize(std::ptr::null_mut(), || Ok(()), || Ok(())),
      RESULT_OK
    );
  }

  #[test]
  fn status_abi_has_exact_size_and_alignment() {
    assert_eq!(std::mem::size_of::<AndromedaStatus>(), STATUS_SIZE as usize);
    assert_eq!(std::mem::align_of::<AndromedaStatus>(), 4);
  }

  #[test]
  fn initialization_state_encoding_and_call_results_are_explicit() {
    let states = [
      (InitializationState::Idle, None),
      (InitializationState::Initializing, Some(RESULT_IN_PROGRESS)),
      (InitializationState::Ready, Some(RESULT_OK)),
      (InitializationState::FailedResident, Some(RESULT_FAILED_RESIDENT))
    ];
    for (state, result) in states {
      assert_eq!(InitializationState::from_raw(state as u32), Some(state));
      assert_eq!(state.call_result(), result);
      assert_eq!(decode_snapshot(pack(state, ERROR_NONE)), Some((state, ERROR_NONE)));
    }
    assert_eq!(InitializationState::from_raw(4), None);
    assert_eq!(decode_snapshot(4), None);
    assert_eq!(
      decode_snapshot(pack(InitializationState::Ready, ERROR_INTERNAL + 1)),
      None
    );
  }

  #[test]
  fn query_accepts_storage_initialized_only_through_the_header() {
    let coordinator = Coordinator::new();
    let mut status = std::mem::MaybeUninit::<AndromedaStatus>::uninit();
    let pointer = status.as_mut_ptr();
    unsafe {
      std::ptr::addr_of_mut!((*pointer).struct_size).write(STATUS_SIZE);
      std::ptr::addr_of_mut!((*pointer).abi_version).write(ABI_VERSION);
      assert_eq!(coordinator.query(pointer), RESULT_OK);
      let status = status.assume_init();
      assert_eq!(status.state, InitializationState::Idle as u32);
      assert_eq!(status.error_code, ERROR_NONE);
    }
  }

  #[test]
  fn reentrant_initialization_is_rejected_without_repeating_work() {
    let coordinator = Coordinator::new();
    let result = coordinator.initialize(
      std::ptr::null_mut(),
      || Ok(()),
      || {
        assert_eq!(
          coordinator.initialize(std::ptr::null_mut(), || Ok(()), || Ok(())),
          RESULT_IN_PROGRESS
        );
        Ok(())
      }
    );
    assert_eq!(result, RESULT_OK);
    assert_eq!(coordinator.snapshot().state, InitializationState::Ready as u32);
  }

  #[test]
  fn query_validates_abi_and_observes_pending() {
    let coordinator = Arc::new(Coordinator::new());
    let (started_sender, started_receiver) = channel();
    let (release_sender, release_receiver) = channel();
    let worker_coordinator = coordinator.clone();
    let worker = thread::spawn(move || {
      worker_coordinator.initialize(
        std::ptr::null_mut(),
        || Ok(()),
        || {
          started_sender.send(()).expect("pending-start signal receiver dropped");
          release_receiver
            .recv_timeout(Duration::from_secs(1))
            .expect("pending-start release timed out");
          Ok(())
        }
      )
    });
    started_receiver
      .recv_timeout(Duration::from_secs(1))
      .expect("startup did not become pending");
    let mut status = valid_status();
    assert_eq!(unsafe { coordinator.query(&mut status) }, RESULT_OK);
    assert_eq!(status.state, InitializationState::Initializing as u32);
    assert_eq!(
      coordinator.initialize(std::ptr::null_mut(), || Ok(()), || Ok(())),
      RESULT_IN_PROGRESS
    );
    status.struct_size = 0;
    assert_eq!(unsafe { coordinator.query(&mut status) }, RESULT_ABI_MISMATCH);
    release_sender.send(()).expect("pending-start release receiver dropped");
    assert_eq!(worker.join().unwrap(), RESULT_OK);
  }

  #[test]
  fn accepted_failure_classes_are_terminal() {
    for error_code in [
      ERROR_PRELOAD_GATE,
      ERROR_PAYLOAD_LOAD,
      ERROR_MISSING_PAYLOAD_EXPORT,
      ERROR_PAYLOAD_REJECTED,
      ERROR_PANIC
    ] {
      let coordinator = Coordinator::new();
      let result = if error_code == ERROR_PANIC {
        coordinator.initialize(std::ptr::null_mut(), || Ok(()), || panic!("fixture panic"))
      } else {
        coordinator.initialize(
          std::ptr::null_mut(),
          || Ok(()),
          move || Err(StartupFailure::new(error_code, "synthetic failure"))
        )
      };
      assert_eq!(result, RESULT_FAILED_RESIDENT);
      assert_eq!(coordinator.snapshot().error_code, error_code);
      let mut status = AndromedaStatus {
        struct_size: STATUS_SIZE,
        abi_version: ABI_VERSION,
        state: 0,
        error_code: 0
      };
      assert_eq!(unsafe { coordinator.query(&mut status) }, RESULT_OK);
      assert_eq!(status.state, InitializationState::FailedResident as u32);
      assert_eq!(status.error_code, error_code);
      assert_eq!(
        coordinator.initialize(std::ptr::null_mut(), || panic!(), || Ok(())),
        RESULT_FAILED_RESIDENT
      );
    }
  }
}
