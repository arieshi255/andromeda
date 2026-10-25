// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct WorkshopTerritoryVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: Update"]
  pub update: u64,
  #[doc = "source-name: IsLoaded"]
  pub is_loaded: u64,
  pub __pad_0: [u8; 24],
  #[doc = "source-name: GetTerritoryType"]
  pub get_territory_type: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WorkshopTerritoryVirtualTable {
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.WorkshopTerritory),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.Game.HousingTerritory)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_TERRITORY_TYPE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.WorkshopTerritory))->global::FFXIVClientStructs.FFXIV.Client.Game.HousingTerritoryType";
  pub const GET_TERRITORY_TYPE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_LOADED_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.WorkshopTerritory))->bool";
  pub const IS_LOADED_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.WorkshopTerritory))->void";
  pub const UPDATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
