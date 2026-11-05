use std::{
  cell::{Cell, RefCell},
  sync::Arc,
  thread::ThreadId
};

use crate::graphics::dx11::diagnostics;
use windows::Win32::Foundation::HWND;
use windows_core::Interface;

use crate::{
  graphics::dx11::{
    DX11Swapchain, PresentLease, acknowledge_thread_host_retirement, candidate_dx11_target, find_dx11,
    thread_host_needs_retirement
  },
  ui::{FrameCompletion, UiHost}
};

#[cfg(feature = "dx12")]
use crate::{
  graphics::dx12::{Dx12Bridge, Dx12Swapchain, TextureShape},
  ui::UiFrameState
};

thread_local! { static UI_HOST: RefCell<Option<UiHost>> = const { RefCell::new(None) }; }
thread_local! { static UI_HOST_EPOCH: Cell<u64> = const { Cell::new(0) }; }

#[cfg(feature = "dx12")]
thread_local! { static DX12_UI_HOST: RefCell<Option<Dx12UiHost>> = const { RefCell::new(None) }; }

#[cfg(feature = "dx12")]
struct Dx12UiHost {
  key: usize,
  generation: u64,
  queue_identity: usize,
  state: UiFrameState,
  bridge: Dx12Bridge
}

/// Cross-thread state contains only target identity. COM/context/UI ownership stays
/// in the Present thread's TLS and is never moved with an unsafe Send/Sync impl.
pub(crate) struct Interfaces {
  selected_hwnd: Option<isize>,
  selected_target: Option<usize>,
  selected_thread: Option<ThreadId>,
  selected_generation: Option<u64>,
  render_owner_epoch: u64,
  retired_previous_owner: Option<ThreadId>,
  pending_owner_change: Option<(ThreadId, ThreadId)>
}

impl Interfaces {
  pub fn new() -> Self {
    Self {
      selected_hwnd: None,
      selected_target: None,
      selected_thread: None,
      selected_generation: None,
      render_owner_epoch: 0,
      retired_previous_owner: None,
      pending_owner_change: None
    }
  }

  pub fn accept_target(&mut self, target: &DX11Swapchain) -> bool {
    self.retire_stale_selection();
    if target.hwnd.0.is_null() {
      return false;
    }
    let selected = target.hwnd.0 as usize;
    let Some((candidate_hwnd, key)) = candidate_dx11_target() else {
      diagnostics::detail(0, target.key(), "no-candidate", || format!("hwnd={selected:#x}"));
      return false;
    };
    if candidate_hwnd != selected || key != target.key() {
      diagnostics::detail(0, target.key(), "different-candidate", || {
        format!("candidate={key:#x} hwnd={candidate_hwnd:#x}")
      });
      return false;
    }
    let accepted = self.accept_dx11_leased_selection(selected as isize, key, target.generation, &target.lease);
    diagnostics::detail(0, key, if accepted { "accepted" } else { "owner-mismatch" }, || {
      format!(
        "hwnd={selected:#x} generation={} selected_chain={:?} selected_generation={:?} selected_thread={:?}",
        target.generation, self.selected_target, self.selected_generation, self.selected_thread
      )
    });
    if accepted {
      crate::platform::win32::bind_target(target.hwnd);
      unsafe {
        crate::platform::win32::request_wndproc_install(target.hwnd);
      }
    }
    accepted
  }

  #[cfg(feature = "dx12")]
  pub fn accept_dx12_target(&mut self, hwnd: HWND, key: usize, generation: u64) -> bool {
    self.retire_stale_selection();
    if hwnd.0.is_null() {
      return false;
    }
    let Some((candidate_hwnd, candidate_key)) = crate::graphics::dx11::candidate_dx12_target() else {
      return false;
    };
    if candidate_hwnd != hwnd.0 as usize || candidate_key != key {
      return false;
    }
    let accepted = self.accept_validated_selection(hwnd.0 as isize, key, generation, std::thread::current().id());
    if accepted {
      crate::platform::win32::bind_target(hwnd);
      unsafe {
        crate::platform::win32::request_wndproc_install(hwnd);
      }
    }
    accepted
  }

