// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SavedAppearanceManagerVirtualTable {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: IsSlotCreated"]
  pub is_slot_created: u64,
  #[doc = "source-name: GetSlot"]
  pub get_slot: u64,
  pub __pad_1: [u8; 24],
  #[doc = "source-name: GetSlotCount"]
  pub get_slot_count: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SavedAppearanceManagerVirtualTable {
  pub const GET_SLOT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.SavedAppearanceManager),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.Game.SavedAppearanceSlot)";
  pub const GET_SLOT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_SLOT_COUNT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.SavedAppearanceManager))->uint";
  pub const GET_SLOT_COUNT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_SLOT_CREATED_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.SavedAppearanceManager),None:byte)->bool";
  pub const IS_SLOT_CREATED_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
