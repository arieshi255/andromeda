//! Generated raw hook association for the unadmitted candidate binding.
#![allow(non_camel_case_types, non_upper_case_globals, dead_code)]

pub type Binding_bbac454dc957Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::misc::RaptureLogModule,
  u16,
  *mut core::ffi::c_void,
  *mut core::ffi::c_void,
  u32,
  u8
) -> u32;

unsafe impl andromeda_native::support::HookBinding for super::metadata::Binding_bbac454dc957 {
  type Function = Binding_bbac454dc957Fn;
}

pub const Binding_bbac454dc957_SOURCE_ID: &str = "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureLogModule.PrintMessage(FFXIVClientStructs.FFXIV.Client.UI.Misc.LogInfo,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,System.Int32,System.Boolean)~System.UInt32";
pub const Binding_bbac454dc957_SPEC_MARKER: &str = "Binding_bbac454dc957";

pub const CANDIDATE_HOOK_BINDING_COUNT: usize = 1;
pub const CANDIDATE_STATIC_DATA_COUNT: usize = 0;
