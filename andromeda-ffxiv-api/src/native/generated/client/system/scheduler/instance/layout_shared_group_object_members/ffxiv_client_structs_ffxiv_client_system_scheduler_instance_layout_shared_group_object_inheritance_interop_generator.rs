// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LayoutSharedGroupObjectVirtualTable {
  pub __pad_0: [u8; 376],
  #[doc = "source-name: GetLayoutInstance1"]
  pub get_layout_instance1: u64,
  #[doc = "source-name: GetLayoutInstance2"]
  pub get_layout_instance2: u64,
  #[doc = "source-name: GetParentInstance1"]
  pub get_parent_instance1: u64,
  #[doc = "source-name: GetParentInstance2"]
  pub get_parent_instance2: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutSharedGroupObjectVirtualTable {
  pub const GET_LAYOUT_INSTANCE1_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Scheduler.Instance.LayoutSharedGroupObject))->pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance)";
  pub const GET_LAYOUT_INSTANCE1_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_LAYOUT_INSTANCE2_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Scheduler.Instance.LayoutSharedGroupObject))->pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance)";
  pub const GET_LAYOUT_INSTANCE2_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_PARENT_INSTANCE1_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Scheduler.Instance.LayoutSharedGroupObject))->pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group.SharedGroupLayoutInstance)";
  pub const GET_PARENT_INSTANCE1_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_PARENT_INSTANCE2_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Scheduler.Instance.LayoutSharedGroupObject))->pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group.SharedGroupLayoutInstance)";
  pub const GET_PARENT_INSTANCE2_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
