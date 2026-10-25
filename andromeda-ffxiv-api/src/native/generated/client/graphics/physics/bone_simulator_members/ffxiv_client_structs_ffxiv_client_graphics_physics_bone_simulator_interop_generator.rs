// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct BoneSimulatorVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: ClearSkeleton"]
  pub clear_skeleton: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BoneSimulatorVirtualTable {
  pub const CLEAR_SKELETON_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Physics.BoneSimulator))->void";
  pub const CLEAR_SKELETON_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Physics.BoneSimulator),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Physics.BoneSimulator)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
