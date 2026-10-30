//! Independent C evidence for all addon phases, pointers, aliases and finalization.
use super::integration_tests::export;
use andromeda_abi::{AN_OK, AnStatus, object_lifecycle::AnObjectLifecycleV1};
use andromeda_common::{adapters::InterfaceProvider, object_lifecycle::ObjectLifecycleService};
use std::{ffi::c_void, sync::Arc};
pub(super) struct FirstSetup {
  probe: unsafe extern "C" fn(*mut u64),
  initialize: unsafe extern "C" fn(u32),
  invalid: unsafe extern "C" fn(u32),
  run: unsafe extern "C" fn(u32, u32) -> u32,
  count: unsafe extern "C" fn() -> u32,
  counter: unsafe extern "C" fn(u32, u32) -> u32,
  producer_counter: unsafe extern "system" fn(u32) -> u32,
  end: unsafe extern "C" fn() -> AnStatus
}
impl FirstSetup {
  pub fn new(service: &Arc<ObjectLifecycleService>, context: usize, module: u64) -> Self {
    let begin = unsafe {
      export::<unsafe extern "C" fn(*const AnObjectLifecycleV1, *mut c_void) -> AnStatus>(
        module,
        b"addon_initialization_client_begin\0"
      )
    };
    let table = service.resolve(context as *mut _).unwrap().as_ptr() as usize;
    assert_eq!(
      std::thread::spawn(move || unsafe { begin(table as *const _, context as *mut _) })
        .join()
        .unwrap(),
      AN_OK
    );
    assert_eq!(service.activate_session(3), AN_OK);
    Self {
      probe: unsafe { export(module, b"addon_initialization_client_probe\0") },
      initialize: unsafe { export(module, b"addon_fixture_initialize\0") },
      invalid: unsafe { export(module, b"addon_fixture_invalid_initialization\0") },
      run: unsafe { export(module, b"addon_fixture_run\0") },
      count: unsafe { export(module, b"addon_initialization_count\0") },
      counter: unsafe { export(module, b"addon_fixture_counter\0") },
      producer_counter: unsafe { export(module, b"producer_counter\0") },
      end: unsafe { export(module, b"addon_initialization_client_end\0") }
    }
  }
  fn counts(&self) -> [u64; 4] {
    let mut p = [0; 4];
    unsafe { (self.probe)(p.as_mut_ptr()) };
    p
  }
  fn initialize(&self, id: u32, callbacks: bool) {
    let ticks = unsafe { (self.producer_counter)(0) };
    let before = self.counts();
    let original = unsafe { (self.count)() };
    let setups = unsafe { (self.counter)(id, 0) };
    unsafe { (self.initialize)(id) };
    assert_eq!(
      unsafe { (self.producer_counter)(0) },
      ticks,
      "no Tick/refresh between construction and first Setup"
    );
    assert_eq!(unsafe { (self.count)() }, original + 1);
    assert_eq!(unsafe { (self.counter)(id, 0) }, setups + 1);
    let after = self.counts();
    assert_eq!(
      &after[..3],
      &[before[0] + u64::from(callbacks), before[1] + u64::from(callbacks), 0]
    );
    if callbacks {
      assert_eq!(after[3], id as u64);
    } else {
      assert_eq!(after, before);
      assert_eq!(
        unsafe { (self.counter)(id, 2) },
        5,
        "revoked original sees untouched values"
      );
    }
  }
  pub fn before_first_tick(&self) {
    assert_eq!(unsafe { (self.producer_counter)(0) }, 0);
    self.initialize(2, true);
    assert_eq!(self.counts(), [1, 1, 0, 2]);
    println!("ADDON_FIRST_SETUP_EARLY_BODY_DONE native_ticks=0 first_setup=pre_original_post original=once");
  }
  pub fn after_first_tick(&self) {
    assert_eq!(self.counts(), [1, 1, 0, 2], "discovery must not replay Setup");
    assert_eq!(unsafe { (self.count)() }, 1);
  }
  pub fn discovery_does_not_replay(&self, tick: unsafe extern "system" fn() -> u8) {
    let before = self.counts();
    let original = unsafe { (self.count)() };
    assert_eq!(unsafe { tick() }, 1);
    assert_eq!(self.counts(), before);
    assert_eq!(unsafe { (self.count)() }, original);
  }
  pub fn between_ticks(&self) {
    assert_eq!(unsafe { (self.run)(0, 3) }, 1);
    self.initialize(0, true);
    self.initialize(1, true);
    let before = self.counts();
    let original = unsafe { (self.count)() };
    let setups = unsafe { (self.counter)(2, 0) };
    unsafe { (self.invalid)(2) };
    assert_eq!(self.counts(), before);
    assert_eq!(unsafe { (self.count)() }, original + 1);
    assert_eq!(unsafe { (self.counter)(2, 0) }, setups + 1);
    assert_eq!(unsafe { (self.counter)(2, 2) }, 5);
    self.initialize(2, true);
    println!(
      "ADDON_FIRST_SETUP_BETWEEN_BODY_DONE construction=between_ticks recreated=before_next_tick enrollment_failure=original_once healthy_controls=active"
    );
  }
  pub fn revoked(&self, finish: bool) {
    self.initialize(2, false);
    if finish {
      assert_eq!(unsafe { (self.end)() }, AN_OK);
      println!(
        "ADDON_FIRST_SETUP_NATIVE_BODY_DONE first_tick=not_required first_setup=delivered recreation=delivered failure=original_only provider_runtime=original_only cleanup=quiescent"
      );
    }
  }
}
pub(super) struct Addons {
  probe: unsafe extern "C" fn(*mut u64),
  run: unsafe extern "C" fn(u32, u32) -> u32,
  counter: unsafe extern "C" fn(u32, u32) -> u32,
  restore: unsafe extern "C" fn(u32),
  errors: unsafe extern "C" fn() -> u32,
  control: unsafe extern "C" fn() -> AnStatus,
  end: unsafe extern "C" fn(u32) -> AnStatus
}
impl Addons {
  pub fn new(service: &Arc<ObjectLifecycleService>, context: usize, module: u64) -> Self {
    let begin = unsafe {
      export::<unsafe extern "C" fn(*const AnObjectLifecycleV1, *mut c_void) -> AnStatus>(
        module,
        b"addon_lifecycle_begin\0"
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
      probe: unsafe { export(module, b"addon_lifecycle_probe\0") },
      run: unsafe { export(module, b"addon_fixture_run\0") },
      counter: unsafe { export(module, b"addon_fixture_counter\0") },
      restore: unsafe { export(module, b"addon_fixture_restore\0") },
      errors: unsafe { export(module, b"addon_fixture_errors\0") },
      control: unsafe { export(module, b"addon_lifecycle_control_begin\0") },
      end: unsafe { export(module, b"addon_lifecycle_end\0") }
    }
  }
  fn counts(&self) -> [u64; 68] {
    let mut p = [0; 68];
    unsafe { (self.probe)(p.as_mut_ptr()) };
    p
  }
  fn run(&self, id: u32, op: u32) {
    let before = unsafe { (self.counter)(id, 0) };
    assert_eq!(unsafe { (self.run)(id, op) }, 1);
    assert_eq!(
      unsafe { (self.counter)(id, 0) },
      before + 1,
      "one native original including nested manager/virtual refresh"
    );
    if op == 2 || op == 11 {
      assert_eq!(
        unsafe { (self.counter)(id, 1) },
        u32::from(id != 0),
        "actual override observed at its own call"
      );
    }
  }
  fn all(&self, id: u32) {
    for op in 0..16 {
      if op != 3 {
        self.run(id, op);
      }
    }
    assert_eq!(
      unsafe { (self.run)(id, 99) },
      150150,
      "derived slot150 preserved in200-entry copy"
    );
  }
  pub fn verify(&self, tick: unsafe extern "system" fn() -> u8) {
    self.all(0);
    self.all(1);
    let initial = self.counts();
    for i in 0..32 {
      assert_eq!(
        initial[i],
        if i == 6 || i == 7 { 0 } else { 2 },
        "all regular PRE/POST phases"
      );
    }
    assert_eq!(initial[32], 0);
    assert_eq!(initial[33], 2);
    assert_eq!(initial[66..], [2, 0]);
    let before = self.counts();
    self.run(0, 16);
    let after = self.counts();
    assert_eq!(after[10], before[10] + 1);
    assert_eq!(
      after[11],
      before[11] + 1,
      "nested manager→OnRefresh must not duplicate callbacks"
    );
    assert_eq!(after[32], 0);
    self.run(0, 3);
    let finalized = self.counts();
    assert_eq!(finalized[6], 1);
    assert_eq!(finalized[7], 0, "no POST after original invalidates the receiver page");
    unsafe { (self.restore)(0) };
    let before = self.counts();
    self.all(0);
    assert_eq!(
      self.counts(),
      before,
      "recreated addon before discovery remains original-only"
    );
    assert_eq!(unsafe { tick() }, 1);
    self.all(0);
    assert_eq!(self.counts()[32], 0);
    unsafe { (self.restore)(2) };
    let before = self.counts();
    self.all(2);
    assert_eq!(self.counts(), before);
    assert_eq!(unsafe { tick() }, 1);
    self.all(2);
    assert_eq!(self.counts()[32], 0);
    assert_eq!(unsafe { (self.control)() }, AN_OK);
    assert_eq!(unsafe { (self.end)(0) }, AN_OK);
    let stopped = self.counts();
    self.all(0);
    self.all(1);
    self.all(2);
    let healthy = self.counts();
    assert_eq!(&healthy[..34], &stopped[..34]);
    assert_eq!(healthy[66..], stopped[66..]);
    for i in 0..32 {
      assert_eq!(healthy[34 + i], if i == 6 || i == 7 { 0 } else { 3 });
    }
    self.run(1, 3);
    assert_eq!(self.counts()[40], 1);
    assert_eq!(self.counts()[41], 0);
    unsafe { (self.restore)(1) };
    assert_eq!(unsafe { tick() }, 1);
    assert_eq!(unsafe { (self.errors)() }, 0);
  }
  pub fn revoked(&self, finish: bool) {
    let before = self.counts();
    self.all(0);
    self.all(1);
    self.all(2);
    assert_eq!(self.counts(), before, "all31 active control phases bypassed on revoke");
    if finish {
      self.run(2, 3);
      assert_eq!(self.counts(), before);
      assert_eq!(unsafe { (self.end)(1) }, AN_OK);
      assert_eq!(unsafe { (self.errors)() }, 0);
      println!(
        "ADDON_LIFECYCLE_NATIVE_BODY_DONE operations=16 phases=31 finalize=pre_only_inaccessible_page float_bool_enum_pointer_abi=verified aliases_overrides=preserved slot150=preserved manager_virtual_refresh=one_pair recreation=next_tick cleanup=healthy_control provider_runtime=original_only"
      );
    }
  }
}
