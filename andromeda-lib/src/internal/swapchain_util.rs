use crate::exports::{PresentFn, ResizeBuffersFn};
use log::debug;
use std::{
  sync::atomic::{AtomicU64, Ordering},
  sync::{Arc, Condvar, Mutex, OnceLock},
  thread::ThreadId
};
use windows::Win32::{
  Foundation::HWND,
  Graphics::{
    Direct3D11::{ID3D11Device, ID3D11DeviceContext},
    Dxgi::IDXGISwapChain
  }
};
use windows::Win32::{
  System::Threading::GetCurrentProcessId,
  UI::WindowsAndMessaging::{GA_ROOT, GetAncestor, GetForegroundWindow, GetWindowThreadProcessId, IsWindowVisible}
};
use windows_core::{IUnknown, Interface};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backend {
  DX11,
  Vulkan
}

#[derive(Clone)]
pub struct TargetMetadata {
  pub key: usize,
  pub hwnd: usize,
  pub generation: u64,
  pub device_identity: usize,
  pub release_vtable: usize,
  pub creation_ticket: u64,
  pub present: PresentFn,
  pub resize: Option<ResizeBuffersFn>,
  pub gate: Arc<ResizeGate>
}

static TARGETS: OnceLock<Mutex<Vec<TargetMetadata>>> = OnceLock::new();
static RETIREMENTS: OnceLock<Mutex<Vec<(usize, u64)>>> = OnceLock::new();
static RELEASES_IN_PROGRESS: OnceLock<Mutex<Vec<(usize, usize)>>> = OnceLock::new();
static NEXT_GENERATION: AtomicU64 = AtomicU64::new(1);
static NEXT_CREATION_TICKET: AtomicU64 = AtomicU64::new(1);
fn registry() -> &'static Mutex<Vec<TargetMetadata>> {
  TARGETS.get_or_init(|| Mutex::new(Vec::new()))
}

fn retirements() -> &'static Mutex<Vec<(usize, u64)>> {
  RETIREMENTS.get_or_init(|| Mutex::new(Vec::new()))
}

fn releases_in_progress() -> &'static Mutex<Vec<(usize, usize)>> {
  RELEASES_IN_PROGRESS.get_or_init(|| Mutex::new(Vec::new()))
}

pub(crate) fn next_swapchain_creation_ticket() -> u64 {
  NEXT_CREATION_TICKET.fetch_add(1, Ordering::Relaxed)
}

pub(crate) fn mark_release_in_progress(key: usize, release_vtable: usize) {
  if let Ok(mut releases) = releases_in_progress().lock() {
    releases.push((key, release_vtable));
  }
}

pub(crate) fn unmark_release_in_progress(key: usize, release_vtable: usize) {
  if let Ok(mut releases) = releases_in_progress().lock() {
    if let Some(index) = releases.iter().rposition(|release| *release == (key, release_vtable)) {
      releases.swap_remove(index);
    }
  }
}

fn release_in_progress(key: usize, release_vtable: usize) -> bool {
  releases_in_progress()
    .lock()
    .ok()
    .is_some_and(|releases| releases.iter().any(|release| *release == (key, release_vtable)))
}

fn queue_retirement(key: usize, generation: u64) {
  if let Ok(mut requests) = retirements().lock() {
    if !requests.iter().any(|request| *request == (key, generation)) {
      requests.push((key, generation));
    }
  }
}

pub(crate) fn dx11_device_identity(device: &ID3D11Device) -> usize {
  device
    .cast::<IUnknown>()
    .map(|unknown| unknown.as_raw() as usize)
    .unwrap_or(device.as_raw() as usize)
}

