//! Rust-only neutral handoff: no game payload, native pointers or DLL ABI.
use andromeda_abi::AnStatus;
use std::sync::Arc;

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
