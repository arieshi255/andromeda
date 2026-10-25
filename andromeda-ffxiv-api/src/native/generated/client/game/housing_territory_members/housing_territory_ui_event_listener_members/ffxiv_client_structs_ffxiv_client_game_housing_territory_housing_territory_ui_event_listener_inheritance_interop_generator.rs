// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct HousingTerritoryUIEventListenerVirtualTable {
  #[doc = "source-name: ReceiveEvent"]
  pub receive_event: u64,
  #[doc = "source-name: ReceiveEventWithResult"]
  pub receive_event_with_result: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingTerritoryUIEventListenerVirtualTable {
  pub const RECEIVE_EVENT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.HousingTerritory.HousingTerritoryUIEventListener),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkValue),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkValue),None:uint,None:ulong)->pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkValue)";
  pub const RECEIVE_EVENT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RECEIVE_EVENT_WITH_RESULT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.HousingTerritory.HousingTerritoryUIEventListener),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkValue),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkValue),None:uint,None:ulong)->pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkValue)";
  pub const RECEIVE_EVENT_WITH_RESULT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