  fn retire_stale_selection(&mut self) {
    let Some(selected_target) = self.selected_target else {
      return;
    };
    let stale = find_dx11(selected_target)
      .map(|meta| Some(meta.generation) != self.selected_generation)
      .or_else(|| {
        #[cfg(feature = "dx12")]
        {
          crate::graphics::dx11::find_dx12(selected_target)
            .map(|meta| Some(meta.generation) != self.selected_generation)
        }
        #[cfg(not(feature = "dx12"))]
        {
          None
        }
      })
      .unwrap_or(true);
    if stale {
      self.retire_selected_target();
    }
  }

  fn retire_selected_target(&mut self) {
    if self.selected_target.is_none() {
      return;
    }
    self.retired_previous_owner = self.selected_thread;
    self.selected_hwnd = None;
    self.selected_target = None;
    self.selected_thread = None;
    self.selected_generation = None;
  }

  fn accept_validated_selection(&mut self, hwnd: isize, key: usize, generation: u64, thread: ThreadId) -> bool {
    if self.selected_hwnd.is_none() {
      self.render_owner_epoch = self
        .render_owner_epoch
        .checked_add(1)
        .expect("render owner epoch exhausted");
      self.selected_hwnd = Some(hwnd);
      self.selected_target = Some(key);
      self.selected_thread = Some(thread);
      self.selected_generation = Some(generation);
    }
    let accepted = self.selected_hwnd == Some(hwnd) &&
      self.selected_target == Some(key) &&
      self.selected_generation == Some(generation) &&
      self.selected_thread == Some(thread);
    if accepted {
      if let Some(previous_thread) = self.retired_previous_owner.take() {
        self.pending_owner_change = (previous_thread != thread).then_some((previous_thread, thread));
      }
    }
    accepted
  }

  /// The target's exclusive Present lease spans selection, plugin notification,
  /// host rebuilding and rendering. A competing callback cannot hand off while
  /// the previous owner's overlay is still in flight. DX12 retains its policy.
  fn accept_dx11_leased_selection(&mut self, hwnd: isize, key: usize, generation: u64, _lease: &PresentLease) -> bool {
    let thread = std::thread::current().id();
    if self.selected_hwnd == Some(hwnd) &&
      self.selected_target == Some(key) &&
      self.selected_generation == Some(generation) &&
      let Some(previous) = self.selected_thread &&
      previous != thread
    {
      self.render_owner_epoch = self
        .render_owner_epoch
        .checked_add(1)
        .expect("render owner epoch exhausted");
      self.selected_thread = Some(thread);
      self.pending_owner_change = Some((previous, thread));
      log::debug!(
        "DX11 render owner handoff: chain={key:#x} generation={generation} previous={previous:?} replacement={thread:?} epoch={}",
        self.render_owner_epoch
      );
    }
    self.accept_validated_selection(hwnd, key, generation, thread)
  }

  pub(crate) fn render_owner_epoch(&self) -> u64 {
    self.render_owner_epoch
  }

  pub fn take_owner_change(&mut self) -> Option<(ThreadId, ThreadId)> {
    self.pending_owner_change.take()
  }

  pub fn invalidate_for(&mut self, key: usize) {
    if self.selected_target == Some(key) {
      // The resize gate drains the Present owner before this is called.  Keep
      // the selected HWND/thread, but let the next successful frame rebuild
      // its frame-local RTV.
    }
  }
}

/// Drop stale state only on its owning thread. Dormant owners retain their TLS
/// until they return (or exit); a returning owner must never reuse an old host.
fn refresh_host_owner<T>(host: &mut Option<T>, local_epoch: &Cell<u64>, epoch: u64) {
  if local_epoch.get() != epoch {
    *host = None;
    local_epoch.set(epoch);
  }
}

