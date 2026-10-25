// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RecipeSearchContextVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: GetIsComplete"]
  pub get_is_complete: u64,
  #[doc = "source-name: Iterate"]
  pub iterate: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RecipeSearchContextVirtualTable {
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.RecipeSearchContext),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.RecipeSearchContext)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_IS_COMPLETE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.RecipeSearchContext))->bool";
  pub const GET_IS_COMPLETE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ITERATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.RecipeSearchContext))->void";
  pub const ITERATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
