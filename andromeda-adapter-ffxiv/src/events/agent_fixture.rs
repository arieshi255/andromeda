//! Expanded C consumer observes actual receiver-vptr calls, not direct Rust dispatch.
use super::integration_tests::export;
use andromeda_abi::{AN_OK, AnStatus, object_lifecycle::AnObjectLifecycleV1};
use andromeda_common::{adapters::InterfaceProvider, object_lifecycle::ObjectLifecycleService};
use std::{ffi::c_void, sync::Arc};
pub(super) struct Agents {
  probe: unsafe extern "C" fn(*mut u64),
  run: unsafe extern "C" fn(u32, u32) -> u32,
  counter: unsafe extern "C" fn(u32, u32) -> u32,
  agent: unsafe extern "C" fn(u32) -> *mut c_void,
  late: unsafe extern "C" fn(),
  replace: unsafe extern "C" fn(),
  control: unsafe extern "C" fn() -> AnStatus,
  end: unsafe extern "C" fn(u32) -> AnStatus
}
impl Agents {
  pub fn new(service: &Arc<ObjectLifecycleService>, context: usize, module: u64) -> Self {
    let begin = unsafe {
      export::<unsafe extern "C" fn(*const AnObjectLifecycleV1, *mut c_void) -> AnStatus>(
        module,
        b"agent_lifecycle_begin\0"
      )
    };
    let table = service.resolve(context as *mut _).unwrap().as_ptr() as usize;
    assert_eq!(
      std::thread::spawn(move || unsafe { begin(table as *const _, context as *mut _) })
        .join()
        .unwrap(),
      AN_OK
    );
    Self {
      probe: unsafe { export(module, b"agent_lifecycle_probe\0") },
      run: unsafe { export(module, b"producer_agent_run\0") },
      counter: unsafe { export(module, b"producer_agent_counter\0") },
      agent: unsafe { export(module, b"producer_agent\0") },
      late: unsafe { export(module, b"producer_agent_late\0") },
      replace: unsafe { export(module, b"producer_agent_replace\0") },
      control: unsafe { export(module, b"agent_lifecycle_control_begin\0") },
      end: unsafe { export(module, b"agent_lifecycle_end\0") }
    }
  }
  fn counts(&self) -> [u64; 34] {
    let mut p = [0; 34];
    unsafe { (self.probe)(p.as_mut_ptr()) };
    p
  }
  fn all(&self, id: u32) {
    for op in 0..8 {
      let before = unsafe { (self.counter)(id, 7) };
      assert_eq!(unsafe { (self.run)(id, op) }, 1);
      assert_eq!(
        unsafe { (self.counter)(id, 7) },
        before + 1,
        "native original once for every distinct slot"
      );
      if op == 2 || op == 3 {
        assert_eq!(
          unsafe { (self.counter)(id, 8) },
          u32::from(id != 0),
          "concrete Show/Hide override observed before later operations overwrite the native probe"
        );
      }
    }
    assert_eq!(
      unsafe { (self.run)(id, 99) },
      4040,
      "unmodified derived slot40 survives full table copy"
    );
  }
  pub fn verify(
    &self,
    runtime: &Arc<crate::native_runtime::FfxivNativeRuntime<'static>>,
    tick: unsafe extern "system" fn() -> u8
  ) {
    self.all(0);
    self.all(1);
    let first = self.counts();
    assert_eq!(&first[..16], &[2; 16]);
    assert_eq!(first[16], 0);
    assert_eq!(first[17], 2);
    // Native generated calls remain usable on owned routed objects; they take
    // the explicit original-entry path, not a fabricated main-image detour.
    let before = self.counts();
    let native = unsafe { (self.counter)(1, 7) };
    let c = runtime.context().unwrap();
    unsafe {
      andromeda_ffxiv_api::native::client::ui::agent::AgentInterface::show_483bc17aed((self.agent)(1).cast(), &c)
    }
    .unwrap();
    assert_eq!(unsafe { (self.counter)(1, 7) }, native + 1);
    assert_eq!(self.counts(), before);
    unsafe { (self.late)() };
    let before = self.counts();
    self.all(2);
    assert_eq!(
      self.counts(),
      before,
      "before discovery, late objects are original-only"
    );
    assert_eq!(unsafe { tick() }, 1);
    self.all(2);
    assert_eq!(&self.counts()[..16], &[3; 16]);
    unsafe { (self.replace)() };
    let before = self.counts();
    self.all(1);
    assert_eq!(self.counts(), before);
    assert_eq!(unsafe { tick() }, 1);
    self.all(1);
    assert_eq!(&self.counts()[..16], &[4; 16]);
    assert_eq!(self.counts()[16], 0);
    assert_eq!(unsafe { (self.control)() }, AN_OK);
    assert_eq!(unsafe { (self.end)(0) }, AN_OK);
    let stopped = self.counts();
    self.all(0);
    self.all(1);
    self.all(2);
    let healthy = self.counts();
    assert_eq!(&healthy[..18], &stopped[..18]);
    assert_eq!(
      &healthy[18..],
      &[3; 16],
      "healthy control proves source alive after stopped consumer cleanup"
    );
  }
  pub fn revoked(&self, finish: bool) {
    let before = self.counts();
    self.all(0);
    self.all(1);
    self.all(2);
    assert_eq!(
      self.counts(),
      before,
      "all eight active control operations are original-only after runtime/provider revoke"
    );
    if finish {
      assert_eq!(unsafe { (self.end)(1) }, AN_OK);
      println!(
        "AGENT_LIFECYCLE_NATIVE_BODY_DONE operations=8 phases=16 game_event=signed32 concrete_overrides=distinct aliases=slot_specific preserved_slot=40 late_and_recreated=next_tick generated_original=callable cleanup=healthy_control runtime_provider=original_only"
      );
    }
  }
}
