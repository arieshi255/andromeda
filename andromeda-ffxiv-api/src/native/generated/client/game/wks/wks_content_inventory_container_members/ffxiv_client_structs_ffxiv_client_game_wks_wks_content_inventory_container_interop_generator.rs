// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct WKSContentInventoryContainerVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: SetInventoryType"]
  pub set_inventory_type: u64,
  #[doc = "source-name: Clear"]
  pub clear: u64,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: GetSize"]
  pub get_size: u64,
  #[doc = "source-name: GetInventorySlot"]
  pub get_inventory_slot: u64,
  #[doc = "source-name: GetInventoryType"]
  pub get_inventory_type: u64,
  #[doc = "source-name: ClearItems"]
  pub clear_items: u64,
  #[doc = "source-name: SetItem"]
  pub set_item: u64,
  #[doc = "source-name: SetItemEx"]
  pub set_item_ex: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryContainerVirtualTable {
  pub const CLEAR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSContentInventoryContainer))->void";
  pub const CLEAR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const CLEAR_ITEMS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSContentInventoryContainer))->void";
  pub const CLEAR_ITEMS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSContentInventoryContainer),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InventoryContainer)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_INVENTORY_SLOT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSContentInventoryContainer),None:int)->pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InventoryItem)";
  pub const GET_INVENTORY_SLOT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_INVENTORY_TYPE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSContentInventoryContainer))->global::FFXIVClientStructs.FFXIV.Client.Game.InventoryType";
  pub const GET_INVENTORY_TYPE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_SIZE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSContentInventoryContainer))->int";
  pub const GET_SIZE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_INVENTORY_TYPE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSContentInventoryContainer),None:global::FFXIVClientStructs.FFXIV.Client.Game.InventoryType)->void";
  pub const SET_INVENTORY_TYPE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_ITEM_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSContentInventoryContainer),None:global::FFXIVClientStructs.FFXIV.Client.Game.InventoryType,None:short,None:uint,None:ushort)->void";
  pub const SET_ITEM_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_ITEM_EX_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSContentInventoryContainer),None:global::FFXIVClientStructs.FFXIV.Client.Game.InventoryType,None:short,None:uint,None:ushort,None:global::FFXIVClientStructs.FFXIV.Client.Game.InventoryItem.ItemFlags,None:ushort)->void";
  pub const SET_ITEM_EX_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
