// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GatheringPointObjectImplBaseVirtualTable {
  pub __pad_0: [u8; 32],
  #[doc = "source-name: GetGatheringType"]
  pub get_gathering_type: u64,
  pub __pad_1: [u8; 56],
  #[doc = "source-name: GetName"]
  pub get_name: u64,
  pub __tail: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointObjectImplBaseVirtualTable {
  pub const GET_GATHERING_TYPE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Object.GatheringPointObject.GatheringPointObjectImplBase))->global::FFXIVClientStructs.FFXIV.Client.Game.Event.GatheringType";
  pub const GET_GATHERING_TYPE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_NAME_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Object.GatheringPointObject.GatheringPointObjectImplBase))->global::InteropGenerator.Runtime.CStringPointer";
  pub const GET_NAME_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