pub fn register_swapchain(meta: TargetMetadata) {
  if let Ok(mut targets) = registry().lock() {
    if let Some(old) = targets.iter_mut().find(|old| old.key == meta.key) {
      if !release_in_progress(meta.key, meta.release_vtable) &&
        old.device_identity == meta.device_identity &&
        old.release_vtable == meta.release_vtable &&
        old.hwnd == meta.hwnd
      {
        let gate = Arc::clone(&old.gate);
        let generation = old.generation;
        *old = TargetMetadata {
          generation,
          gate,
          ..meta
        };
      } else {
        queue_retirement(old.key, old.generation);
        *old = TargetMetadata {
          generation: NEXT_GENERATION.fetch_add(1, Ordering::Relaxed),
          ..meta
        };
      }
    } else {
      targets.push(TargetMetadata {
        generation: NEXT_GENERATION.fetch_add(1, Ordering::Relaxed),
        ..meta
      });
    }
  }
}
pub fn find_dx11(key: usize) -> Option<TargetMetadata> {
  registry().lock().ok()?.iter().find(|meta| meta.key == key).cloned()
}
pub fn unique_dx11_target(hwnd: usize) -> Option<usize> {
  let targets = registry().lock().ok()?;
  let mut result = None;
  for target in targets.iter().filter(|target| target.hwnd == hwnd) {
    if result.is_some() {
      return None;
    }
    result = Some(target.key);
  }
  result
}

/// Retire a swapchain without retaining or touching its COM interface.  The
/// expected generation prevents a zero-ref callback for an older object from
/// deleting a replacement that reused the same raw address. The Present-thread
/// TLS host consumes the queued generation on its next Present.
pub(crate) fn retire_swapchain(key: usize, release_vtable: usize, expected_generation: u64) {
  if let Ok(mut targets) = registry().lock() {
    if let Some(index) = targets.iter().position(|target| {
      target.key == key && target.release_vtable == release_vtable && target.generation == expected_generation
    }) {
      let target = targets.remove(index);
      queue_retirement(target.key, target.generation);
    }
  }
}

/// Lifecycle callback for WM_NCDESTROY (or an equivalent host notification).
/// It removes every chain bound to the HWND and never drops UI state from the
/// calling thread.
pub(crate) fn retire_window(hwnd: usize) {
  if let Ok(mut targets) = registry().lock() {
    let mut index = 0;
    while index < targets.len() {
      if targets[index].hwnd == hwnd {
        let target = targets.remove(index);
        queue_retirement(target.key, target.generation);
      } else {
        index += 1;
      }
    }
  }
}

pub(crate) fn thread_host_needs_retirement(key: usize, generation: u64) -> bool {
  retirements()
    .lock()
    .ok()
    .is_some_and(|requests| requests.iter().any(|request| *request == (key, generation)))
}

pub(crate) fn acknowledge_thread_host_retirement(key: usize, generation: u64) {
  if let Ok(mut requests) = retirements().lock() {
    requests.retain(|request| *request != (key, generation));
  }
}

/// Select only an unambiguous, visible top-level window owned by this
/// process.  Prefer the foreground candidate; otherwise accept a sole
/// candidate.  This deliberately returns `None` for ambiguous windows rather
/// than attaching the overlay to whichever swap chain was registered first.
pub fn candidate_dx11_target() -> Option<(usize, usize)> {
  let dead_windows = registry()
    .lock()
    .ok()?
    .iter()
    .filter_map(|target| {
      let hwnd = HWND(target.hwnd as _);
      let mut owner_pid = 0;
      unsafe {
        GetWindowThreadProcessId(hwnd, Some(&mut owner_pid));
      }
      (owner_pid == 0 && !hwnd.0.is_null()).then_some(target.hwnd)
    })
    .collect::<Vec<_>>();
  for hwnd in dead_windows {
    retire_window(hwnd);
  }
  let targets = registry().lock().ok()?;
  let process = unsafe { GetCurrentProcessId() };
  let mut hwnds = targets
    .iter()
    .filter_map(|target| {
      let hwnd = HWND(target.hwnd as _);
      let top = unsafe { GetAncestor(hwnd, GA_ROOT) };
      let visible = unsafe { IsWindowVisible(hwnd).as_bool() };
      let mut owner_pid = 0;
      unsafe {
        GetWindowThreadProcessId(hwnd, Some(&mut owner_pid));
      }
      (visible && !hwnd.0.is_null() && top == hwnd && owner_pid == process).then_some(target.hwnd)
    })
    .collect::<Vec<_>>();
  hwnds.sort_unstable();
  hwnds.dedup();
  let foreground = unsafe { GetForegroundWindow() }.0 as usize;
  let hwnd = if hwnds.contains(&foreground) {
    foreground
  } else if hwnds.len() == 1 {
    hwnds[0]
  } else {
    debug!("skipping overlay target selection: multiple visible top-level game windows are ambiguous");
    return None;
  };
  let mut matching = targets.iter().filter(|target| target.hwnd == hwnd);
  let target = matching.next()?;
  if matching.next().is_some() {
    debug!("skipping overlay target selection: multiple swap chains belong to one game window");
    None
  } else {
    Some((hwnd, target.key))
  }
}