pub(crate) unsafe fn render_on_present_thread(target: Arc<DX11Swapchain>, flags: u32, owner_epoch: u64) {
  retire_thread_host();
  if flags & 0x1 != 0 {
    return;
  }
  if let Ok(desc) = target.swapchain.GetDesc() &&
    (desc.BufferDesc.Width == 0 || desc.BufferDesc.Height == 0)
  {
    diagnostics::detail(1, target.key(), "zero-size", String::new);
    return;
  }
  UI_HOST.with(|slot| {
    let mut host = slot.borrow_mut();
    UI_HOST_EPOCH.with(|epoch| refresh_host_owner(&mut *host, epoch, owner_epoch));
    if host
      .as_ref()
      .map(|host| {
        host.swapchain_key != target.key() ||
          host.generation != target.generation ||
          host.device_identity() != target.device_identity
      })
      .unwrap_or(true)
    {
      *host = Some(UiHost::new(
        target.hwnd,
        &target.swapchain,
        target.device.clone(),
        target.context.clone(),
        target.generation
      ));
    }
    let host = host.as_mut().expect("host initialized");
    let rtv = match host.ensure_target(&target.swapchain) {
      Ok(Some(rtv)) => rtv,
      Ok(None) => {
        diagnostics::detail(1, target.key(), "no-render-target", String::new);
        return;
      }
      Err(error) => {
        diagnostics::count(&diagnostics::ERRORS);
        diagnostics::detail(1, target.key(), "render-target-error", || format!("{error:?}"));
        host.reset_device();
        return;
      }
    };
    let input = crate::platform::win32::take_input(target.hwnd);
    match host.frame(input, Some(rtv), |ctx| {
      crate::ui::draw(ctx);
      crate::plugins::draw_plugins(ctx);
    }) {
      Ok(completion) => {
        let state = match completion {
          FrameCompletion::Completed => {
            diagnostics::count(&diagnostics::FRAMES);
            "frame-completed"
          }
          FrameCompletion::Skipped => "frame-skipped",
          FrameCompletion::Error => {
            diagnostics::count(&diagnostics::ERRORS);
            "frame-completion-error"
          }
        };
        diagnostics::detail(1, target.key(), state, String::new);
        crate::ui::report_frame_completion(completion);
      }
      Err(error) => {
        diagnostics::count(&diagnostics::ERRORS);
        diagnostics::detail(1, target.key(), "frame-error", || format!("{error:?}"));
        crate::ui::report_frame_completion(FrameCompletion::Error);
        host.reset_device();
      }
    }
  });
}

