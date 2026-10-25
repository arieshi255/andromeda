// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TofuDataVirtualTable {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: DeleteAllItems"]
  pub delete_all_items: u64,
  #[doc = "source-name: SwapItems"]
  pub swap_items: u64,
  #[doc = "source-name: GetItemUIIndex"]
  pub get_item_ui_index: u64,
  #[doc = "source-name: IsItemValid"]
  pub is_item_valid: u64,
  #[doc = "source-name: GetItemOrderIndex"]
  pub get_item_order_index: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuDataVirtualTable {
  pub const DELETE_ALL_ITEMS_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.TofuData))->bool";
  pub const DELETE_ALL_ITEMS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_ITEM_ORDER_INDEX_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.TofuData),None:int)->uint";
  pub const GET_ITEM_ORDER_INDEX_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_ITEM_UI_INDEX_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.TofuData),None:int)->uint";
  pub const GET_ITEM_UI_INDEX_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_ITEM_VALID_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.TofuData),None:int)->bool";
  pub const IS_ITEM_VALID_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SWAP_ITEMS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.TofuData),None:int,None:int)->bool";
  pub const SWAP_ITEMS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
