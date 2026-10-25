// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LuaScriptLoaderVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  pub __pad_0: [u8; 16],
  #[doc = "source-name: Load"]
  pub load: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaScriptLoaderVirtualTable {
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Event.LuaScriptLoader))->pointer(global::FFXIVClientStructs.FFXIV.Client.System.Resource.ResourceEventListener)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const LOAD_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Event.LuaScriptLoader),None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.ResourceHandle))->void";
  pub const LOAD_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
