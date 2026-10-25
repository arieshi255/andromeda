// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ConstraintBaseVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: ResetSkeleton"]
  pub reset_skeleton: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConstraintBaseVirtualTable {
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Physics.ConstraintBase),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Physics.ConstraintBase)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RESET_SKELETON_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Physics.ConstraintBase))->void";
  pub const RESET_SKELETON_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
