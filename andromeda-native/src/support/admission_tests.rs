use super::{Admission, AdmissionError};
use std::sync::{
  Arc,
  atomic::{AtomicUsize, Ordering}
};

#[test]
fn close_denies_new_work_but_retains_admitted_work_until_drop() {
  let admission = Admission::new();
  let guard = admission.admit().expect("initial admission");
  admission.close();
  assert!(admission.is_closed());
  assert_eq!(admission.active(), 1);
  assert!(matches!(admission.admit(), Err(AdmissionError)));
  drop(guard);
  assert!(admission.is_quiescent());
}

#[test]
fn reentry_does_not_require_a_state_lock() {
  let admission = Admission::new();
  let outer = admission.admit().expect("outer call");
  let inner = admission.admit().expect("reentrant call");
  assert_eq!(admission.active(), 2);
  drop(inner);
  drop(outer);
  assert!(admission.is_quiescent());
}

#[test]
fn admitted_guard_retains_session_owner_after_admission_owner_drops() {
  struct Owner(Arc<AtomicUsize>);
  impl Drop for Owner {
    fn drop(&mut self) {
      self.0.fetch_add(1, Ordering::SeqCst);
    }
  }

  let drops = Arc::new(AtomicUsize::new(0));
  let admission = Admission::with_owner(Arc::new(Owner(Arc::clone(&drops))));
  let guard = admission.admit().expect("admission");
  drop(admission);
  assert_eq!(drops.load(Ordering::SeqCst), 0);
  drop(guard);
  assert_eq!(drops.load(Ordering::SeqCst), 1);
}
