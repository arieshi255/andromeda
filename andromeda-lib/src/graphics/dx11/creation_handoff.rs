//! Thread-affine handoff for swap chains returned by nested creation calls.
//!
//! Creation hooks must not inspect or install hooks on a returned object until
//! the complete native creation tree has unwound.  In particular, a proxy may
//! call another creation API while the outer API is still writing its output.

use log::{debug, error};
use std::{
  cell::{Cell, RefCell},
  ffi::c_void,
  rc::Rc
};
#[cfg(feature = "dx12")]
use windows::Win32::Graphics::Direct3D12::{ID3D12CommandQueue, ID3D12Device};
use windows::Win32::Graphics::Dxgi::IDXGISwapChain;
use windows_core::{HRESULT, IUnknown, Interface};

use super::{swapchain_hooks, targets::next_swapchain_creation_ticket};

struct CreationNode {
  ticket: u64,
  output_slot: usize,
  raw_result: Option<usize>,
  owned_result: Option<IDXGISwapChain>,
  device: Option<IUnknown>,
  children: Vec<Rc<RefCell<CreationNode>>>
}

pub(super) struct CreationGuard {
  node: Rc<RefCell<CreationNode>>,
  parent: Option<Rc<RefCell<CreationNode>>>,
  completed: bool
}

struct PendingHandoff {
  swapchain: IDXGISwapChain,
  creation_ticket: u64,
  device: Option<IUnknown>
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SelectionKey {
  output_slot: usize,
  raw_result: usize,
  path: Vec<usize>,
  queue_lineage: Option<(usize, usize)>
}

thread_local! {
  static CREATION_STACK: RefCell<Vec<Rc<RefCell<CreationNode>>>> = const { RefCell::new(Vec::new()) };
  static PENDING_HANDOFFS: RefCell<Vec<PendingHandoff>> = const { RefCell::new(Vec::new()) };
  static DRAINING_HANDOFFS: Cell<bool> = const { Cell::new(false) };
}

impl CreationGuard {
  /// Start tracking immediately before entering the original creation API.
  /// The output slot is an address only; no output pointer is read here.
  pub(super) fn enter(output_slot: *mut c_void) -> Self {
    Self::enter_with_device(output_slot, std::ptr::null_mut())
  }

  pub(super) fn enter_with_device(output_slot: *mut c_void, device: *mut IUnknown) -> Self {
    let parent = CREATION_STACK.with(|stack| stack.borrow().last().cloned());
    let node = Rc::new(RefCell::new(CreationNode {
      ticket: next_swapchain_creation_ticket(),
      output_slot: output_slot as usize,
      raw_result: None,
      owned_result: None,
      device: None,
      children: Vec::new()
    }));
    CREATION_STACK.with(|stack| stack.borrow_mut().push(Rc::clone(&node)));
    // The node is visible before the native identity AddRef/QI.  Do not hold
    // a RefCell borrow across COM: reentrant proxy callbacks must observe the
    // active outer creation tree.
    let captured_device = if device.is_null() {
      None
    } else {
      let raw_device = device.cast::<c_void>();
      unsafe { IUnknown::from_raw_borrowed(&raw_device).map(|unknown| unknown.clone()) }
    };
    node.borrow_mut().device = captured_device;
    Self {
      node,
      parent,
      completed: false
    }
  }

