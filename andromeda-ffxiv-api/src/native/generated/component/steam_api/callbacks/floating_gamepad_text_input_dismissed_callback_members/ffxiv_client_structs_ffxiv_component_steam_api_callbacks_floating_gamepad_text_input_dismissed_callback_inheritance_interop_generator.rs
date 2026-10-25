// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct FloatingGamepadTextInputDismissedCallbackVirtualTable {
  #[doc = "source-name: RunExtended"]
  pub run_extended: u64,
  #[doc = "source-name: Run"]
  pub run: u64,
  #[doc = "source-name: GetSize"]
  pub get_size: u64,
  #[doc = "source-name: Dtor"]
  pub dtor: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FloatingGamepadTextInputDismissedCallbackVirtualTable {
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.SteamApi.Callbacks.FloatingGamepadTextInputDismissedCallback),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Component.SteamApi.SteamCallbackBase)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_SIZE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.SteamApi.Callbacks.FloatingGamepadTextInputDismissedCallback))->nint";
  pub const GET_SIZE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RUN_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.SteamApi.Callbacks.FloatingGamepadTextInputDismissedCallback),None:pointer(void))->void";
  pub const RUN_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RUN_EXTENDED_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.SteamApi.Callbacks.FloatingGamepadTextInputDismissedCallback),None:pointer(void),None:bool,None:long)->void";
  pub const RUN_EXTENDED_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
