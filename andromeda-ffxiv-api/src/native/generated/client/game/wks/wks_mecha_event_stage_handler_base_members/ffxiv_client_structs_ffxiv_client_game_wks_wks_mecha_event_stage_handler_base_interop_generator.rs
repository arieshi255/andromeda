// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct WKSMechaEventStageHandlerBaseVirtualTable {
  pub __pad_0: [u8; 32],
  #[doc = "source-name: GetStageIndex"]
  pub get_stage_index: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSMechaEventStageHandlerBaseVirtualTable {
  pub const GET_STAGE_INDEX_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSMechaEventStageHandlerBase))->int";
  pub const GET_STAGE_INDEX_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
