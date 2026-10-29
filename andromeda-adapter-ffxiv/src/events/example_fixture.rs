//! Actual example DLL/service with a controlled frame-only UI sink.
use super::{Producer, delivery::Service};
use andromeda_abi::*;
use andromeda_common::adapters::{AdapterEventDrain, InterfaceProvider, SessionAccess};
use andromeda_ffxiv_api::client_state::*;
use std::{
  cell::{Cell, RefCell},
  ffi::c_void,
  sync::{
    Arc, OnceLock,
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
struct Bridge {
  service: OnceLock<Arc<Service>>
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
    minor: 0
  },
  panel: Some(panel),
  label: Some(label),
  button: None,
  checkbox: None,
  slider_f32: None
};

pub(super) struct Example {
  pub service: Arc<Service>,
  descriptor: AnPluginV1,
  probe: unsafe extern "C" fn(*mut u64),
  healthy: Box<AtomicU64>
}
impl Example {
  pub fn new(producer: &Arc<Producer>, path: &str) -> Self {
    let bridge = Box::leak(Box::new(Bridge {
      service: OnceLock::new()
    }));
    let context = bridge as *mut Bridge as usize;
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
    assert_eq!(
      unsafe { descriptor.start.unwrap()(descriptor.plugin_context, host) },
      AN_OK
    );
    assert!(
      service.begin_pass().unwrap().step().unwrap().is_none(),
      "not active during start"
    );
    assert_eq!(service.activate_session(1), AN_OK);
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
      descriptor,
      probe: unsafe { symbol(module, b"andromeda_ffxiv_events_probe\0") },
      healthy
    }
  }
  pub fn counts(&self) -> [u64; 7] {
    let mut out = [0; 7];
    unsafe { (self.probe)(out.as_mut_ptr()) };
    out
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
    UI_ACTIVE.with(|active| active.set(true));
    assert_eq!(
      unsafe { self.descriptor.frame.unwrap()(self.descriptor.plugin_context, 1, 1) },
      AN_OK
    );
    UI_ACTIVE.with(|active| active.set(false));
    LABELS.with(|labels| {
      assert!(
        labels
          .borrow()
          .iter()
          .any(|s| s.contains("Logout type/code: 2 / 90002"))
      )
    });
  }
  pub fn stop(&self) {
    self.service.close_session(1);
    assert_eq!(
      unsafe { self.descriptor.stop.unwrap()(self.descriptor.plugin_context, 0) },
      AN_OK
    );
  }
  pub fn healthy(&self) -> u64 {
    self.healthy.load(Ordering::Relaxed)
  }
}
impl Drop for Example {
  fn drop(&mut self) {
    self.service.close_session(1);
    self.service.close_session(2);
  }
}
