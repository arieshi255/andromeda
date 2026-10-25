//! Game-independent native binding contracts and execution lifetime guards.
//!
//! This crate intentionally has no game, ABI-wire, operating-system, loader,
//! rendering, or hook-backend dependency. Concrete providers supply memory,
//! profile selection, and admission ownership through [`support::NativeProvider`].

pub mod identity;
pub mod lifecycle;
pub mod support;

pub use identity::{
  GameId, GameIdError, GenericBuildFingerprint, GenericBuildProfile, ProfileSelectionError, TargetIdentity,
  select_profile
};
pub use lifecycle::{HookLifecycle, TeardownResult};
pub use support::*;

#[cfg(test)]
mod lifecycle_tests;
