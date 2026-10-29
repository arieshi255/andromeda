//! Isolated candidate hook associations; not registered in the frozen profile.
#![allow(non_camel_case_types, dead_code)]

pub type Binding_bd062a609896Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::framework::Framework) -> u8;
unsafe impl andromeda_native::support::HookBinding for crate::native::event_bindings::metadata::Binding_bd062a609896 {
  type Function = Binding_bd062a609896Fn;
}
pub const Binding_bd062a609896_SOURCE_ID: &str =
  "M:FFXIVClientStructs.FFXIV.Client.System.Framework.Framework.Tick~System.Boolean";
pub const Binding_bd062a609896_SPEC_MARKER: &str = "Binding_bd062a609896";

pub type Binding_21b1ff199ed6Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::agent::AgentModule, u32) -> *mut core::ffi::c_void;
unsafe impl andromeda_native::support::HookBinding for crate::native::event_bindings::metadata::Binding_21b1ff199ed6 {
  type Function = Binding_21b1ff199ed6Fn;
}
pub const Binding_21b1ff199ed6_SOURCE_ID: &str = "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentModule.GetAgentByInternalId(FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentId)~FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentInterface*";
pub const Binding_21b1ff199ed6_SPEC_MARKER: &str = "Binding_21b1ff199ed6";

pub const CANDIDATE_HOOK_BINDING_COUNT: usize = 2;
pub const CANDIDATE_STATIC_DATA_COUNT: usize = 1;
