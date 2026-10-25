// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ContentInventoryContainerVirtualTable {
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
  pub get_inventory_type: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentInventoryContainerVirtualTable {
  pub const CLEAR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.ContentInventoryContainer))->void";
  pub const CLEAR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.ContentInventoryContainer),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InventoryContainer)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_INVENTORY_SLOT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.ContentInventoryContainer),None:int)->pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InventoryItem)";
  pub const GET_INVENTORY_SLOT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_INVENTORY_TYPE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.ContentInventoryContainer))->global::FFXIVClientStructs.FFXIV.Client.Game.InventoryType";
  pub const GET_INVENTORY_TYPE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_SIZE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.ContentInventoryContainer))->int";
  pub const GET_SIZE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_INVENTORY_TYPE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.ContentInventoryContainer),None:global::FFXIVClientStructs.FFXIV.Client.Game.InventoryType)->void";
  pub const SET_INVENTORY_TYPE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
