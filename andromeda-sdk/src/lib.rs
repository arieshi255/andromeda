//! Ergonomic Rust wrappers over the canonical Andromeda C ABI.
//!
//! The SDK owns no host resources and defines no second ABI. References,
//! lifetimes, `NonZeroU64`, and closures are local Rust conveniences; every
//! call crossing a DLL boundary is made through `andromeda-abi` declarations.

pub(crate) use andromeda_abi as abi;

mod host;
mod interface;
mod memory;
mod plugin;
mod runtime;
mod scan;
mod status;
mod ui;

pub use host::Host;
pub use interface::Interface;
pub use memory::{Memory, MemoryError, MemoryRegion};
pub use plugin::{Plugin, entry};
pub use runtime::Runtime;
pub use scan::{Module, Scan, ScanError};
pub use status::{Result, Status};
pub use ui::{Id, UiFrame, UiScope, UiTable, WindowOptions};

pub use abi::{AnHeader, AnPluginFrameFn, AnPluginStartFn, AnPluginStopFn, AnStatus};

#[cfg(test)]
mod tests;
