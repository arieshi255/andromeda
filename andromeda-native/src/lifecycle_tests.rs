use crate::{HookLifecycle, TeardownResult};

#[test]
fn teardown_is_nonblocking_for_an_admitted_callback_and_never_releases() {
  let lifecycle = HookLifecycle::new();
  let guard = lifecycle.admission().admit().unwrap();
  let released = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
  let released_for_call = std::sync::Arc::clone(&released);
  let result = lifecycle.teardown(
    || {},
    move || {
      released_for_call.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }
  );
  assert_eq!(result, TeardownResult::FailedResident);
  assert_eq!(released.load(std::sync::atomic::Ordering::SeqCst), 0);
  assert!(lifecycle.is_failed_resident());
  drop(guard);
  assert!(lifecycle.admission().is_quiescent());
  assert!(lifecycle.admission().admit().is_err());
}

#[test]
fn explicit_entry_proof_allows_release_only_after_disable() {
  let lifecycle = HookLifecycle::new();
  assert!(lifecycle.begin_teardown());
  let order = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
  let order_for_release = std::sync::Arc::clone(&order);
  let token = unsafe { crate::lifecycle::EntryQuiescenceToken::from_backend_proof() };
  let result = lifecycle.finish_teardown(Some(token), move || order_for_release.lock().unwrap().push("remove"));
  assert_eq!(result, TeardownResult::Quiescent);
  assert_eq!(&*order.lock().unwrap(), &["remove"]);
  assert!(lifecycle.can_release());
}

#[test]
fn reentrant_teardown_does_not_take_a_callback_lock() {
  let lifecycle = std::sync::Arc::new(HookLifecycle::new());
  let outer = lifecycle.admission().admit().unwrap();
  assert_eq!(lifecycle.teardown(|| {}, || {}), TeardownResult::FailedResident);
  assert!(lifecycle.admission().admit().is_err());
  drop(outer);
}
