// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ContainerInterfaceVirtualTable {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: IsSlotValid"]
  pub is_slot_valid: u64,
  #[doc = "source-name: GetSlot"]
  pub get_slot: u64,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: GetValidSlotCount"]
  pub get_valid_slot_count: u64,
  #[doc = "source-name: UpdateValidSlotCount"]
  pub update_valid_slot_count: u64,
  #[doc = "source-name: GetMaxSlotCount"]
  pub get_max_slot_count: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContainerInterfaceVirtualTable {
  pub const GET_MAX_SLOT_COUNT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.CharamakeAvatarSaveDataContainer.ContainerInterface))->uint";
  pub const GET_MAX_SLOT_COUNT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_SLOT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.CharamakeAvatarSaveDataContainer.ContainerInterface),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.Game.CharamakeAvatarSaveDataContainer.SavedAppearanceSlot)";
  pub const GET_SLOT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_VALID_SLOT_COUNT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.CharamakeAvatarSaveDataContainer.ContainerInterface))->uint";
  pub const GET_VALID_SLOT_COUNT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_SLOT_VALID_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.CharamakeAvatarSaveDataContainer.ContainerInterface),None:byte)->bool";
  pub const IS_SLOT_VALID_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_VALID_SLOT_COUNT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.CharamakeAvatarSaveDataContainer.ContainerInterface))->uint";
  pub const UPDATE_VALID_SLOT_COUNT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
