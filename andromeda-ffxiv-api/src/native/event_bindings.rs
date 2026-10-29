//! Additive event-producer bindings from the same pinned authoritative source.
//! The frozen 2,831-entry namespace, C table and profile are unchanged.

pub mod hooks;
pub mod metadata;
mod methods;
pub mod projections;

pub use hooks::Binding_bd062a609896Fn as FrameworkTickFn;
pub use metadata::{
  Binding_21b1ff199ed6 as AgentByIdBinding, Binding_5798e28e9281 as FrameworkInstanceBinding,
  Binding_bd062a609896 as FrameworkTickBinding
};
