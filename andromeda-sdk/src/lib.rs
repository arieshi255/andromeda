//! Ergonomic Rust wrappers over the canonical Andromeda C ABI.
//!
//! The SDK owns no host resources and defines no second ABI. References,
//! lifetimes, `NonZeroU64`, and closures are local Rust conveniences; every
//! call crossing a DLL boundary is made through `andromeda-abi` declarations.
//!
//! Plugin code should treat the SDK as a typed view over a negotiated native
//! session. The stable contract is `andromeda-abi/include/andromeda.h`;
//! `docs/plugin-developer.md` covers the
//! deployment and lifecycle rules that cannot be expressed by Rust types.
//!
//! `Host` publishes common interfaces and may optionally publish the generic,
//! game-neutral [`Commands`] interface as `game.commands`. A missing command
//! interface is a normal capability result, not evidence that a particular
//! game command API is available. Game-specific parsing and adapters remain
//! outside this SDK.
//!
//! Plugin lifecycle callbacks are serialized by the host but may move between
//! render callback threads over the plugin lifetime. The safe [`Plugin`] trait
//! deliberately does not assert `Send` or `Sync` for persistent plugin state;
//! implementing it does not establish portability, and the SDK does not
//! verify exclusive access, synchronization, happens-before, or reentrancy.
//! It is not permission to share an `Rc` with owner-thread TLS or other
//! thread-affine state. Borrowed callback-local [`Host`] and [`UiFrame`] values
//! remain scoped and are neither `Send` nor `Sync`. Worker and native command
//! callbacks retain their existing service-specific concurrency contracts and
//! must not violate exclusive plugin-state access. The SDK provides no safe
//! cross-thread runner; such invocation occurs only through the unsafe FFI
//! boundary.
//!
//! # Static command callback
//!
//! A command callback is invoked synchronously on the native caller's thread.
//! Register a function or a `static` function value, not a closure capturing
//! `&mut self`. The callback must do only thread-safe, non-UI work (for
//! example, update an atomic or enqueue owned data for a later frame).
//!
//! ```no_run
//! use andromeda_sdk::{CommandInvocation, Host, Plugin, Result, UiFrame};
//!
//! fn sample_command(invocation: CommandInvocation<'_>) -> Result<()> {
//!   // These are borrowed only until this function returns.
//!   let _token = invocation.token();
//!   let _arguments = invocation.arguments();
//!   Ok(())
//! }
//!
//! static SAMPLE_COMMAND: fn(CommandInvocation<'_>) -> Result<()> = sample_command;
//!
//! #[derive(Default)]
//! struct SamplePlugin;
//!
//! impl Plugin for SamplePlugin {
//!   fn start(&mut self, host: &Host<'_>) -> Result<()> {
//!     let commands = host.commands()?;
//!     let handle = commands.register_static("sample", &SAMPLE_COMMAND)?;
//!     // `CommandHandle` is an identity, not an owning guard. Coordinate its
//!     // explicit unregister -> quiescence -> release lifecycle when retiring
//!     // the registration; dropping `handle` alone does not unregister it.
//!     let _ = handle;
//!     Ok(())
//!   }
//!
//!   fn frame(&mut self, _ui: &mut UiFrame<'_>) -> Result<()> {
//!     Ok(())
//!   }
//! }
//! ```

pub(crate) use andromeda_abi as abi;

mod commands;
mod host;
mod interface;
mod memory;
mod plugin;
mod runtime;
mod scan;
mod status;
mod ui;
mod ui_actions;

pub use commands::{CommandHandle, CommandInvocation, CommandState, Commands};
pub use host::Host;
pub use interface::Interface;
pub use memory::{Memory, MemoryError, MemoryRegion};
pub use plugin::{Plugin, entry};
pub use runtime::Runtime;
pub use scan::{Module, Scan, ScanError};
pub use status::{Result, Status};
pub use ui::{Id, UiFrame, UiScope, UiTable, WindowOptions};
pub use ui_actions::UiActions;

pub use abi::commands::{AnCommandCallback, AnCommandInvocationV1, AnCommandSubscription};
pub use abi::ui_actions::{AnUiActionFn, AnUiActionsRegisterFn, AnUiActionsV1};
pub use abi::{AnHeader, AnPluginFrameFn, AnPluginStartFn, AnPluginStopFn, AnStatus};

#[cfg(test)]
mod tests;
