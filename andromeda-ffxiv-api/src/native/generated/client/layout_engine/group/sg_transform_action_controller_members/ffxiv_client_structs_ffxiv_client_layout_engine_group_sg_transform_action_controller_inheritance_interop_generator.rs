// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SGTransformActionControllerVirtualTable {
  pub __pad_0: [u8; 88],
  #[doc = "source-name: Tick"]
  pub tick: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGTransformActionControllerVirtualTable {
  pub const TICK_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group.SGTransformActionController),None:float)->void";
  pub const TICK_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
