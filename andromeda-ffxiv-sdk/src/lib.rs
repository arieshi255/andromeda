//! Compatibility facade for the generated FFXIV native Rust API.
//!
//! The adapter owns verified-build selection and constructs the validated
//! [`NativeExecutionContext`]. This crate intentionally does not expose a
//! plugin-facing C table, provider constructor, or handwritten player model.

pub use andromeda_ffxiv_api::native;
pub use andromeda_ffxiv_api::native::binding_metadata::{FROZEN_BINDING_COUNT, PINNED_PROFILE_ID};
pub use andromeda_ffxiv_api::native::client::game::control::Control;
pub use andromeda_ffxiv_api::native::client::game::object::GameObject;
pub use andromeda_ffxiv_api::native::support::NativeExecutionContext;
pub use andromeda_ffxiv_api::native::{
  NativeAddress, SOURCE_ASSEMBLY_VERSION, SOURCE_BUILD, SOURCE_COMMIT, SOURCE_REPOSITORY
};

/// Schema-independent helpers for safely decoding bounded data returned by
/// native capabilities.
pub mod safety;

#[cfg(test)]
mod tests;
