//! Actual example DLL/service with a controlled frame-only UI sink.
use super::{Producer, delivery::Service};
use andromeda_abi::*;
use andromeda_abi::{framework::*, lifecycle::*};
use andromeda_common::adapters::{AdapterEventDrain, InterfaceProvider, SessionAccess};
use andromeda_common::framework::FrameworkService;
use andromeda_ffxiv_api::client_state::*;
use std::{
  cell::{Cell, RefCell},
  ffi::c_void,
  sync::{
    Arc, Barrier, OnceLock,
    atomic::{AtomicU64, Ordering}
  }
};
use windows::{
  Win32::{
    Foundation::HMODULE,
    System::LibraryLoader::{GetProcAddress, LoadLibraryW}
  },
  core::{PCSTR, PCWSTR}
};

thread_local! { static UI_ACTIVE: Cell<bool> = const { Cell::new(false) }; static LABELS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) }; }
thread_local! { static RENDER_OVERLAP:RefCell<Option<(Arc<Barrier>,Arc<Barrier>)>>=const {RefCell::new(None)}; }
struct Bridge {
  service: OnceLock<Arc<Service>>,
  framework: Arc<FrameworkService>
}
struct Access {
  contexts: [usize; 2]
}
impl SessionAccess for Access {
  fn validate(&self, context: *mut c_void) -> Result<u64, AnStatus> {
    self
      .contexts
      .iter()
      .position(|c| *c == context as usize)
      .map(|i| i as u64 + 1)
      .ok_or(AN_STATUS_REVOKED)
  }
}
unsafe fn symbol<F: Copy>(module: HMODULE, name: &'static [u8]) -> F {
  let address = unsafe { GetProcAddress(module, PCSTR(name.as_ptr())) }.expect("example export");
  unsafe { std::mem::transmute_copy(&address) }
}
unsafe extern "C" fn query(
  context: *mut c_void,
  name: AnStr,
  major: u32,
  minor: u32,
  size: u32,
  out: *mut *const c_void
) -> AnStatus {
  unsafe { *out = std::ptr::null() };
  if major != 1 || minor != 0 {
    return AN_STATUS_VERSION;
  }
  let name = unsafe { std::slice::from_raw_parts(name.ptr, name.len as usize) };
  let bridge = unsafe { &*(context as *const Bridge) };
  let table = if name == b"ffxiv.client_state" {
    bridge.service.get().unwrap().resolve(context).unwrap().as_ptr()
  } else if name == b"game.framework" {
    bridge.framework.resolve(context).unwrap().as_ptr()
  } else if name == b"ui.immediate" {
    (&UI as *const AnUiV1).cast()
  } else {
    return AN_STATUS_NOT_FOUND;
  };
  if unsafe { (*(table as *const AnHeader)).struct_size } < size {
    return AN_STATUS_VERSION;
  }
  unsafe { *out = table };
  AN_OK
}
unsafe extern "C" fn log(_: *mut c_void, _: u32, _: AnStr) -> AnStatus {
  AN_OK
}
unsafe extern "C" fn label(_: u64, _: u64, value: AnStr) -> AnStatus {
  if !UI_ACTIVE.with(Cell::get) {
    return AN_STATUS_NOT_READY;
  }
  if let Some((entered, resume)) = RENDER_OVERLAP.with(|slot| slot.borrow_mut().take()) {
    entered.wait();
    resume.wait();
  }
  let bytes = unsafe { std::slice::from_raw_parts(value.ptr, value.len as usize) };
  LABELS.with(|labels| labels.borrow_mut().push(String::from_utf8_lossy(bytes).into_owned()));
  AN_OK
}
unsafe extern "C" fn panel(
  frame: u64,
  scope: u64,
  _: u64,
  _: AnStr,
  body: Option<AnUiScopeFn>,
  user: *mut c_void
) -> AnStatus {
  if !UI_ACTIVE.with(Cell::get) {
    return AN_STATUS_NOT_READY;
  }
  unsafe { body.unwrap()(frame, scope + 1, user) }
}
static UI: AnUiV1 = AnUiV1 {
  header: AnHeader {
    struct_size: std::mem::size_of::<AnUiV1>() as u32,
    major: 1,
    minor: 1
  },
  panel: Some(panel),
  label: Some(label),
  button: None,
  checkbox: None,
  slider_f32: None,
  panel_ex: None,
  input_text: None
};

