//! Compatibility-independent generic native support.

pub mod admission;
pub mod binding;
pub mod call;
pub mod context;
pub mod error;
pub mod signature;

pub use admission::{Admission, AdmissionError, AdmissionGuard};
pub use binding::{
  AbiContract, Binding, BindingEntry, BindingError, BindingId, BindingKind, BindingProfile, BindingRoute, BindingSpec,
  CallbackContract, CallingConvention, DirectRoute, FieldContract, FieldKind, HiddenReturn, HookBinding,
  LayoutContract, ReceiverPlacement, StaticIndirection, StaticRoute, ValueCarrier, VirtualRoute
};
pub use call::{
  CallError, Callback1, CallbackCaller1, Direct0, Direct1, Direct2, Direct3, Direct6, Member2, Virtual1, Virtual2
};
pub use context::{
  Address, HookInstallIdentity, ModuleIdentity, NativeExecutionContext, NativeProvider, PreparedCall, PreparedData,
  PreparedHook, TargetDomain, ValidatedDataAddress, ValidatedTarget
};
pub use error::{ContextError, ProviderError, RelativeError};
pub use signature::{RelativeFollow, Signature, follow_relative};

pub use crate::identity::{GameId, GameIdError};

#[cfg(test)]
#[path = "admission_tests.rs"]
mod admission_tests;
#[cfg(test)]
#[path = "binding_tests.rs"]
mod binding_tests;
#[cfg(test)]
#[path = "hook_target_tests.rs"]
mod hook_target_tests;
#[cfg(test)]
#[path = "nullable_static_tests.rs"]
mod nullable_static_tests;
