//! Native originals are chained exactly once, outside observation guards/locks.
use andromeda_ffxiv_api::native::{
  application::network::{LogoutCallbackInterface, logout_callback_interface_members::LogoutParams},
  client::system::framework::Framework,
  event_bindings::FrameworkTickFn,
  hook_bindings::application::network::logout_callback_interface::on_logout_aaf5ef3508Fn as LogoutFn
};
use std::{
  cell::Cell,
  panic::{AssertUnwindSafe, catch_unwind},
  sync::atomic::{AtomicBool, Ordering}
};

static TICK_PANIC_LOGGED: AtomicBool = AtomicBool::new(false);
static LOGOUT_PANIC_LOGGED: AtomicBool = AtomicBool::new(false);

thread_local! { static TICK_ACTIVE: Cell<bool> = const { Cell::new(false) }; }
struct TickScope(bool);
impl TickScope {
  fn enter() -> Self {
    Self(TICK_ACTIVE.with(|active| active.replace(true)))
  }
}
impl Drop for TickScope {
  fn drop(&mut self) {
    TICK_ACTIVE.with(|active| active.set(self.0));
  }
}

pub(super) unsafe fn tick(
  original: FrameworkTickFn,
  this: *mut Framework,
  allowed: bool,
  observe: impl FnOnce()
) -> u8 {
  let scope = TickScope::enter();
  if allowed && !scope.0 {
    if catch_unwind(AssertUnwindSafe(observe)).is_err() && !TICK_PANIC_LOGGED.swap(true, Ordering::Relaxed) {
      log::error!(
        "[presence-sampler-v1] Framework observation panicked; native original still chained (reported once)"
      );
    }
  }
  unsafe { original(this) }
}

pub(super) unsafe fn logout(
  original: LogoutFn,
  this: *mut LogoutCallbackInterface,
  parameters: *mut LogoutParams,
  allowed: bool,
  observe: impl FnOnce()
) {
  if allowed {
    if catch_unwind(AssertUnwindSafe(observe)).is_err() && !LOGOUT_PANIC_LOGGED.swap(true, Ordering::Relaxed) {
      log::error!("[presence-sampler-v1] logout observation panicked; native original still chained (reported once)");
    }
  }
  unsafe { original(this, parameters) };
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::cell::RefCell;
  thread_local! { static CALLS: RefCell<Vec<(usize, usize)>> = const { RefCell::new(Vec::new()) }; }
  unsafe extern "win64" fn tick_original(this: *mut Framework) -> u8 {
    CALLS.with(|calls| calls.borrow_mut().push((this as usize, 0)));
    0x7b
  }
  unsafe extern "win64" fn logout_original(this: *mut LogoutCallbackInterface, parameters: *mut LogoutParams) {
    CALLS.with(|calls| calls.borrow_mut().push((this as usize, parameters as usize)));
  }

  #[test]
  fn originals_keep_addresses_and_run_once_after_error_or_cancellation() {
    CALLS.with(|calls| calls.borrow_mut().clear());
    let this = core::ptr::dangling_mut::<Framework>();
    assert_eq!(
      unsafe { tick(tick_original, this, true, || panic!("observation failed")) },
      0x7b
    );
    assert_eq!(
      unsafe { tick(tick_original, this, false, || panic!("closed policy must not observe")) },
      0x7b
    );
    let logout_this = core::ptr::dangling_mut::<LogoutCallbackInterface>();
    let parameters = core::ptr::dangling_mut::<LogoutParams>();
    unsafe { logout(logout_original, logout_this, parameters, true, || panic!("copy failed")) };
    unsafe {
      logout(logout_original, logout_this, core::ptr::null_mut(), false, || {
        panic!("closed")
      })
    };
    CALLS.with(|calls| {
      assert_eq!(
        *calls.borrow(),
        [
          (this as usize, 0),
          (this as usize, 0),
          (logout_this as usize, parameters as usize),
          (logout_this as usize, 0)
        ]
      )
    });
  }

  #[test]
  fn nested_tick_skips_observation_but_chains_each_original_once() {
    CALLS.with(|calls| calls.borrow_mut().clear());
    let this = core::ptr::dangling_mut::<Framework>();
    unsafe {
      tick(tick_original, this, true, || {
        tick(tick_original, this, true, || {
          panic!("nested observation must be skipped")
        });
      })
    };
    CALLS.with(|calls| assert_eq!(calls.borrow().len(), 2));
    println!("EVENT_PRODUCER_DISPATCH_BODY_DONE original_once=verified reentry=verified");
  }
}
