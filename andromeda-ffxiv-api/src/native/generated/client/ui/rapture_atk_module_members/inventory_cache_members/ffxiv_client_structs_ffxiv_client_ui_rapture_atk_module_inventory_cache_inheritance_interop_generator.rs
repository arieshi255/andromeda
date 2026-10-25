// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct InventoryCacheVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: Clear"]
  pub clear: u64,
  #[doc = "source-name: SetFromInventoryItem"]
  pub set_from_inventory_item: u64,
  #[doc = "source-name: Update"]
  pub update: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryCacheVirtualTable {
  pub const CLEAR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.InventoryCache))->void";
  pub const CLEAR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.InventoryCache),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.ItemCache)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_FROM_INVENTORY_ITEM_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.InventoryCache),None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InventoryItem))->bool";
  pub const SET_FROM_INVENTORY_ITEM_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.InventoryCache),None:uint,None:pointer(void),None:uint,None:pointer(void))->void";
  pub const UPDATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
