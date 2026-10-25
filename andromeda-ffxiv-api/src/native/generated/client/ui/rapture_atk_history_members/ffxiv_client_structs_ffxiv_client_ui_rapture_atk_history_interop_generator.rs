// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RaptureAtkHistoryVirtualTable {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: Previous"]
  pub previous: u64,
  #[doc = "source-name: Next"]
  pub next: u64,
  #[doc = "source-name: Reset"]
  pub reset: u64,
  #[doc = "source-name: GetCurrent"]
  pub get_current: u64,
  #[doc = "source-name: GetCurrent2"]
  pub get_current2: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkHistoryVirtualTable {
  pub const GET_CURRENT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkHistory))->pointer(global::FFXIVClientStructs.FFXIV.Client.System.String.Utf8String)";
  pub const GET_CURRENT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_CURRENT2_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkHistory))->pointer(global::FFXIVClientStructs.FFXIV.Client.System.String.Utf8String)";
  pub const GET_CURRENT2_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const NEXT_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkHistory))->bool";
  pub const NEXT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const PREVIOUS_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkHistory))->bool";
  pub const PREVIOUS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RESET_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkHistory))->void";
  pub const RESET_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
