// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LinkedInventoryItemVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: Copy"]
  pub copy: u64,
  #[doc = "source-name: EqualTo"]
  pub equal_to: u64,
  #[doc = "source-name: IsEmpty"]
  pub is_empty: u64,
  #[doc = "source-name: Clear"]
  pub clear: u64,
  #[doc = "source-name: GetBaseItemId"]
  pub get_base_item_id: u64,
  #[doc = "source-name: GetItemId"]
  pub get_item_id: u64,
  #[doc = "source-name: SetItemId"]
  pub set_item_id: u64,
  #[doc = "source-name: GetInventoryType"]
  pub get_inventory_type: u64,
  #[doc = "source-name: SetInventoryType"]
  pub set_inventory_type: u64,
  #[doc = "source-name: GetSlot"]
  pub get_slot: u64,
  #[doc = "source-name: SetSlot"]
  pub set_slot: u64,
  #[doc = "source-name: GetQuantity"]
  pub get_quantity: u64,
  #[doc = "source-name: SetQuantity"]
  pub set_quantity: u64,
  #[doc = "source-name: GetSpiritbondOrCollectability"]
  pub get_spiritbond_or_collectability: u64,
  #[doc = "source-name: SetSpiritbondOrCollectability"]
  pub set_spiritbond_or_collectability: u64,
  #[doc = "source-name: GetFlags"]
  pub get_flags: u64,
  #[doc = "source-name: SetFlags"]
  pub set_flags: u64,
  #[doc = "source-name: IsHighQuality"]
  pub is_high_quality: u64,
  #[doc = "source-name: SetIsHighQuality"]
  pub set_is_high_quality: u64,
  pub __pad_0: [u8; 16],
  #[doc = "source-name: IsCollectable"]
  pub is_collectable: u64,
  #[doc = "source-name: GetCollectability"]
  pub get_collectability: u64,
  #[doc = "source-name: SetCollectability"]
  pub set_collectability: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkedInventoryItemVirtualTable {
  pub const CLEAR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentChatLog.LinkedInventoryItem))->void";
  pub const CLEAR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const COPY_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentChatLog.LinkedInventoryItem),None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InventoryItem))->void";
  pub const COPY_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentChatLog.LinkedInventoryItem),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InventoryItem)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const EQUAL_TO_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentChatLog.LinkedInventoryItem),None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InventoryItem))->bool";
  pub const EQUAL_TO_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_BASE_ITEM_ID_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentChatLog.LinkedInventoryItem))->uint";
  pub const GET_BASE_ITEM_ID_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_COLLECTABILITY_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentChatLog.LinkedInventoryItem))->ushort";
  pub const GET_COLLECTABILITY_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_FLAGS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentChatLog.LinkedInventoryItem))->global::FFXIVClientStructs.FFXIV.Client.Game.InventoryItem.ItemFlags";
  pub const GET_FLAGS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_INVENTORY_TYPE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentChatLog.LinkedInventoryItem))->global::FFXIVClientStructs.FFXIV.Client.Game.InventoryType";
  pub const GET_INVENTORY_TYPE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_ITEM_ID_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentChatLog.LinkedInventoryItem))->uint";
  pub const GET_ITEM_ID_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_QUANTITY_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentChatLog.LinkedInventoryItem))->uint";
  pub const GET_QUANTITY_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_SLOT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentChatLog.LinkedInventoryItem))->ushort";
  pub const GET_SLOT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_SPIRITBOND_OR_COLLECTABILITY_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentChatLog.LinkedInventoryItem))->ushort";
  pub const GET_SPIRITBOND_OR_COLLECTABILITY_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_COLLECTABLE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentChatLog.LinkedInventoryItem))->bool";
  pub const IS_COLLECTABLE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_EMPTY_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentChatLog.LinkedInventoryItem))->bool";
  pub const IS_EMPTY_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_HIGH_QUALITY_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentChatLog.LinkedInventoryItem))->bool";
  pub const IS_HIGH_QUALITY_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_COLLECTABILITY_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentChatLog.LinkedInventoryItem),None:ushort)->void";
  pub const SET_COLLECTABILITY_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_FLAGS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentChatLog.LinkedInventoryItem),None:global::FFXIVClientStructs.FFXIV.Client.Game.InventoryItem.ItemFlags)->void";
  pub const SET_FLAGS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_INVENTORY_TYPE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentChatLog.LinkedInventoryItem),None:global::FFXIVClientStructs.FFXIV.Client.Game.InventoryType)->void";
  pub const SET_INVENTORY_TYPE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_IS_HIGH_QUALITY_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentChatLog.LinkedInventoryItem),None:bool)->void";
  pub const SET_IS_HIGH_QUALITY_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_ITEM_ID_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentChatLog.LinkedInventoryItem),None:uint,None:bool)->void";
  pub const SET_ITEM_ID_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_QUANTITY_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentChatLog.LinkedInventoryItem),None:uint)->void";
  pub const SET_QUANTITY_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_SLOT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentChatLog.LinkedInventoryItem),None:ushort)->void";
  pub const SET_SLOT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_SPIRITBOND_OR_COLLECTABILITY_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentChatLog.LinkedInventoryItem),None:ushort)->void";
  pub const SET_SPIRITBOND_OR_COLLECTABILITY_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