/// A Present lease prevents ResizeBuffers from racing a frame that still owns
/// a device context or a back-buffer view.  The mutex is held only while
/// changing this state; neither callbacks nor the original DXGI functions are
/// called while it is held.
pub struct ResizeGate {
  state: Mutex<ResizeState>,
  changed: Condvar
}

#[derive(Clone, Copy)]
enum ResizeState {
  Open {
    owner: Option<ThreadId>
  },
  Draining {
    present_owner: Option<ThreadId>,
    resize_owner: ThreadId
  },
  Resizing {
    owner: ThreadId
  },
  Suspended
}

impl ResizeGate {
  pub fn new() -> Self {
    Self {
      state: Mutex::new(ResizeState::Open { owner: None }),
      changed: Condvar::new()
    }
  }

  pub fn acquire_present(self: &Arc<Self>) -> Option<PresentLease> {
    let mut state = self.state.lock().ok()?;
    match *state {
      ResizeState::Open { owner: None } => {
        *state = ResizeState::Open {
          owner: Some(std::thread::current().id())
        };
        Some(PresentLease { gate: Arc::clone(self) })
      }
      ResizeState::Open { owner: Some(_) } |
      ResizeState::Draining { .. } |
      ResizeState::Resizing { .. } |
      ResizeState::Suspended => None
    }
  }

  /// Begin a resize, waiting for a frame on another thread to drain.  A
  /// resize called recursively by the Present owner cannot safely release the
  /// current frame's references, so it is rejected and the caller must still
  /// forward the original call unchanged. Plugin callbacks must not call
  /// ResizeBuffers/original ResizeBuffers during their frame callback.
  pub fn begin_resize(&self) -> ResizeBegin {
    let current = std::thread::current().id();
    let mut state = match self.state.lock() {
      Ok(state) => state,
      Err(_) => return ResizeBegin::Rejected
    };
    loop {
      match *state {
        ResizeState::Open { owner: None } | ResizeState::Suspended => {
          *state = ResizeState::Resizing { owner: current };
          return ResizeBegin::Owned;
        }
        ResizeState::Open { owner: Some(owner) } if owner == current => {
          return ResizeBegin::Rejected;
        }
        ResizeState::Open {
          owner: Some(present_owner)
        } => {
          *state = ResizeState::Draining {
            present_owner: Some(present_owner),
            resize_owner: current
          };
          state = match self.changed.wait(state) {
            Ok(state) => state,
            Err(_) => return ResizeBegin::Rejected
          };
        }
        ResizeState::Draining {
          present_owner: None,
          resize_owner
        } if resize_owner == current => {
          *state = ResizeState::Resizing { owner: resize_owner };
          return ResizeBegin::Owned;
        }
        ResizeState::Draining {
          present_owner: None, ..
        } => {
          state = match self.changed.wait(state) {
            Ok(state) => state,
            Err(_) => return ResizeBegin::Rejected
          };
        }
        ResizeState::Draining {
          present_owner: Some(owner),
          resize_owner
        } if resize_owner == current || owner == current => {
          return ResizeBegin::Rejected;
        }
        ResizeState::Draining { .. } => {
          state = match self.changed.wait(state) {
            Ok(state) => state,
            Err(_) => return ResizeBegin::Rejected
          };
        }
        ResizeState::Resizing { owner } if owner == current => {
          return ResizeBegin::Rejected;
        }
        ResizeState::Resizing { .. } => {
          state = match self.changed.wait(state) {
            Ok(state) => state,
            Err(_) => return ResizeBegin::Rejected
          };
        }
      }
    }
  }

  pub fn finish_resize(&self, succeeded: bool) {
    if let Ok(mut state) = self.state.lock() {
      *state = if succeeded {
        ResizeState::Open { owner: None }
      } else {
        ResizeState::Suspended
      };
      self.changed.notify_all();
    }
  }
}

