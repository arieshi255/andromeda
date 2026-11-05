//! Rust-only neutral handoff: no game payload, native pointers or DLL ABI.
use andromeda_abi::AnStatus;
use std::{rc::Rc, sync::Arc};

use std::sync::OnceLock;

pub type CallbackScopeHook = fn(u64, bool);
static CALLBACK_SCOPE_HOOK: OnceLock<CallbackScopeHook> = OnceLock::new();
static COMMAND_SCOPE_HOOK: OnceLock<CallbackScopeHook> = OnceLock::new();

pub fn install_callback_scope_hook(hook: CallbackScopeHook) -> bool {
  CALLBACK_SCOPE_HOOK.set(hook).is_ok()
}

pub fn install_command_scope_hook(hook: CallbackScopeHook) -> bool {
  COMMAND_SCOPE_HOOK.set(hook).is_ok()
}

pub fn callback_scope(session: u64, entering: bool) {
  if let Some(hook) = CALLBACK_SCOPE_HOOK.get() {
    hook(session, entering);
  }
}

pub struct CallbackScopeGuard {
  hook: Option<CallbackScopeHook>,
  session: u64,
  _not_send: Rc<()>
}

pub fn callback_scope_guard(session: u64) -> CallbackScopeGuard {
  let hook = CALLBACK_SCOPE_HOOK.get().copied();
  if let Some(hook) = hook {
    hook(session, true);
  }
  CallbackScopeGuard {
    hook,
    session,
    _not_send: Rc::new(())
  }
}

impl Drop for CallbackScopeGuard {
  fn drop(&mut self) {
    if let Some(hook) = self.hook {
      hook(self.session, false);
    }
  }
}

pub fn command_callback_scope_guard(session: u64) -> CallbackScopeGuard {
  let hook = COMMAND_SCOPE_HOOK.get().copied();
  if let Some(hook) = hook {
    hook(session, true);
  }
  CallbackScopeGuard {
    hook,
    session,
    _not_send: Rc::new(())
  }
}

#[derive(Clone, Copy, Debug)]
pub struct AdapterEventOutcome {
  pub session_generation: u64,
  pub slot: u32,
  pub generation: u32,
  pub sequence: u64,
  pub status: AnStatus
}
pub trait AdapterEventPass {
  fn step(&mut self) -> Result<Option<AdapterEventOutcome>, AnStatus>;
}
pub trait AdapterEventDrain: Send + Sync {
  fn bind_session(&self, id: u64, context: usize) -> Result<(), AnStatus>;
  fn activate_session(&self, id: u64) -> AnStatus;
  fn close_session(&self, id: u64);
  /// Called only after close_session. False defers stop to a later render pass;
  /// the host must never wait synchronously for a native callback to return.
  fn session_quiescent(&self, _id: u64) -> bool {
    true
  }
  /// Sticky callback failure, observed by the host without calling plugin code.
  fn session_failure(&self, _id: u64) -> Option<AnStatus> {
    None
  }
  /// Rebind one already-bound session to the replacement serialized owner.
  /// Implementations must preserve registrations, cursors, and admission
  /// state; this is not an activation or resurrection operation.
  fn rebind_session(
    &self,
    _id: u64,
    _previous: std::thread::ThreadId,
    _replacement: std::thread::ThreadId
  ) -> AnStatus {
    // A render-owner migration must not silently claim support for an
    // owner-affine service. Implementations with no affinity can opt in
    // explicitly; every other implementation must provide its own routing.
    andromeda_abi::AN_STATUS_UNSUPPORTED
  }
  fn begin_pass(&self) -> Result<Box<dyn AdapterEventPass + '_>, AnStatus> {
    Ok(Box::new(NoRenderEvents))
  }
}
struct NoRenderEvents;
impl AdapterEventPass for NoRenderEvents {
  fn step(&mut self) -> Result<Option<AdapterEventOutcome>, AnStatus> {
    Ok(None)
  }
}
pub type SharedEventDrain = Arc<dyn AdapterEventDrain>;
