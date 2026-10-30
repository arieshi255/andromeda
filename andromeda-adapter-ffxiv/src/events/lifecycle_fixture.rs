//! Genuine installed hooks and independently compiled C lifecycle consumer.
use super::{Producer, integration_tests::export};
use andromeda_abi::{object_lifecycle::*, *};
use andromeda_common::{
  adapters::{InterfaceProvider, SessionAccess},
  object_lifecycle::ObjectLifecycleService
};
use std::{ffi::c_void, sync::Arc};
struct Access([usize; 3]);
impl SessionAccess for Access {
  fn validate(&self, c: *mut c_void) -> Result<u64, AnStatus> {
    self
      .0
      .iter()
      .position(|p| *p == c as usize)
      .map(|i| i as u64 + 1)
      .ok_or(AN_STATUS_REVOKED)
  }
}
pub(super) struct NativeLifecycle {
  pub context: usize,
  pub first_setup_context: usize,
  pub service: Arc<ObjectLifecycleService>,
  probe: unsafe extern "C" fn(*mut u64),
  fail: unsafe extern "C" fn(),
  end: unsafe extern "C" fn(u32) -> AnStatus,
  refresh: unsafe extern "C" fn(u32) -> u8,
  show: unsafe extern "C" fn(u32),
  counter: unsafe extern "C" fn(u32) -> u32
}
impl NativeLifecycle {
  pub fn new(producer: &Arc<Producer>, module: u64) -> Self {
    let contexts = [
      Box::leak(Box::new(0u8)) as *mut u8 as usize,
      Box::leak(Box::new(0u8)) as *mut u8 as usize,
      Box::leak(Box::new(0u8)) as *mut u8 as usize
    ];
    let service = ObjectLifecycleService::new(
      &super::lifecycle::OPERATIONS,
      producer.callbacks.clone(),
      Arc::new(Access(contexts))
    )
    .unwrap();
    for (i, c) in contexts.iter().enumerate() {
      service.bind_session(i as u64 + 1, *c).unwrap();
    }
    producer.attach_lifecycle(service.clone()).unwrap();
    let table = service.resolve(contexts[0] as *mut _).unwrap().as_ptr() as usize;
    let begin = unsafe {
      export::<unsafe extern "C" fn(*const AnObjectLifecycleV1, *mut c_void, *mut c_void) -> AnStatus>(
        module,
        b"object_lifecycle_client_begin\0"
      )
    };
    assert_eq!(
      std::thread::spawn(move || unsafe { begin(table as *const _, contexts[0] as *mut _, contexts[1] as *mut _) })
        .join()
        .unwrap(),
      AN_OK
    );
    // Actual native sources before activation must remain original-only.
    let this = Self {
      context: contexts[1],
      first_setup_context: contexts[2],
      service,
      probe: unsafe { export(module, b"object_lifecycle_client_probe\0") },
      fail: unsafe { export(module, b"object_lifecycle_client_fail\0") },
      end: unsafe { export(module, b"object_lifecycle_client_end\0") },
      refresh: unsafe { export(module, b"producer_run_refresh\0") },
      show: unsafe { export(module, b"producer_run_show\0") },
      counter: unsafe { export(module, b"producer_counter\0") }
    };
    this
  }
  fn counts(&self) -> [u64; 8] {
    let mut out = [0; 8];
    unsafe { (self.probe)(out.as_mut_ptr()) };
    out
  }
  pub fn verify(&self) {
    assert_eq!(unsafe { (self.refresh)(0) }, 1);
    unsafe { (self.show)(0) };
    assert_eq!(self.counts(), [0; 8]);
    assert_eq!(self.service.activate_session(1), AN_OK);
    assert_eq!(self.service.activate_session(2), AN_OK);
    let before = [unsafe { (self.counter)(7) }, unsafe { (self.counter)(8) }];
    assert_eq!(unsafe { (self.refresh)(0) }, 1);
    unsafe { (self.show)(0) };
    assert_eq!(self.counts(), [1, 1, 1, 1, 1, 1, 0, 0]);
    assert_eq!(
      [unsafe { (self.counter)(9) }, unsafe { (self.counter)(10) }, unsafe {
        (self.counter)(11)
      }],
      [123, 77, 41],
      "C originals observe direct writes to native receiver/AtkValue pointees, not copies"
    );
    assert_eq!(unsafe { (self.refresh)(1) }, 1);
    unsafe { (self.show)(1) };
    assert_eq!(
      self.counts(),
      [1, 1, 1, 1, 2, 2, 0, 0],
      "exact name/ID filters skip other native objects while all filters continue"
    );
    unsafe { (self.show)(2) };
    assert_eq!(
      self.counts(),
      [1, 1, 1, 1, 2, 2, 0, 0],
      "unknown receiver sharing the Show target must not acquire fabricated Lobby identity"
    );
    assert_eq!(
      [unsafe { (self.counter)(7) }, unsafe { (self.counter)(8) }],
      [before[0] + 2, before[1] + 3]
    );
  }
  pub fn verify_current_ui_and_fault_cleanup(&self) {
    let before = self.counts();
    unsafe { (self.show)(0) };
    let after = self.counts();
    assert_eq!(after[2], before[2] + 1);
    assert_eq!(after[3], before[3] + 1);
    assert_eq!(after[7], 0, "native identity uses the newly selected UI interface");
    unsafe { (self.fail)() };
    let originals = unsafe { (self.counter)(7) };
    assert_eq!(unsafe { (self.refresh)(0) }, 1);
    assert_eq!(unsafe { (self.counter)(7) }, originals + 1);
    assert_eq!(self.service.session_failure(1), Some(AN_STATUS_FAULT));
    let closed = self.counts();
    assert_eq!(closed[0], after[0] + 1);
    assert_eq!(closed[1], after[1], "failed PRE session cannot run captured POST");
    assert_eq!(unsafe { (self.end)(0) }, AN_OK, "owned cleanup survives callback fault");
    assert_eq!(unsafe { (self.refresh)(0) }, 1);
    unsafe { (self.show)(0) };
    let healthy = self.counts();
    assert_eq!(
      healthy[..4],
      closed[..4],
      "released specific C consumers remain quiet on fresh live publications"
    );
    assert_eq!(healthy[4], closed[4] + 1);
    assert_eq!(healthy[5], closed[5] + 1);
    assert_eq!(healthy[6..], [0, 0]);
    assert_eq!(
      [unsafe { (self.counter)(9) }, unsafe { (self.counter)(10) }, unsafe {
        (self.counter)(11)
      }],
      [0, 3, 5],
      "no stale borrowed-view edits after cleanup"
    );
  }
  pub fn verify_revoked(&self, final_cleanup: bool) {
    let before = self.counts();
    let originals = [unsafe { (self.counter)(7) }, unsafe { (self.counter)(8) }];
    assert_eq!(unsafe { (self.refresh)(0) }, 1);
    unsafe { (self.show)(0) };
    assert_eq!(
      self.counts(),
      before,
      "active healthy C consumers bypassed immediately, before a later Tick"
    );
    assert_eq!(
      [unsafe { (self.counter)(7) }, unsafe { (self.counter)(8) }],
      [originals[0] + 1, originals[1] + 1]
    );
    if final_cleanup {
      self.service.close_session(1);
      self.service.close_session(2);
      assert!(self.service.session_quiescent(1) && self.service.session_quiescent(2));
      assert_eq!(unsafe { (self.end)(1) }, AN_OK);
      assert_eq!(unsafe { (self.counter)(4) }, 0);
      println!(
        "OBJECT_LIFECYCLE_NATIVE_BODY_DONE consumer=C addon=refresh agent=show filters=exact original=once scopes=borrowed_write post=updated fault=isolated cleanup=healthy_control provider_runtime_revoke=original_only"
      );
    }
  }
}
