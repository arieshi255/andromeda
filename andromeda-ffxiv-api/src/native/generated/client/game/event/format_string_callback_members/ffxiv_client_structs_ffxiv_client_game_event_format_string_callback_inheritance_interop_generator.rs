// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct FormatStringCallbackVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: HandleCallback"]
  pub handle_callback: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FormatStringCallbackVirtualTable {
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Event.FormatStringCallback),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Event.FormatStringCallbackInterface)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const HANDLE_CALLBACK_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Event.FormatStringCallback),None:bool,None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.String.Utf8String),None:ulong)->void";
  pub const HANDLE_CALLBACK_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
