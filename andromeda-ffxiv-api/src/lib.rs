//! Canonical generated Rust declarations for the pinned FFXIV client surface.
//!
//! The native namespace is the public API foundation.  Game-specific plugin
//! wire tables are intentionally not declared here; native execution is gated
//! by the adapter-owned [`native::support::NativeExecutionContext`].

pub use andromeda_abi::{ABI_MINOR, AnHeader, AnStatus};

pub mod c_api;
pub mod native;
