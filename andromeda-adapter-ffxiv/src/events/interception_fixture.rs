//! Actual native interception into an independent C ABI consumer.
use super::{Producer, integration_tests::export};
use andromeda_abi::{interception::*, *};
use andromeda_common::{
  adapters::{InterfaceProvider, SessionAccess},
  interception::{InterceptionOperation, InterceptionService}
};
use andromeda_ffxiv_api::interception::CLASS_CHANGE_PRESENTATION;
use std::{ffi::c_void, sync::Arc};

struct Access([usize; 2]);
impl SessionAccess for Access {
  fn validate(&self, context: *mut c_void) -> Result<u64, AnStatus> {
    self
      .0
      .iter()
      .position(|c| *c == context as usize)
      .map(|n| n as u64 + 1)
      .ok_or(AN_STATUS_REVOKED)
  }
}
pub(super) struct NativeInterception {
  pub service: Arc<InterceptionService>,
  probe: unsafe extern "C" fn(*mut u64),
  mode: unsafe extern "C" fn(u32),
  end: unsafe extern "C" fn() -> AnStatus,
  control_begin: unsafe extern "C" fn() -> AnStatus,
  control_end: unsafe extern "C" fn() -> AnStatus,
  run: unsafe extern "C" fn(u32),
  counter: unsafe extern "C" fn(u32) -> u32
}
impl NativeInterception {
  pub fn new(producer: &Arc<Producer>, module: u64) -> Self {
    let contexts = [
      Box::leak(Box::new(0u8)) as *mut u8 as usize,
      Box::leak(Box::new(0u8)) as *mut u8 as usize
    ];
    let service = InterceptionService::new(
      &[InterceptionOperation {
        id: CLASS_CHANGE_PRESENTATION,
        payload_size: 4,
        capabilities: MUTATE_PRE | CAN_SUPPRESS
      }],
      producer.callbacks.clone(),
      Arc::new(Access(contexts))
    )
    .unwrap();
    for (n, context) in contexts.iter().enumerate() {
      service.bind_session(n as u64 + 1, *context).unwrap();
    }
    producer.attach_interception(service.clone()).unwrap();
    let table = service.resolve(contexts[0] as *mut _).unwrap().as_ptr() as usize;
    let begin = unsafe {
      export::<unsafe extern "C" fn(*const AnInterceptionV1, *mut c_void, *mut c_void) -> AnStatus>(
        module,
        b"interception_client_begin\0"
      )
    };
    assert_eq!(
      std::thread::spawn(move || unsafe { begin(table as *const _, contexts[0] as *mut _, contexts[1] as *mut _) })
        .join()
        .unwrap(),
      AN_OK
    );
    service.activate_session(1);
    service.activate_session(2);
    Self {
      service,
      probe: unsafe { export(module, b"interception_client_probe\0") },
      mode: unsafe { export(module, b"interception_client_mode\0") },
      end: unsafe { export(module, b"interception_client_end\0") },
      control_begin: unsafe { export(module, b"interception_client_control_begin\0") },
      control_end: unsafe { export(module, b"interception_client_control_end\0") },
      run: unsafe { export(module, b"producer_run_class_change\0") },
      counter: unsafe { export(module, b"producer_counter\0") }
    }
  }
  fn counts(&self) -> [u64; 6] {
    let mut out = [0; 6];
    unsafe { (self.probe)(out.as_mut_ptr()) };
    out
  }
  pub fn verify(&self) {
    let baseline = unsafe { (self.counter)(5) };
    unsafe { (self.run)(5) };
    assert_eq!(unsafe { (self.counter)(5) }, baseline + 1);
    assert_eq!(
      unsafe { (self.counter)(6) },
      16,
      "original C callee sees both committed scalar edits"
    );
    assert_eq!(self.counts(), [1, 1, 1, 0, ORIGINAL_CALLED as u64, 16]);
    unsafe {
      (self.mode)(1);
      (self.run)(7);
    }
    assert_eq!(
      unsafe { (self.counter)(5) },
      baseline + 1,
      "deliberately suppressed original must not run"
    );
    assert_eq!(self.counts(), [2, 2, 2, 0, SUPPRESSED as u64, 18]);
    unsafe {
      (self.mode)(2);
      (self.run)(9);
    }
    assert_eq!(unsafe { (self.counter)(5) }, baseline + 2);
    assert_eq!(
      unsafe { (self.counter)(6) },
      10,
      "failed subscriber's edit/suppression are discarded, healthy edit remains"
    );
    assert_eq!(self.service.session_failure(1), Some(AN_STATUS_FAULT));
    assert_eq!(self.counts(), [3, 3, 3, 0, ORIGINAL_CALLED as u64, 10]);
    unsafe { (self.run)(11) };
    assert_eq!(self.counts(), [3, 4, 4, 0, ORIGINAL_CALLED as u64, 12]);
    assert_eq!(
      unsafe { (self.end)() },
      AN_OK,
      "release the actual consumer's original handles while the native runtime is still live"
    );
    let stopped = self.counts();
    assert_eq!(unsafe { (self.control_begin)() }, AN_OK);
    unsafe { (self.run)(13) };
    let progressed = self.counts();
    assert_eq!(
      (progressed[0], progressed[1], progressed[2], progressed[3]),
      (stopped[0], stopped[1] + 1, stopped[2], 0),
      "stopped handles stay quiet while a new healthy C control still runs exactly once"
    );
    assert_eq!(unsafe { (self.counter)(5) }, baseline + 4);
    assert_eq!(
      unsafe { (self.counter)(6) },
      14,
      "only the newly registered healthy control may edit this fresh native call"
    );
  }
  pub fn verify_revoked_provider(&self) {
    let before = unsafe { (self.counter)(5) };
    let unchanged = self.counts();
    unsafe { (self.run)(17) };
    assert_eq!(unsafe { (self.counter)(5) }, before + 1);
    assert_eq!(
      unsafe { (self.counter)(6) },
      17,
      "revoked provider admission must bypass active subscribers even while runtime.is_active remains true"
    );
    assert_eq!(self.counts(), unchanged);
  }
  pub fn verify_revoked_runtime_and_cleanup(&self) {
    let before = unsafe { (self.counter)(5) };
    let stopped = self.counts();
    unsafe { (self.run)(19) };
    assert_eq!(unsafe { (self.counter)(5) }, before + 1);
    assert_eq!(
      unsafe { (self.counter)(6) },
      19,
      "runtime revocation must bypass still-active subscribers before any later framework tick"
    );
    assert_eq!(
      self.counts(),
      stopped,
      "runtime authority is rechecked on the native caller, not inferred from retained hooks"
    );
    self.service.close_session(1);
    self.service.close_session(2);
    assert!(self.service.session_quiescent(1) && self.service.session_quiescent(2));
    assert_eq!(
      unsafe { (self.control_end)() },
      AN_OK,
      "owned cleanup works after callback fault and session closure"
    );
    let stopped = self.counts();
    unsafe { (self.run)(13) };
    assert_eq!(unsafe { (self.counter)(5) }, before + 2);
    assert_eq!(unsafe { (self.counter)(6) }, 13);
    assert_eq!(
      self.counts(),
      stopped,
      "fresh native publication after completed cleanup invokes only original"
    );
    println!(
      "INTERCEPTION_NATIVE_BODY_DONE consumer=C hook=installed mutation=native_arg original=once suppression=zero rollback=verified healthy=progressed provider_revoked=original_only runtime_revoked=original_only cleanup=quiet_with_healthy_control"
    );
    assert_eq!(unsafe { (self.counter)(4) }, 0, "all native receivers remain original");
  }
}
