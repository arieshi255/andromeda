// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkComponentXBMContentStageEventMapVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: ReceiveGlobalEvent"]
  pub receive_global_event: u64,
  #[doc = "source-name: ReceiveEvent"]
  pub receive_event: u64,
  #[doc = "source-name: Initialize"]
  pub initialize: u64,
  #[doc = "source-name: Deinitialize"]
  pub deinitialize: u64,
  #[doc = "source-name: Update"]
  pub update: u64,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: Draw"]
  pub draw: u64,
  #[doc = "source-name: Setup"]
  pub setup: u64,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: SetEnabledState"]
  pub set_enabled_state: u64,
  pub __pad_2: [u8; 16],
  #[doc = "source-name: PlaySoundEffect"]
  pub play_sound_effect: u64,
  #[doc = "source-name: GetAtkResNode"]
  pub get_atk_res_node: u64,
  #[doc = "source-name: GetFocusNode"]
  pub get_focus_node: u64,
  pub __pad_3: [u8; 8],
  #[doc = "source-name: InitializeFromComponentData"]
  pub initialize_from_component_data: u64,
  #[doc = "source-name: GetCollisionNodeAtCoords"]
  pub get_collision_node_at_coords: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMContentStageEventMapVirtualTable {
  pub const DEINITIALIZE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentXBMContentStageEventMap))->void";
  pub const DEINITIALIZE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DRAW_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentXBMContentStageEventMap))->void";
  pub const DRAW_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentXBMContentStageEventMap),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEventListener)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_ATK_RES_NODE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentXBMContentStageEventMap))->pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode)";
  pub const GET_ATK_RES_NODE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_COLLISION_NODE_AT_COORDS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentXBMContentStageEventMap),None:short,None:short)->pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode)";
  pub const GET_COLLISION_NODE_AT_COORDS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_FOCUS_NODE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentXBMContentStageEventMap))->pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode)";
  pub const GET_FOCUS_NODE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const INITIALIZE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentXBMContentStageEventMap))->void";
  pub const INITIALIZE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const INITIALIZE_FROM_COMPONENT_DATA_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentXBMContentStageEventMap),None:pointer(void))->void";
  pub const INITIALIZE_FROM_COMPONENT_DATA_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const PLAY_SOUND_EFFECT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentXBMContentStageEventMap))->void";
  pub const PLAY_SOUND_EFFECT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RECEIVE_EVENT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentXBMContentStageEventMap),None:global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEventType,None:int,None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEvent),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEventData))->void";
  pub const RECEIVE_EVENT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RECEIVE_GLOBAL_EVENT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentXBMContentStageEventMap),None:global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEventType,None:int,None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEvent),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEventData))->void";
  pub const RECEIVE_GLOBAL_EVENT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_ENABLED_STATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentXBMContentStageEventMap),None:bool)->void";
  pub const SET_ENABLED_STATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SETUP_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentXBMContentStageEventMap))->void";
  pub const SETUP_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentXBMContentStageEventMap),None:float)->void";
  pub const UPDATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
