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
  fn begin_pass(&self) -> Result<Box<dyn AdapterEventPass + '_>, AnStatus>;
}
pub type SharedEventDrain = Arc<dyn AdapterEventDrain>;
