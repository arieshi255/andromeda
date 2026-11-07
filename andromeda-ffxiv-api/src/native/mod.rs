//! Partial full-surface native layouts and explicit unsafe operations from the pinned
//! FFXIVClientStructs source.
//!
//! The generated namespace families expose a broad, partial binding surface; source, generated-
//! native, helper, and proof gaps remain tracked for Phase 3. These are not Rust views into game
//! memory: callers must copy bytes into owned storage before decoding them and must never turn an
//! address into a Rust reference. Native addresses are represented by [`NativeAddress`] (`u64`) so
//! the pinned little-endian Win64 address representation stays explicit. Native execution is
//! supported only on Windows x86-64; copied layouts are checked on 64-bit little-endian hosts.

pub type NativeAddress = u64;

pub mod operations;
/// Independently recovered 2016.07.05 layouts and typed wrappers.
/// Executable authorization belongs to the adapter's exact-build selection.
#[rustfmt::skip]
pub mod recovered33;
// Inherent readable methods on the existing family types. Legacy suffixed
// wrappers remain available for source compatibility and stable metadata IDs.
mod readable;

/// Pinned upstream source repository.
pub const SOURCE_REPOSITORY: &str = "aers/FFXIVClientStructs";
/// Pinned upstream commit used for the declarations in this module.
pub const SOURCE_COMMIT: &str = "cbc865fb8a24b434db4437daa565e024e4285f7b";
/// FFXIV data build recorded by the pinned upstream `ida/data.yml`.
pub const SOURCE_BUILD: &str = "2026.10.16.0000.0000";
/// Upstream assembly version metadata; this is not a game-patch label.
pub const SOURCE_ASSEMBLY_VERSION: &str = "7.57.0.$(GitCommits)";

pub mod addon_initialization;
#[path = "generated/application/mod.rs"]
pub mod application;
pub mod binding_metadata;
pub mod bindings;
/// Distinct, generated `RaptureLogModule.PrintMessage` candidate surface.
///
/// This is intentionally not part of the frozen profile or canonical binding
/// catalog.  It remains candidate-unadmitted until a separate profile review.
pub mod chat_candidate;
#[path = "generated/client/mod.rs"]
pub mod client;
#[path = "generated/common/mod.rs"]
pub mod common;
#[path = "generated/component/mod.rs"]
pub mod component;
pub mod event_bindings;
#[path = "generated/havok/mod.rs"]
pub mod havok;
#[path = "generated/interop/mod.rs"]
pub mod interop;
pub mod lifecycle_bindings;
/// Source-derived presence candidate metadata. This additive module is not
/// registered in the frozen profile or binding catalog.
pub mod presence_metadata;
#[path = "generated/shader/mod.rs"]
pub mod shader;
#[path = "generated/sqex/mod.rs"]
pub mod sqex;
pub mod std;
pub mod support;

pub mod hook_bindings;

#[cfg(test)]
#[allow(non_snake_case)]
#[path = "generated/layout_assertions.rs"]
mod layout_assertions;

#[cfg(test)]
mod tests;
