// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkClippingMaskNodeVirtualTable {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: Destroy"]
  pub destroy: u64,
  #[doc = "source-name: UpdateFromTimeline"]
  pub update_from_timeline: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkClippingMaskNodeVirtualTable {
  pub const DESTROY_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkClippingMaskNode),None:bool)->void";
  pub const DESTROY_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_FROM_TIMELINE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkClippingMaskNode))->void";
  pub const UPDATE_FROM_TIMELINE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