pub enum ResizeBegin {
  Owned,
  Rejected
}

pub struct PresentLease {
  gate: Arc<ResizeGate>
}

impl Drop for PresentLease {
  fn drop(&mut self) {
    if let Ok(mut state) = self.gate.state.lock() {
      match &mut *state {
        ResizeState::Open { owner } if owner.is_some() => {
          *owner = None;
          self.gate.changed.notify_all();
        }
        ResizeState::Draining { present_owner, .. } if present_owner.is_some() => {
          *present_owner = None;
          self.gate.changed.notify_all();
        }
        _ => {}
      }
    }
  }
}

pub struct DX11Swapchain {
  pub swapchain: IDXGISwapChain,
  pub device: ID3D11Device,
  pub context: ID3D11DeviceContext,
  pub hwnd: HWND,
  pub generation: u64,
  pub device_identity: usize,
  pub original_present: PresentFn,
  pub original_resize: Option<ResizeBuffersFn>,
  pub(crate) lease: PresentLease
}
impl DX11Swapchain {
  pub unsafe fn from_present(this: *mut IDXGISwapChain, meta: TargetMetadata) -> Option<Self> {
    let lease = meta.gate.acquire_present()?;
    let sc = IDXGISwapChain::from_raw_borrowed(&(this as *mut _))?.clone();
    let device = sc.GetDevice::<ID3D11Device>().ok()?;
    if dx11_device_identity(&device) != meta.device_identity {
      return None;
    }
    let context = device.GetImmediateContext().ok()?;
    Some(Self {
      swapchain: sc,
      device,
      context,
      hwnd: HWND(meta.hwnd as _),
      generation: meta.generation,
      device_identity: meta.device_identity,
      original_present: meta.present,
      original_resize: meta.resize,
      lease
    })
  }
  pub fn key(&self) -> usize {
    self.swapchain.as_raw() as usize
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::{
    sync::{Arc, Barrier, mpsc::channel},
    thread
  };
  use windows::core::HRESULT;

  unsafe extern "system" fn metadata_present(_this: *mut IDXGISwapChain, _sync: u32, _flags: u32) -> HRESULT {
    HRESULT(0)
  }

  unsafe extern "system" fn metadata_resize(
    _this: *mut IDXGISwapChain,
    _count: u32,
    _width: u32,
    _height: u32,
    _format: u32,
    _flags: u32
  ) -> HRESULT {
    HRESULT(0)
  }

  #[test]
  fn metadata_keeps_distinct_chain_ids_with_shared_present_slot() {
    let gate_a = Arc::new(ResizeGate::new());
    let gate_b = Arc::new(ResizeGate::new());
    register_swapchain(TargetMetadata {
      key: 0xA11,
      hwnd: 0xCAFE,
      generation: 0,
      device_identity: 1,
      release_vtable: 0xA1,
      creation_ticket: 1,
      present: metadata_present,
      resize: Some(metadata_resize),
      gate: gate_a
    });
    register_swapchain(TargetMetadata {
      key: 0xB22,
      hwnd: 0xBABE,
      generation: 0,
      device_identity: 1,
      release_vtable: 0xB2,
      creation_ticket: 2,
      present: metadata_present,
      resize: Some(metadata_resize),
      gate: gate_b
    });
    let a = find_dx11(0xA11).expect("chain A metadata");
    let b = find_dx11(0xB22).expect("chain B metadata");
    assert_eq!(a.present as usize, metadata_present as usize);
    assert_eq!(b.present as usize, metadata_present as usize);
    assert_ne!(a.key, b.key);
  }

  #[test]
  fn lifecycle_retire_removes_destroyed_chain_and_advances_device_generation() {
    let key = 0xD00D;
    register_swapchain(TargetMetadata {
      key,
      hwnd: 0xD00E,
      generation: 0,
      device_identity: 11,
      release_vtable: 0xD1,
      creation_ticket: 3,
      present: metadata_present,
      resize: Some(metadata_resize),
      gate: Arc::new(ResizeGate::new())
    });
    let first = find_dx11(key).expect("initial chain metadata");
    register_swapchain(TargetMetadata {
      key,
      hwnd: 0xD00E,
      generation: 0,
      device_identity: 22,
      release_vtable: 0xD2,
      creation_ticket: 4,
      present: metadata_present,
      resize: Some(metadata_resize),
      gate: Arc::new(ResizeGate::new())
    });
    let replacement = find_dx11(key).expect("replacement chain metadata");
    assert_ne!(first.generation, replacement.generation);
    assert_eq!(replacement.device_identity, 22);
    assert!(thread_host_needs_retirement(key, first.generation));
    acknowledge_thread_host_retirement(key, first.generation);
    assert!(!thread_host_needs_retirement(key, first.generation));

    retire_window(0xD00E);
    assert!(find_dx11(key).is_none());
    assert!(thread_host_needs_retirement(key, replacement.generation));
    acknowledge_thread_host_retirement(key, replacement.generation);
    assert!(!thread_host_needs_retirement(key, replacement.generation));
  }

  #[test]
  fn release_generation_guard_preserves_replacement_registered_during_release() {
    let key = 0xE00D;
    let release_vtable = 0xE1;
    register_swapchain(TargetMetadata {
      key,
      hwnd: 0xE00E,
      generation: 0,
      device_identity: 31,
      release_vtable,
      creation_ticket: 5,
      present: metadata_present,
      resize: Some(metadata_resize),
      gate: Arc::new(ResizeGate::new())
    });
    let old = find_dx11(key).expect("original metadata");

    // The original Release callback can re-enter creation before the hook
    // gets to retire the zero-ref object.  A pending release forces a fresh
    // generation, while the expected-generation check protects it below.
    mark_release_in_progress(key, release_vtable);
    register_swapchain(TargetMetadata {
      key,
      hwnd: 0xE00E,
      generation: 0,
      device_identity: 31,
      release_vtable,
      creation_ticket: 6,
      present: metadata_present,
      resize: Some(metadata_resize),
      gate: Arc::new(ResizeGate::new())
    });
    let replacement = find_dx11(key).expect("replacement metadata");
    unmark_release_in_progress(key, release_vtable);
    assert_ne!(old.generation, replacement.generation);

    retire_swapchain(key, release_vtable, old.generation);
    assert_eq!(find_dx11(key).map(|meta| meta.generation), Some(replacement.generation));
    retire_swapchain(key, release_vtable, replacement.generation);
    assert!(find_dx11(key).is_none());
  }

  #[test]
  fn resize_gate_rejects_owner_and_suspends_after_failed_resize() {
    let gate = Arc::new(ResizeGate::new());
    let lease = gate.acquire_present().expect("present lease");
    assert!(matches!(gate.begin_resize(), ResizeBegin::Rejected));
    drop(lease);

    assert!(matches!(gate.begin_resize(), ResizeBegin::Owned));
    gate.finish_resize(false);
    assert!(gate.acquire_present().is_none());
    assert!(matches!(gate.begin_resize(), ResizeBegin::Owned));
    gate.finish_resize(true);
    assert!(gate.acquire_present().is_some());
  }

  #[test]
  fn resize_gate_rejects_overlapping_present_without_sleeping() {
    let gate = Arc::new(ResizeGate::new());
    let first = gate.acquire_present().expect("first Present owner");
    let barrier = Arc::new(Barrier::new(2));
    let other_gate = Arc::clone(&gate);
    let other_barrier = Arc::clone(&barrier);
    let other = thread::spawn(move || {
      other_barrier.wait();
      other_gate.acquire_present().is_none()
    });
    barrier.wait();
    assert!(other.join().expect("overlap worker"));
    drop(first);
  }

  #[test]
  fn resize_gate_drains_other_owner_without_polling() {
    let gate = Arc::new(ResizeGate::new());
    let first = gate.acquire_present().expect("first Present owner");
    let (started, ready) = channel();
    let other_gate = Arc::clone(&gate);
    let worker = thread::spawn(move || {
      started.send(()).expect("resize worker start");
      let result = other_gate.begin_resize();
      other_gate.finish_resize(true);
      result
    });
    ready.recv().expect("resize worker started");
    drop(first);
    assert!(matches!(worker.join().expect("resize worker"), ResizeBegin::Owned));
  }
}