pub(super) struct Example {
  pub service: Arc<Service>,
  framework: Arc<FrameworkService>,
  framework_session: u64,
  descriptor: AnPluginV1,
  probe: unsafe extern "C" fn(*mut u64),
  framework_probe: unsafe extern "C" fn(*mut u64),
  healthy: Box<AtomicU64>
}
impl Example {
  pub fn new(
    producer: &Arc<Producer>,
    path: &str,
    framework: &Arc<FrameworkService>,
    register_context: impl FnOnce(usize) -> u64
  ) -> Self {
    Self::load(producer, path, framework, register_context, false)
  }
  pub fn failed_start(
    producer: &Arc<Producer>,
    path: &str,
    framework: &Arc<FrameworkService>,
    register_context: impl FnOnce(usize) -> u64
  ) {
    let example = Self::load(producer, path, framework, register_context, true);
    assert_eq!(example.framework_counts()[..2], [0, 0]);
    assert_eq!(example.framework_counts()[11], 0);
  }
  fn load(
    producer: &Arc<Producer>,
    path: &str,
    framework: &Arc<FrameworkService>,
    register_context: impl FnOnce(usize) -> u64,
    reject_task: bool
  ) -> Self {
    let bridge = Box::leak(Box::new(Bridge {
      service: OnceLock::new(),
      framework: framework.clone()
    }));
    let context = bridge as *mut Bridge as usize;
    let framework_session = register_context(context);
    framework.bind_session(framework_session, context).unwrap();
    let healthy_context = Box::leak(Box::new(0u64)) as *mut u64 as usize;
    let service = Service::new(
      producer.stream.clone(),
      producer.callbacks.clone(),
      Arc::new(Access {
        contexts: [context, healthy_context]
      })
    )
    .unwrap();
    bridge.service.set(service.clone()).ok().unwrap();
    service.bind_session(1, context).unwrap();
    service.bind_session(2, healthy_context).unwrap();
    let host = Box::leak(Box::new(AnHostV1 {
      header: AnHeader {
        struct_size: std::mem::size_of::<AnHostV1>() as u32,
        major: 1,
        minor: 0
      },
      session_context: context as *mut c_void,
      log: Some(log),
      query_interface: Some(query)
    }));
    let wide = path.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
    let module = unsafe { LoadLibraryW(PCWSTR(wide.as_ptr())) }.unwrap();
    let entry = unsafe {
      symbol::<unsafe extern "C" fn(u32, *const AnHeader, *mut c_void, u32) -> AnStatus>(
        module,
        b"andromeda_plugin_entry\0"
      )
    };
    let mut descriptor = AnPluginV1::default();
    assert_eq!(
      unsafe {
        entry(
          1,
          (&*host as *const AnHostV1).cast(),
          (&mut descriptor as *mut AnPluginV1).cast(),
          std::mem::size_of::<AnPluginV1>() as u32
        )
      },
      AN_OK
    );
    let framework_table = unsafe { &*(framework.resolve(context as *mut _).unwrap().as_ptr() as *const AnFrameworkV1) };
    let mut fillers = Vec::new();
    if reject_task {
      // A real per-session quota leaves room for Update but not its startup
      // task. No fake framework implementation or production failure switch.
      for _ in 0..127 {
        fillers.push(subscribe_noop(framework_table, context));
      }
    }
    assert_eq!(
      unsafe { descriptor.start.unwrap()(descriptor.plugin_context, host) },
      if reject_task { AN_STATUS_NOT_READY } else { AN_OK }
    );
    let framework_probe =
      unsafe { symbol::<unsafe extern "C" fn(*mut u64)>(module, b"andromeda_ffxiv_framework_probe\0") };
    let mut initial_framework = [0; 12];
    unsafe { framework_probe(initial_framework.as_mut_ptr()) };
    assert_eq!(
      &initial_framework[..11],
      &[0; 11],
      "start must not invoke native callbacks"
    );
    assert_eq!(initial_framework[11], if reject_task { 0 } else { 3 });
    if reject_task {
      fillers.push(subscribe_noop(framework_table, context));
      let mut extra = AnFrameworkSubscription::default();
      assert_eq!(
        unsafe {
          framework_table.subscribe_update.unwrap()(
            context as *mut _,
            Some(noop_update),
            std::ptr::null_mut(),
            &mut extra,
            32
          )
        },
        AN_STATUS_NOT_READY
      );
      for handle in fillers {
        release_framework(framework_table, context, handle);
      }
      prove_event_rollback(&service, context);
      println!(
        "FFXIV_FRAMEWORK_START_ROLLBACK_BODY_DONE update_and_event_handles=reclaimed start_task=quota_rejected cleanup=without_stop"
      );
    }
    assert!(
      service.begin_pass().unwrap().step().unwrap().is_none(),
      "not active during start"
    );
    if !reject_task {
      assert_eq!(service.activate_session(1), AN_OK);
      assert_eq!(framework.activate_session(framework_session), AN_OK);
    }
    let healthy = Box::new(AtomicU64::new(0));
    unsafe extern "C" fn healthy_callback(user: *mut c_void, _: *const AnFfxivClientStateEventV1) -> AnStatus {
      unsafe { &*(user as *const AtomicU64) }.fetch_add(1, Ordering::Relaxed);
      AN_OK
    }
    let mut handle = AnFfxivClientStateSubscription::default();
    let mut initial = AnFfxivClientStateSnapshotV1::default();
    let table =
      unsafe { &*(service.resolve(healthy_context as *mut c_void).unwrap().as_ptr() as *const AnFfxivClientStateV1) };
    assert_eq!(
      unsafe {
        table.subscribe.unwrap()(
          healthy_context as *mut c_void,
          Some(healthy_callback),
          healthy.as_ref() as *const _ as *mut c_void,
          &mut handle,
          32,
          &mut initial,
          48
        )
      },
      AN_OK
    );
    assert_eq!(service.activate_session(2), AN_OK);
    Self {
      service,
      framework: framework.clone(),
      framework_session,
      descriptor,
      probe: unsafe { symbol(module, b"andromeda_ffxiv_events_probe\0") },
      framework_probe,
      healthy
    }
  }
  pub fn counts(&self) -> [u64; 7] {
    let mut out = [0; 7];
    unsafe { (self.probe)(out.as_mut_ptr()) };
    out
  }
  pub fn framework_counts(&self) -> [u64; 12] {
    let mut out = [0; 12];
    unsafe { (self.framework_probe)(out.as_mut_ptr()) };
    out
  }
  pub fn verify_framework(&self, tick: unsafe extern "system" fn() -> u8) {
    let first = self.framework_counts();
    assert_eq!(first[..2], [1, 1]);
    assert_eq!(first[5], first[2]);
    assert_eq!(first[6], first[2]);
    assert_eq!(first[7], 0, "callback-created task must wait");
    assert_eq!(first[8], first[2]);
    assert_eq!(first[9], 1, "startup task precedes first Update");
    assert_eq!(first[10], 2);
    assert_eq!(first[11], 7);
    self.draw();
    assert_eq!(
      self.framework_counts()[11],
      5,
      "render releases completed startup task only"
    );
    assert_eq!(unsafe { tick() }, 1);
    let second = self.framework_counts();
    assert_eq!(second[..2], [2, 2]);
    assert_eq!(second[2], first[2] + 1);
    assert_eq!(second[7], first[6] + 1);
    assert_eq!(second[10], 4);
    self.draw();
    assert_eq!(self.framework_counts()[11], 1, "one-shots do not leak quota slots");
    println!(
      "FFXIV_FRAMEWORK_EXAMPLE_BODY_DONE actual_c_plugin=verified startup_task=before_update callback_task=next_tick affinity=native render=overlapped_other_thread tasks=released"
    );
  }
  pub fn verify_pending_stop(&self, tick: unsafe extern "system" fn() -> u8) {
    assert_eq!(self.framework_counts()[..2], [0, 0]);
    assert_eq!(self.framework_counts()[11], 3);
    self.stop();
    let stopped = self.framework_counts();
    assert_eq!(stopped[11], 0);
    assert_eq!(unsafe { tick() }, 1);
    assert_eq!(
      self.framework_counts(),
      stopped,
      "queued task and update stay quiet after stop"
    );
    println!(
      "FFXIV_FRAMEWORK_PENDING_STOP_BODY_DONE queued_task=cancelled update=closed handles=released fresh_tick=quiet"
    );
  }
  pub fn drain(&self) -> usize {
    let mut pass = self.service.begin_pass().unwrap();
    let mut count = 0;
    while pass.step().unwrap().is_some() {
      count += 1;
    }
    count
  }
  pub fn draw(&self) {
    let callback = self.descriptor.frame.unwrap();
    let context = self.descriptor.plugin_context as usize;
    std::thread::spawn(move || render_example(callback, context))
      .join()
      .unwrap();
  }
  pub fn tick_during_render(&self, tick: unsafe extern "system" fn() -> u8) {
    let callback = self.descriptor.frame.unwrap();
    let context = self.descriptor.plugin_context as usize;
    let entered = Arc::new(Barrier::new(2));
    let resume = Arc::new(Barrier::new(2));
    let (render_entered, render_resume) = (entered.clone(), resume.clone());
    let render = std::thread::spawn(move || {
      RENDER_OVERLAP.with(|slot| *slot.borrow_mut() = Some((render_entered, render_resume)));
      render_example(callback, context);
    });
    entered.wait();
    let result = unsafe { tick() };
    resume.wait();
    render.join().unwrap();
    assert_eq!(result, 1);
  }
  pub fn stop(&self) {
    self.service.close_session(1);
    self.framework.close_session(self.framework_session);
    assert!(self.framework.session_quiescent(self.framework_session));
    assert_eq!(
      unsafe { self.descriptor.stop.unwrap()(self.descriptor.plugin_context, 0) },
      AN_OK
    );
    assert_eq!(self.framework_counts()[11], 0);
  }
  pub fn healthy(&self) -> u64 {
    self.healthy.load(Ordering::Relaxed)
  }
}

