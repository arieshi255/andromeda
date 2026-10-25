// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkModuleEventVirtualTable {
  #[doc = "source-name: CallHandler"]
  pub call_handler: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModuleEventVirtualTable {
  pub const CALL_HANDLER_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkModuleEvent),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkValue),None:uint,None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkValue),None:uint)->pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkValue)";
  pub const CALL_HANDLER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