  /// Finish one creation call.  Failed calls and null output pointers are
  /// deliberately not dereferenced and cannot erase a successful child.
  pub(super) unsafe fn complete(mut self, hr: HRESULT) {
    let node = Rc::clone(&self.node);
    let output_slot = node.borrow().output_slot as *mut *mut IDXGISwapChain;
    let raw = if hr.is_ok() && !output_slot.is_null() {
      let raw = *output_slot;
      (!raw.is_null()).then_some(raw)
    } else {
      None
    };

    // Keep the current node on the TLS stack while AddRef runs. A COM proxy
    // can re-enter another creation hook from AddRef; that nested observation
    // must still see the active outer tree and must not drain it early.
    let owned =
      raw.and_then(|raw| IDXGISwapChain::from_raw_borrowed(&(raw as *mut c_void)).map(|swapchain| swapchain.clone()));
    if let Some(raw) = raw {
      let mut node = node.borrow_mut();
      node.raw_result = Some(raw as usize);
      node.owned_result = owned;
    }

    let popped = CREATION_STACK.with(|stack| {
      let mut stack = stack.borrow_mut();
      if stack.last().is_some_and(|current| Rc::ptr_eq(current, &node)) {
        stack.pop();
        true
      } else {
        // Remove a violated node identity if an exceptional caller disturbed
        // nesting; never leave its TLS state behind for a later creation.
        stack.retain(|current| !Rc::ptr_eq(current, &node));
        false
      }
    });
    if !popped {
      // A violated nesting invariant must fail closed rather than attach a
      // partially captured object to an unrelated creation tree.
      self.completed = true;
      return;
    }

    let parent = self.parent.take();
    self.completed = true;
    if let Some(parent) = parent {
      parent.borrow_mut().children.push(node);
    } else {
      let handoffs = select_handoffs(node);
      PENDING_HANDOFFS.with(|pending| pending.borrow_mut().extend(handoffs));
    }
  }
}

impl Drop for CreationGuard {
  fn drop(&mut self) {
    if self.completed {
      return;
    }
    CREATION_STACK.with(|stack| {
      let mut stack = stack.borrow_mut();
      if stack.last().is_some_and(|current| Rc::ptr_eq(current, &self.node)) {
        stack.pop();
      }
    });
  }
}

fn is_prefix(prefix: &[usize], path: &[usize]) -> bool {
  prefix.len() <= path.len() && prefix.iter().zip(path).all(|(left, right)| left == right)
}

fn queue_lineage(device: &Option<IUnknown>) -> Option<(usize, usize)> {
  #[cfg(feature = "dx12")]
  {
    let device = device.as_ref()?;
    let queue = device.cast::<ID3D12CommandQueue>().ok()?;
    let queue_identity = queue.cast::<IUnknown>().ok()?.as_raw() as usize;
    let mut queue_device = None;
    unsafe {
      queue.GetDevice::<ID3D12Device>(&mut queue_device).ok()?;
    }
    let device_identity = queue_device?.cast::<IUnknown>().ok()?.as_raw() as usize;
    Some((device_identity, queue_identity))
  }
  #[cfg(not(feature = "dx12"))]
  {
    let _ = device;
    None
  }
}

#[cfg(feature = "dx12")]
fn has_conflicting_queue_lineage(keys: &[SelectionKey]) -> bool {
  let mut observed = std::collections::HashMap::<usize, usize>::new();
  keys
    .iter()
    .filter_map(|key| key.queue_lineage)
    .any(|(device, queue)| observed.insert(device, queue).is_some_and(|previous| previous != queue))
}

/// Fold only observations proven to be one writer lineage. Unsupported or
/// incomparable observations remain visible to the target registry so its
/// normal ambiguity policy can reject them rather than silently losing them.
fn deduplicate_raw_indices(keys: &[SelectionKey]) -> Vec<usize> {
  let mut unique = Vec::<usize>::new();
  for (index, key) in keys.iter().enumerate() {
    if let Some(existing_position) = unique.iter().position(|existing| {
      keys[*existing].raw_result == key.raw_result && keys[*existing].queue_lineage == key.queue_lineage
    }) {
      let existing = unique[existing_position];
      if key.path.len() < keys[existing].path.len() {
        unique[existing_position] = index;
      }
    } else {
      unique.push(index);
    }
  }
  unique
}

fn select_candidate_indices(keys: &[SelectionKey]) -> Vec<usize> {
  if keys.is_empty() {
    return Vec::new();
  }

  // First inspect the complete original observation set. A duplicate raw
  // pointer cannot conceal a distinct writer that is incomparable with one
  // of its duplicate observations.
  let has_incomparable_distinct_writers = keys.iter().enumerate().any(|(left_index, left)| {
    keys.iter().skip(left_index + 1).any(|right| {
      left.raw_result != right.raw_result && !is_prefix(&left.path, &right.path) && !is_prefix(&right.path, &left.path)
    })
  });
  let unique = deduplicate_raw_indices(keys);
  if has_incomparable_distinct_writers {
    return unique;
  }

  let first = unique[0];
  let same_slot = unique
    .iter()
    .all(|index| keys[*index].output_slot == keys[first].output_slot);
  let single_lineage = same_slot &&
    unique.iter().all(|left| {
      unique.iter().all(|right| {
        is_prefix(&keys[*left].path, &keys[*right].path) || is_prefix(&keys[*right].path, &keys[*left].path)
      })
    });
  if single_lineage {
    return vec![*unique.iter().min_by_key(|index| keys[**index].path.len()).unwrap()];
  }
  unique
}

fn collect_candidates(
  node: &Rc<RefCell<CreationNode>>,
  path: &mut Vec<usize>,
  candidates: &mut Vec<(SelectionKey, IDXGISwapChain, u64, Option<IUnknown>)>
) {
  let (ticket, output_slot, raw_result, owned_result, device, children) = {
    let mut node = node.borrow_mut();
    (
      node.ticket,
      node.output_slot,
      node.raw_result,
      node.owned_result.take(),
      node.device.take(),
      node.children.clone()
    )
  };
  if let (Some(raw_result), Some(owned_result)) = (raw_result, owned_result) {
    candidates.push((
      SelectionKey {
        output_slot,
        raw_result,
        path: path.clone(),
        queue_lineage: queue_lineage(&device)
      },
      owned_result,
      ticket,
      device
    ));
  }
  for (index, child) in children.iter().enumerate() {
    path.push(index);
    collect_candidates(child, path, candidates);
    path.pop();
  }
}

fn select_handoffs(root: Rc<RefCell<CreationNode>>) -> Vec<PendingHandoff> {
  let mut candidates = Vec::new();
  collect_candidates(&root, &mut Vec::new(), &mut candidates);
  let keys = candidates
    .iter()
    .map(|candidate| candidate.0.clone())
    .collect::<Vec<_>>();
  #[cfg(feature = "dx12")]
  {
    if has_conflicting_queue_lineage(&keys) {
      error!("rejecting creation tree: same DX12 device observed with conflicting queues");
      return Vec::new();
    }
  }
  let selected = select_candidate_indices(&keys);
  if selected.len() > 1 {
    debug!(
      "retaining {} independent DX11 creation observations for strict target ambiguity",
      selected.len()
    );
  }
  candidates
    .into_iter()
    .enumerate()
    .filter_map(|(index, (_, swapchain, creation_ticket, device))| {
      selected.contains(&index).then_some(PendingHandoff {
        swapchain,
        creation_ticket,
        device
      })
    })
    .collect()
}

/// Drain only after the original creation call has returned.  The TLS guard
/// prevents hook installation from recursively draining its own queue.
pub(super) unsafe fn drain_creation_handoffs() {
  if CREATION_STACK.with(|stack| !stack.borrow().is_empty()) {
    return;
  }
  let already_draining = DRAINING_HANDOFFS.with(|draining| draining.replace(true));
  if already_draining {
    return;
  }
  struct DrainGuard;
  impl Drop for DrainGuard {
    fn drop(&mut self) {
      DRAINING_HANDOFFS.with(|draining| draining.set(false));
    }
  }
  let _drain_guard = DrainGuard;
  loop {
    let handoff = PENDING_HANDOFFS.with(|pending| pending.borrow_mut().pop());
    let Some(handoff) = handoff else { break };
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
      swapchain_hooks::on_owned_swapchain_created(handoff.swapchain, handoff.creation_ticket, handoff.device)
    }));
    match result {
      Ok(Ok(())) => {}
      Ok(Err(detail)) => error!("deferred DX11 swapchain handoff failed: {detail}"),
      Err(_) => {
        error!("panic while installing a deferred DX11 swapchain handoff; installation outcome is partial/unknown")
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::{CreationGuard, SelectionKey, select_candidate_indices};
  use std::{
    ffi::c_void,
    ptr,
    sync::atomic::{AtomicBool, AtomicU32, Ordering}
  };
  use windows_core::{GUID, HRESULT};

  static ADDREF_SAW_ACTIVE_OUTER: AtomicBool = AtomicBool::new(false);
  static ADDREF_DRAIN_LEFT_OUTER_ACTIVE: AtomicBool = AtomicBool::new(false);

  #[repr(C)]
  struct FakeSwapchain {
    vtable: *const *const c_void,
    refs: AtomicU32
  }

  unsafe extern "system" fn fake_query_interface(
    _this: *mut c_void,
    _riid: *const GUID,
    _object: *mut *mut c_void
  ) -> HRESULT {
    HRESULT(0x8000_4002u32 as i32)
  }

  unsafe extern "system" fn fake_add_ref(this: *mut c_void) -> u32 {
    let active_before = super::CREATION_STACK.with(|stack| !stack.borrow().is_empty());
    let nested = CreationGuard::enter(ptr::null_mut());
    unsafe { nested.complete(HRESULT(-1)) };
    unsafe { super::drain_creation_handoffs() };
    let active_after = super::CREATION_STACK.with(|stack| !stack.borrow().is_empty());
    ADDREF_SAW_ACTIVE_OUTER.store(active_before, Ordering::Relaxed);
    ADDREF_DRAIN_LEFT_OUTER_ACTIVE.store(active_after, Ordering::Relaxed);
    unsafe { (*(this as *const FakeSwapchain)).refs.fetch_add(1, Ordering::Relaxed) + 1 }
  }

  unsafe extern "system" fn fake_release(this: *mut c_void) -> u32 {
    unsafe { (*(this as *const FakeSwapchain)).refs.fetch_sub(1, Ordering::Relaxed) - 1 }
  }

  fn clear_pending_handoffs_for_test() {
    let pending = super::PENDING_HANDOFFS.with(|pending| std::mem::take(&mut *pending.borrow_mut()));
    drop(pending);
  }

  fn key(slot: usize, raw: usize, path: &[usize]) -> SelectionKey {
    SelectionKey {
      output_slot: slot,
      raw_result: raw,
      path: path.to_vec(),
      queue_lineage: None
    }
  }

  #[cfg(feature = "dx12")]
  #[test]
  fn same_device_with_distinct_queue_observations_is_rejected() {
    let mut first = key(1, 10, &[]);
    first.queue_lineage = Some((0xD, 0xA));
    let mut second = key(1, 10, &[0]);
    second.queue_lineage = Some((0xD, 0xB));
    assert!(super::has_conflicting_queue_lineage(&[first, second]));
  }

  #[test]
  fn outer_success_supersedes_single_nested_writer_chain() {
    let keys = vec![key(1, 10, &[]), key(1, 11, &[0]), key(1, 12, &[0, 0])];
    assert_eq!(select_candidate_indices(&keys), vec![0]);
  }

  #[test]
  fn incomparable_same_slot_writers_are_retained_for_ambiguity() {
    let keys = vec![key(1, 10, &[0]), key(1, 11, &[1])];
    assert_eq!(select_candidate_indices(&keys), vec![0, 1]);
  }

  #[test]
  fn identical_raw_pointer_across_slots_is_deduplicated() {
    let keys = vec![key(1, 10, &[]), key(2, 10, &[0])];
    assert_eq!(select_candidate_indices(&keys), vec![0]);
  }

  #[test]
  fn independent_slots_and_results_are_all_retained_for_registry_ambiguity() {
    let keys = vec![key(1, 10, &[]), key(2, 11, &[0]), key(3, 12, &[1])];
    assert_eq!(select_candidate_indices(&keys), vec![0, 1, 2]);
  }

  #[test]
  fn duplicate_raw_results_fold_to_one_target() {
    let keys = vec![key(1, 10, &[0]), key(1, 10, &[1])];
    assert_eq!(select_candidate_indices(&keys), vec![0]);
  }

  #[test]
  fn failed_outer_is_not_a_candidate_for_successful_child() {
    let keys = vec![key(1, 10, &[0])];
    assert_eq!(select_candidate_indices(&keys), vec![0]);
  }

  #[test]
  fn existing_target_and_new_independent_results_are_not_hidden() {
    let keys = vec![key(1, 0xE, &[]), key(1, 0xA, &[0]), key(1, 0xB, &[1])];
    assert_eq!(select_candidate_indices(&keys), vec![0, 1, 2]);
  }

  #[test]
  fn duplicate_dedup_happens_after_incomparability_veto_in_every_order() {
    let permutations = [
      vec![key(1, 10, &[]), key(1, 11, &[0]), key(1, 10, &[1])],
      vec![key(1, 10, &[1]), key(1, 10, &[]), key(1, 11, &[0])],
      vec![key(1, 11, &[0]), key(1, 10, &[1]), key(1, 10, &[])]
    ];
    for keys in permutations {
      let mut retained = select_candidate_indices(&keys)
        .into_iter()
        .map(|index| keys[index].raw_result)
        .collect::<Vec<_>>();
      retained.sort_unstable();
      assert_eq!(retained, vec![10, 11]);
    }
  }

  #[test]
  fn abort_clears_tls_and_allows_the_next_creation() {
    drop(CreationGuard::enter(ptr::null_mut()));
    let next = CreationGuard::enter(ptr::null_mut());
    unsafe { next.complete(HRESULT(-1)) };
    let final_guard = CreationGuard::enter(ptr::null_mut());
    unsafe { final_guard.complete(HRESULT(-1)) };
  }

  #[test]
  fn nested_failed_calls_unwind_without_capturing_or_dereferencing_outputs() {
    let outer = CreationGuard::enter(ptr::null_mut());
    let inner = CreationGuard::enter(ptr::null_mut());
    unsafe { inner.complete(HRESULT(-1)) };
    unsafe { outer.complete(HRESULT(-1)) };
    let following = CreationGuard::enter(ptr::null_mut());
    unsafe { following.complete(HRESULT(-1)) };
  }

  #[test]
  fn addref_reentry_keeps_outer_stack_active_until_acquisition_finishes() {
    ADDREF_SAW_ACTIVE_OUTER.store(false, Ordering::Relaxed);
    ADDREF_DRAIN_LEFT_OUTER_ACTIVE.store(false, Ordering::Relaxed);
    let vtable = Box::new([
      fake_query_interface as *const c_void,
      fake_add_ref as *const c_void,
      fake_release as *const c_void
    ]);
    let fake = Box::into_raw(Box::new(FakeSwapchain {
      vtable: vtable.as_ptr(),
      refs: AtomicU32::new(0)
    }));
    let mut output: *mut windows::Win32::Graphics::Dxgi::IDXGISwapChain = fake.cast();
    let outer = CreationGuard::enter((&mut output as *mut *mut windows::Win32::Graphics::Dxgi::IDXGISwapChain).cast());
    unsafe { outer.complete(HRESULT(0)) };

    assert!(ADDREF_SAW_ACTIVE_OUTER.load(Ordering::Relaxed));
    assert!(ADDREF_DRAIN_LEFT_OUTER_ACTIVE.load(Ordering::Relaxed));
    assert!(super::CREATION_STACK.with(|stack| stack.borrow().is_empty()));
    clear_pending_handoffs_for_test();
    assert_eq!(unsafe { (*fake).refs.load(Ordering::Relaxed) }, 0);
    unsafe { drop(Box::from_raw(fake)) };
  }
}
