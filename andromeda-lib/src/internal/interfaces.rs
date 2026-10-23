use std::{cell::RefCell, sync::Arc, thread::ThreadId};

use crate::{
  internal::swapchain_util::{
    DX11Swapchain, acknowledge_thread_host_retirement, candidate_dx11_target, dx11_device_identity, find_dx11,
    thread_host_needs_retirement
  },
  ui::UiHost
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
      crate::egui_backend::win32_backend::bind_target(target.hwnd);
      unsafe {
        crate::egui_backend::win32_backend::request_wndproc_install(target.hwnd);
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
          dx11_device_identity(&host.device) != target.device_identity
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
    let input = crate::egui_backend::win32_backend::take_input(target.hwnd);
    if host
      .frame(input, Some(rtv), |ctx| {
        crate::ui::main_window::draw(ctx);
        crate::plugins::draw_plugins(ctx);
      })
      .is_err()
    {
      host.reset_device();
    }
  });
}

/// Drops retired UI state only on the thread that owns the TLS.  Release and
/// window-destruction callbacks merely enqueue generations from their caller.
pub(crate) fn retire_thread_host() {
  let host_identity = UI_HOST.with(|slot| slot.borrow().as_ref().map(|host| (host.swapchain_key, host.generation)));
  let Some((key, generation)) = host_identity else {
    return;
  };
  if thread_host_needs_retirement(key, generation) {
    UI_HOST.with(|slot| {
      *slot.borrow_mut() = None;
    });
    acknowledge_thread_host_retirement(key, generation);
  }
}

#[cfg(test)]
mod tests {
  use super::Interfaces;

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
}
