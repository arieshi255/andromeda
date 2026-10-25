// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct WKSContentInventoryProviderVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: HasInventoryContainer"]
  pub has_inventory_container: u64,
  #[doc = "source-name: IsValidTerritoryType"]
  pub is_valid_territory_type: u64,
  #[doc = "source-name: Setup"]
  pub setup: u64,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: Update"]
  pub update: u64,
  pub __pad_1: [u8; 24],
  #[doc = "source-name: GetInventorySlot"]
  pub get_inventory_slot: u64,
  #[doc = "source-name: GetInventoryContainer"]
  pub get_inventory_container: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryProviderVirtualTable {
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSContentInventoryProvider),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.Game.ContentInventoryProvider)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_INVENTORY_CONTAINER_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSContentInventoryProvider),None:global::FFXIVClientStructs.FFXIV.Client.Game.InventoryType)->pointer(global::FFXIVClientStructs.FFXIV.Client.Game.ContentInventoryContainer)";
  pub const GET_INVENTORY_CONTAINER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_INVENTORY_SLOT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSContentInventoryProvider),None:global::FFXIVClientStructs.FFXIV.Client.Game.InventoryType,None:short)->pointer(global::FFXIVClientStructs.FFXIV.Client.Game.ContentInventoryItem)";
  pub const GET_INVENTORY_SLOT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const HAS_INVENTORY_CONTAINER_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSContentInventoryProvider),None:global::FFXIVClientStructs.FFXIV.Client.Game.InventoryType)->bool";
  pub const HAS_INVENTORY_CONTAINER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_VALID_TERRITORY_TYPE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSContentInventoryProvider),None:ushort)->bool";
  pub const IS_VALID_TERRITORY_TYPE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SETUP_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSContentInventoryProvider))->void";
  pub const SETUP_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSContentInventoryProvider))->void";
  pub const UPDATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