#[cfg(feature = "dx12")]
pub(crate) unsafe fn render_on_dx12_present_thread(target: &Dx12Swapchain) -> Result<(), String> {
  let Some(interfaces) = crate::internal::INTERFACES.get() else {
    return Err("shared interface selection is not initialized".to_string());
  };
  let (accepted, owner_change) = interfaces
    .lock()
    .ok()
    .map(|mut interfaces| {
      let accepted = interfaces.accept_dx12_target(target.hwnd, target.swapchain.as_raw() as usize, target.generation);
      let owner_change = accepted.then(|| interfaces.take_owner_change()).flatten();
      (accepted, owner_change)
    })
    .unwrap_or((false, None));
  if let Some((previous_thread, replacement_thread)) = owner_change {
    crate::plugins::notify_render_owner_change(previous_thread, replacement_thread);
  }
  if !accepted {
    return Err("DX12 target rejected by shared selection policy".to_string());
  }
  let buffer_index = target.buffer_index;
  let desc = target
    .swapchain
    .GetDesc()
    .map_err(|error| format!("DX12 GetDesc failed: {error}"))?;
  let shape = TextureShape {
    width: desc.BufferDesc.Width,
    height: desc.BufferDesc.Height,
    format: desc.BufferDesc.Format
  };
  if shape.width == 0 || shape.height == 0 {
    return Err("DX12 Present target has zero dimensions".to_string());
  }
  DX12_UI_HOST.with(|slot| {
    let mut slot = slot.borrow_mut();
    let replace = slot
      .as_ref()
      .map(|host| {
        host.key != target.swapchain.as_raw() as usize ||
          host.generation != target.generation ||
          host.queue_identity != target.queue.queue_identity
      })
      .unwrap_or(true);
    if replace {
      let bridge = {
        let _creation_scope = crate::graphics::dx12::CreationScope::enter();
        Dx12Bridge::new(target.queue.device.clone(), target.queue.queue.clone())
          .map_err(|error| format!("DX12 bridge creation failed: {error}"))?
      };
      *slot = Some(Dx12UiHost {
        key: target.swapchain.as_raw() as usize,
        generation: target.generation,
        queue_identity: target.queue.queue_identity,
        state: UiFrameState::new(),
        bridge
      });
    }
    let host = slot.as_mut().expect("DX12 UI host initialized");
    let input = crate::platform::win32::take_input(target.hwnd);
    let swapchain = target.swapchain.clone();
    let (state, bridge) = (&mut host.state, &mut host.bridge);
    let frame_result = state.frame(
      target.hwnd,
      input,
      Some(target.frame_sequence),
      |ctx| {
        crate::ui::draw(ctx);
        crate::plugins::draw_plugins(ctx);
      },
      |egui, output, pixels_per_point| {
        let resource = swapchain
          .GetBuffer::<windows::Win32::Graphics::Direct3D12::ID3D12Resource>(buffer_index)
          .map_err(|error| format!("DX12 GetBuffer failed: {error}"))?;
        let _creation_scope = crate::graphics::dx12::CreationScope::enter();
        let frame_target = bridge
          .prepare_present_target(resource, shape)
          .map_err(|error| format!("DX12 PRESENT->RT preparation failed: {error}"))?;
        let render_result = bridge.render(&frame_target, egui, output, pixels_per_point);
        let fence_result = bridge.wait_for_gpu();
        match (render_result, fence_result) {
          (Ok(()), Ok(_)) => {
            drop(frame_target);
            bridge.flush_deferred();
            Ok(true)
          }
          (Err(error), _) => {
            bridge.retain_uncertain_target(frame_target);
            Err(format!("DX12 egui render failed: {error}"))
          }
          (Ok(()), Err(error)) => {
            bridge.retain_uncertain_target(frame_target);
            Err(format!("DX12 fence completion failed: {error}"))
          }
        }
      }
    );
    match frame_result {
      Ok(completion) => {
        crate::ui::report_frame_completion(completion);
        Ok(())
      }
      Err(error) => {
        let failed = slot.take().expect("DX12 host still present after frame failure");
        // Never let an uncertain GPU owner be replaced or dropped.  The leak
        // retains the bridge, wrappers, native resources, command lists,
        // allocators, and pending completion events until process exit.
        let _leaked: &'static mut Dx12UiHost = Box::leak(Box::new(failed));
        Err(format!("DX12 UI frame failed: {error}"))
      }
    }
  })
}

#[cfg(feature = "dx12")]
pub(crate) fn retire_dx12_ui_host(key: usize) {
  DX12_UI_HOST.with(|slot| {
    if let Ok(mut slot) = slot.try_borrow_mut() {
      if slot.as_ref().is_some_and(|host| host.key == key) {
        let _ = slot.take();
      }
    }
  });
}

#[cfg(feature = "dx12")]
pub(crate) fn retain_failed_dx12_ui_host(key: usize) {
  DX12_UI_HOST.with(|slot| {
    if let Ok(mut slot) = slot.try_borrow_mut() {
      if slot.as_ref().is_some_and(|host| host.key == key) {
        if let Some(host) = slot.take() {
          let _leaked: &'static mut Dx12UiHost = Box::leak(Box::new(host));
        }
      }
    }
  });
}

/// Drops retired UI state only on the thread that owns the TLS.  Release and
/// window-destruction callbacks merely enqueue generations from their caller.
pub(crate) fn retire_thread_host() {
  drain_retired_thread_host(None);
}

/// Drain a retired host at the end of the selected window's teardown path.
///
/// A window can be destroyed after its final Present, so waiting for another
/// Present leaves the owner-local TLS host alive until CRT/loader teardown.
/// This function only observes and drops the host in the calling thread's TLS;
/// it never touches a host owned by another thread.
pub(crate) fn retire_thread_host_for_window(hwnd: HWND) {
  drain_retired_thread_host(Some(hwnd));
}

