// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TerrainManagerVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: Initialize"]
  pub initialize: u64,
  #[doc = "source-name: Deinitialize"]
  pub deinitialize: u64,
  #[doc = "source-name: Update"]
  pub update: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TerrainManagerVirtualTable {
  pub const DEINITIALIZE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Terrain.TerrainManager))->void";
  pub const DEINITIALIZE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Terrain.TerrainManager),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.IManagerBase)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const INITIALIZE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Terrain.TerrainManager))->void";
  pub const INITIALIZE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Terrain.TerrainManager),None:pointer(float))->void";
  pub const UPDATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
