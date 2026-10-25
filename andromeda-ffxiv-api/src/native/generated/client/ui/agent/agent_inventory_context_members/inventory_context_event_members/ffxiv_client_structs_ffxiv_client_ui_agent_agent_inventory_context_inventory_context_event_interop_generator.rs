// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct InventoryContextEventVirtualTable {
  #[doc = "source-name: HandleCallback"]
  pub handle_callback: u64,
  #[doc = "source-name: HandleClose"]
  pub handle_close: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryContextEventVirtualTable {
  pub const HANDLE_CALLBACK_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentInventoryContext.InventoryContextEvent),None:uint,None:global::FFXIVClientStructs.FFXIV.Client.Game.InventoryType,None:global::FFXIVClientStructs.FFXIV.Client.UI.Agent.InventoryContextFlag,None:ulong)->void";
  pub const HANDLE_CALLBACK_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const HANDLE_CLOSE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentInventoryContext.InventoryContextEvent))->bool";
  pub const HANDLE_CLOSE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