fn drain_retired_thread_host(expected_hwnd: Option<HWND>) {
  let identity = UI_HOST
    .try_with(|slot| {
      let host = slot.try_borrow().ok()?;
      let host = host.as_ref()?;
      expected_hwnd
        .map_or(true, |hwnd| host.hwnd == hwnd)
        .then_some((host.hwnd, host.swapchain_key, host.generation))
    })
    .ok()
    .flatten();
  let Some((host_hwnd, key, generation)) = identity else {
    return;
  };
  if !thread_host_needs_retirement(key, generation) {
    return;
  }
  let retired = UI_HOST
    .try_with(|slot| {
      let mut slot = slot.try_borrow_mut().ok()?;
      let host = slot.as_ref()?;
      if host.hwnd != host_hwnd || host.swapchain_key != key || host.generation != generation {
        return None;
      }
      slot.take().map(|host| (key, generation, host))
    })
    .ok()
    .flatten();
  let Some((key, generation, retired)) = retired else {
    return;
  };
  drop(retired);
  acknowledge_thread_host_retirement(key, generation);
}

#[cfg(test)]
mod tests {
  use std::sync::Arc;

  use super::{Interfaces, UI_HOST, retire_thread_host_for_window};
  use crate::graphics::dx11::{
    ResizeGate, TargetMetadata, acknowledge_thread_host_retirement, find_dx11, register_swapchain, retire_window,
    thread_host_needs_retirement
  };
  use windows::Win32::{Foundation::HWND, Graphics::Dxgi::IDXGISwapChain};
  use windows::core::HRESULT;

  unsafe extern "system" fn test_present(_this: *mut IDXGISwapChain, _sync: u32, _flags: u32) -> HRESULT {
    HRESULT(0)
  }

  #[test]
  fn dx11_handoff_waits_for_lease_and_rebuilds_returning_owner_on_its_thread() {
    use std::{
      cell::Cell,
      sync::{Mutex, mpsc},
      thread
    };

    // A non-Send stand-in checks the same epoch invalidation used by UI_HOST,
    // without needing a graphics device to exercise ownership and destruction.
    struct LocalHost {
      owner: thread::ThreadId,
      drops: std::rc::Rc<Cell<usize>>
    }
    impl Drop for LocalHost {
      fn drop(&mut self) {
        assert_eq!(self.owner, thread::current().id());
        self.drops.set(self.drops.get() + 1);
      }
    }

    let owner_a = thread::current().id();
    let gate = Arc::new(ResizeGate::new());
    let interfaces = Arc::new(Mutex::new(Interfaces::new()));
    let lease = gate.acquire_present().expect("A owns the in-flight frame");
    let epoch_a = {
      let mut selection = interfaces.lock().unwrap();
      assert!(selection.accept_dx11_leased_selection(1, 11, 1, &lease));
      assert_eq!(selection.take_owner_change(), None);
      selection.render_owner_epoch()
    };
    let drops = std::rc::Rc::new(Cell::new(0));
    let mut host = Some(LocalHost {
      owner: owner_a,
      drops: drops.clone()
    });
    let local_epoch = Cell::new(epoch_a);
    let (blocked_tx, blocked_rx) = mpsc::channel();
    let (released_tx, released_rx) = mpsc::channel();
    let replacement = thread::spawn({
      let gate = gate.clone();
      let interfaces = interfaces.clone();
      move || {
        assert!(gate.acquire_present().is_none(), "B cannot overlap A's overlay work");
        blocked_tx.send(()).unwrap();
        released_rx.recv().unwrap();
        let lease = gate.acquire_present().expect("B acquires after A drains");
        let owner_b = thread::current().id();
        let mut selection = interfaces.lock().unwrap();
        for (hwnd, key, generation) in [(2, 11, 1), (1, 22, 1), (1, 11, 2)] {
          assert!(!selection.accept_dx11_leased_selection(hwnd, key, generation, &lease));
          assert_eq!(selection.selected_thread, Some(owner_a));
          assert_eq!(selection.render_owner_epoch(), epoch_a);
          assert_eq!(selection.take_owner_change(), None);
        }
        assert!(selection.accept_dx11_leased_selection(1, 11, 1, &lease));
        let epoch_b = selection.render_owner_epoch();
        assert!(epoch_b > epoch_a);
        assert_eq!(selection.take_owner_change(), Some((owner_a, owner_b)));
        assert_eq!(selection.take_owner_change(), None);
        assert!(selection.accept_dx11_leased_selection(1, 11, 1, &lease));
        assert_eq!(selection.render_owner_epoch(), epoch_b, "stable owner preserves host");
        assert_eq!(selection.take_owner_change(), None);
        (owner_b, epoch_b)
      }
    });
    blocked_rx.recv().unwrap();
    assert_eq!(interfaces.lock().unwrap().selected_thread, Some(owner_a));
    drop(lease);
    released_tx.send(()).unwrap();
    let (owner_b, epoch_b) = replacement.join().unwrap();
    assert_eq!(drops.get(), 0, "B never destroys A's thread-local resources");

    let lease = gate.acquire_present().expect("returning A owns a new frame");
    let epoch_return = {
      let mut selection = interfaces.lock().unwrap();
      assert!(selection.accept_dx11_leased_selection(1, 11, 1, &lease));
      assert_eq!(selection.take_owner_change(), Some((owner_b, owner_a)));
      selection.render_owner_epoch()
    };
    assert!(epoch_return > epoch_b);
    super::refresh_host_owner(&mut host, &local_epoch, epoch_return);
    assert!(host.is_none(), "returning owner must construct a fresh host");
    assert_eq!(drops.get(), 1);
    host = Some(LocalHost {
      owner: owner_a,
      drops: drops.clone()
    });
    super::refresh_host_owner(&mut host, &local_epoch, epoch_return);
    assert!(host.is_some(), "same epoch reuses its own host");
    assert_eq!(drops.get(), 1);
  }

