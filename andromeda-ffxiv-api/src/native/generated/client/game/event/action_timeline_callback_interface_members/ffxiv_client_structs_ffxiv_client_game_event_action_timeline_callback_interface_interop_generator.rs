// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ActionTimelineCallbackInterfaceVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: HandleCallback"]
  pub handle_callback: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionTimelineCallbackInterfaceVirtualTable {
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Event.ActionTimelineCallbackInterface),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Event.ActionTimelineCallbackInterface)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const HANDLE_CALLBACK_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Event.ActionTimelineCallbackInterface),None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.Character),None:ushort,None:ulong)->void";
  pub const HANDLE_CALLBACK_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
