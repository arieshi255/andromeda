// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ConstraintAttractVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: ResetSkeleton"]
  pub reset_skeleton: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConstraintAttractVirtualTable {
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Physics.ConstraintAttract),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Physics.ConstraintBase)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RESET_SKELETON_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Physics.ConstraintAttract))->void";
  pub const RESET_SKELETON_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
