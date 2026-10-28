use std::{cell::RefCell, sync::Arc, thread::ThreadId};

use windows::Win32::Foundation::HWND;

use crate::{
  graphics::dx11::{
    DX11Swapchain, acknowledge_thread_host_retirement, candidate_dx11_target, find_dx11, thread_host_needs_retirement
  },
  ui::{FrameCompletion, UiHost}
};

thread_local! { static UI_HOST: RefCell<Option<UiHost>> = const { RefCell::new(None) }; }

/// Cross-thread state contains only target identity. COM/context/UI ownership stays
/// in the Present thread's TLS and is never moved with an unsafe Send/Sync impl.
pub(crate) struct Interfaces {
  selected_hwnd: Option<isize>,
  selected_target: Option<usize>,
  selected_thread: Option<ThreadId>,
  selected_generation: Option<u64>,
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
      retired_previous_owner: None,
      pending_owner_change: None
    }
  }

  pub fn accept_target(&mut self, target: &DX11Swapchain) -> bool {
    if let Some(selected_target) = self.selected_target {
      let stale = find_dx11(selected_target)
        .map(|meta| Some(meta.generation) != self.selected_generation)
        .unwrap_or(true);
      if stale {
        self.retire_selected_target();
      }
    }
    if target.hwnd.0.is_null() {
      return false;
    }
    let selected = target.hwnd.0 as usize;
    let Some((candidate_hwnd, key)) = candidate_dx11_target() else {
      return false;
    };
    if candidate_hwnd != selected || key != target.key() {
      return false;
    }
    let accepted =
      self.accept_validated_selection(selected as isize, key, target.generation, std::thread::current().id());
    if accepted {
      crate::platform::win32::bind_target(target.hwnd);
      unsafe {
        crate::platform::win32::request_wndproc_install(target.hwnd);
      }
    }
    accepted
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

pub(crate) unsafe fn render_on_present_thread(target: Arc<DX11Swapchain>, flags: u32) {
  retire_thread_host();
  if flags & 0x1 != 0 {
    return;
  }
  if let Ok(desc) = target.swapchain.GetDesc() &&
    (desc.BufferDesc.Width == 0 || desc.BufferDesc.Height == 0)
  {
    return;
  }
  UI_HOST.with(|slot| {
    let mut host = slot.borrow_mut();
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
      Ok(None) => return,
      Err(_) => {
        host.reset_device();
        return;
      }
    };
    let input = crate::platform::win32::take_input(target.hwnd);
    match host.frame(input, Some(rtv), |ctx| {
      crate::ui::main_window::draw(ctx);
      crate::plugins::draw_plugins(ctx);
    }) {
      Ok(completion) => crate::ui::report_frame_completion(completion),
      Err(_) => {
        crate::ui::report_frame_completion(FrameCompletion::Error);
        host.reset_device();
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
      key,
      hwnd,
      generation: 0,
      device_identity: 1,
      release_vtable: 0xF01,
      creation_ticket: 0xF02,
      present: test_present,
      resize: None,
      gate: Arc::new(ResizeGate::new())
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
