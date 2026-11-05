//! Generic, session-owned lifecycle publication and subscription core.
//!
//! This module owns no loader, UI, game, or plugin-specific policy.  It is a
//! bounded bridge for the frozen `andromeda-abi` lifecycle table.  The opaque
//! session value is resolved through the resident owner map; it is never
//! dereferenced as a caller-provided Rust pointer.

mod subscriptions;

pub use subscriptions::{
  CallbackScopeHook, LifecycleDispatchOutcome, LifecycleDispatchPass, LifecycleDispatchReport, LifecycleError,
  LifecycleRuntime, LifecycleSession, LifecycleTableBridge, install_callback_scope_hook
};

#[cfg(test)]
mod tests;