  #[test]
  fn retired_owner_survives_rejected_selection_until_different_owner_is_accepted() {
    let (thread_a, thread_b) = std::thread::scope(|scope| {
      let a = scope.spawn(|| std::thread::current().id());
      let b = scope.spawn(|| std::thread::current().id());
      (a.join().unwrap(), b.join().unwrap())
    });
    assert_ne!(thread_a, thread_b);

    let mut interfaces = Interfaces::new();
    assert!(interfaces.accept_validated_selection(1, 11, 1, thread_a));
    interfaces.retire_selected_target();
    assert_eq!(interfaces.retired_previous_owner, Some(thread_a));
    assert_eq!(interfaces.take_owner_change(), None);

    // An ambiguous/no-candidate Present does not consume the retirement.
    assert_eq!(interfaces.retired_previous_owner, Some(thread_a));
    assert!(interfaces.accept_validated_selection(2, 22, 2, thread_b));
    assert_eq!(interfaces.take_owner_change(), Some((thread_a, thread_b)));
    assert_eq!(interfaces.take_owner_change(), None);
  }

  #[test]
  fn same_owner_recreation_clears_retirement_without_notification() {
    let thread = std::thread::scope(|scope| scope.spawn(|| std::thread::current().id()).join().unwrap());
    let mut interfaces = Interfaces::new();
    assert!(interfaces.accept_validated_selection(1, 11, 1, thread));
    interfaces.retire_selected_target();
    assert!(interfaces.accept_validated_selection(1, 11, 2, thread));
    assert_eq!(interfaces.take_owner_change(), None);
    assert!(interfaces.accept_validated_selection(1, 11, 2, thread));
    assert_eq!(interfaces.take_owner_change(), None);
  }

  #[test]
  fn borrowed_ui_tls_defers_window_retirement_without_panicking() {
    let key = 0xF00D;
    let hwnd = 0xF00E;
    register_swapchain(TargetMetadata {
      backend: crate::graphics::dx11::Backend::DX11,
      key,
      hwnd,
      generation: 0,
      device_identity: 1,
      release_vtable: 0xF01,
      creation_ticket: 0xF02,
      present: test_present,
      resize: None,
      gate: Arc::new(ResizeGate::new()),
      #[cfg(feature = "dx12")]
      dx12_queue: None
    });
    let generation = find_dx11(key).expect("test target").generation;

    UI_HOST.with(|slot| {
      let borrow = slot.borrow();
      retire_window(hwnd);
      retire_thread_host_for_window(HWND(hwnd as _));
      assert!(thread_host_needs_retirement(key, generation));
      drop(borrow);
    });
    assert!(thread_host_needs_retirement(key, generation));
    acknowledge_thread_host_retirement(key, generation);
    assert!(!thread_host_needs_retirement(key, generation));
  }
}