fn render_example(callback: AnPluginFrameFn, context: usize) {
  UI_ACTIVE.with(|active| active.set(true));
  assert_eq!(unsafe { callback(context as *mut _, 1, 1) }, AN_OK);
  UI_ACTIVE.with(|active| active.set(false));
  LABELS.with(|labels| {
    let labels = labels.borrow();
    assert!(labels.iter().any(|s| s.contains("Logout type/code: 2 / 90002")));
    assert!(labels.iter().any(|s| s.contains("Framework updates:")));
    assert!(labels.iter().any(|s| s.contains("One-shots:")));
  });
}
impl Drop for Example {
  fn drop(&mut self) {
    self.service.close_session(1);
    self.service.close_session(2);
    self.framework.close_session(self.framework_session);
  }
}

unsafe extern "C" fn noop_update(_: *mut c_void, _: *const AnFrameworkTickV1) -> AnStatus {
  AN_OK
}
fn subscribe_noop(table: &AnFrameworkV1, context: usize) -> AnFrameworkSubscription {
  let mut handle = AnFrameworkSubscription::default();
  assert_eq!(
    unsafe {
      table.subscribe_update.unwrap()(
        context as *mut _,
        Some(noop_update),
        std::ptr::null_mut(),
        &mut handle,
        32
      )
    },
    AN_OK
  );
  handle
}
fn release_framework(table: &AnFrameworkV1, context: usize, handle: AnFrameworkSubscription) {
  let mut cleanup = AnSubscriptionStateV1::default();
  assert_eq!(
    unsafe { table.unsubscribe.unwrap()(context as *mut _, handle, &mut cleanup, 16) },
    AN_OK
  );
  assert_eq!(cleanup.flags, 3);
  assert_eq!(unsafe { table.release.unwrap()(context as *mut _, handle) }, AN_OK);
}
fn prove_event_rollback(service: &Arc<Service>, context: usize) {
  unsafe extern "C" fn noop(_: *mut c_void, _: *const AnFfxivClientStateEventV1) -> AnStatus {
    AN_OK
  }
  let table = unsafe { &*(service.resolve(context as *mut _).unwrap().as_ptr() as *const AnFfxivClientStateV1) };
  let mut handles = Vec::new();
  for _ in 0..128 {
    let mut handle = AnFfxivClientStateSubscription::default();
    let mut snapshot = AnFfxivClientStateSnapshotV1::default();
    assert_eq!(
      unsafe {
        table.subscribe.unwrap()(
          context as *mut _,
          Some(noop),
          std::ptr::null_mut(),
          &mut handle,
          32,
          &mut snapshot,
          48
        )
      },
      AN_OK
    );
    handles.push(handle);
  }
  for handle in handles {
    let mut cleanup = AnSubscriptionStateV1::default();
    assert_eq!(
      unsafe { table.unsubscribe.unwrap()(context as *mut _, handle, &mut cleanup, 16) },
      AN_OK
    );
    assert_eq!(cleanup.flags, 3);
    assert_eq!(unsafe { table.release.unwrap()(context as *mut _, handle) }, AN_OK);
  }
}
