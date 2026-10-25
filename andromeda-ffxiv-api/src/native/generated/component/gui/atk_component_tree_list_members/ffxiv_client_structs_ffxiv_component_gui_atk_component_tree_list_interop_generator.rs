// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkComponentTreeListVirtualTable {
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
  pub get_collision_node_at_coords: u64,
  pub __pad_4: [u8; 32],
  #[doc = "source-name: ScrollToItem"]
  pub scroll_to_item: u64,
  #[doc = "source-name: CenterScrollOnItem"]
  pub center_scroll_on_item: u64,
  #[doc = "source-name: GetItemRenderer"]
  pub get_item_renderer: u64,
  #[doc = "source-name: SetItemDisabledState"]
  pub set_item_disabled_state: u64,
  #[doc = "source-name: GetItemDisabledState"]
  pub get_item_disabled_state: u64,
  #[doc = "source-name: SetItemHighlightedState"]
  pub set_item_highlighted_state: u64,
  #[doc = "source-name: GetItemHighlightedState"]
  pub get_item_highlighted_state: u64,
  #[doc = "source-name: IsItemVisible"]
  pub is_item_visible: u64,
  #[doc = "source-name: SelectItem"]
  pub select_item: u64,
  #[doc = "source-name: DeselectItem"]
  pub deselect_item: u64,
  pub __pad_5: [u8; 24],
  #[doc = "source-name: GetItemCount"]
  pub get_item_count: u64,
  pub __pad_6: [u8; 8],
  #[doc = "source-name: RecalculateVisibleItems"]
  pub recalculate_visible_items: u64,
  pub __pad_7: [u8; 8],
  #[doc = "source-name: UpdateListItems"]
  pub update_list_items: u64,
  pub __pad_8: [u8; 24],
  #[doc = "source-name: DispatchEvent"]
  pub dispatch_event: u64,
  #[doc = "source-name: GetSelectedItemAtkResNode"]
  pub get_selected_item_atk_res_node: u64,
  pub __tail: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeListVirtualTable {
  pub const CENTER_SCROLL_ON_ITEM_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList),None:short)->void";
  pub const CENTER_SCROLL_ON_ITEM_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DEINITIALIZE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList))->void";
  pub const DEINITIALIZE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DESELECT_ITEM_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList))->void";
  pub const DESELECT_ITEM_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DISPATCH_EVENT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList),None:global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEventType,None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEvent),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEventData),None:uint,None:bool)->bool";
  pub const DISPATCH_EVENT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DRAW_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList))->void";
  pub const DRAW_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEventListener)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_ATK_RES_NODE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList))->pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode)";
  pub const GET_ATK_RES_NODE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_COLLISION_NODE_AT_COORDS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList),None:short,None:short)->pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode)";
  pub const GET_COLLISION_NODE_AT_COORDS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_FOCUS_NODE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList))->pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode)";
  pub const GET_FOCUS_NODE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_ITEM_COUNT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList))->int";
  pub const GET_ITEM_COUNT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_ITEM_DISABLED_STATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList),None:int)->bool";
  pub const GET_ITEM_DISABLED_STATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_ITEM_HIGHLIGHTED_STATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList),None:int)->bool";
  pub const GET_ITEM_HIGHLIGHTED_STATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_ITEM_RENDERER_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList),None:int)->pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentListItemRenderer)";
  pub const GET_ITEM_RENDERER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_SELECTED_ITEM_ATK_RES_NODE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList))->pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode)";
  pub const GET_SELECTED_ITEM_ATK_RES_NODE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const INITIALIZE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList))->void";
  pub const INITIALIZE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const INITIALIZE_FROM_COMPONENT_DATA_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList),None:pointer(void))->void";
  pub const INITIALIZE_FROM_COMPONENT_DATA_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_ITEM_VISIBLE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList),None:int,None:bool)->bool";
  pub const IS_ITEM_VISIBLE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const PLAY_SOUND_EFFECT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList))->void";
  pub const PLAY_SOUND_EFFECT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RECALCULATE_VISIBLE_ITEMS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList),None:bool)->void";
  pub const RECALCULATE_VISIBLE_ITEMS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RECEIVE_EVENT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList),None:global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEventType,None:int,None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEvent),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEventData))->void";
  pub const RECEIVE_EVENT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RECEIVE_GLOBAL_EVENT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList),None:global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEventType,None:int,None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEvent),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEventData))->void";
  pub const RECEIVE_GLOBAL_EVENT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SCROLL_TO_ITEM_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList),None:short)->void";
  pub const SCROLL_TO_ITEM_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SELECT_ITEM_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList),None:int,None:bool)->void";
  pub const SELECT_ITEM_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_ENABLED_STATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList),None:bool)->void";
  pub const SET_ENABLED_STATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_ITEM_DISABLED_STATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList),None:int,None:bool)->void";
  pub const SET_ITEM_DISABLED_STATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_ITEM_HIGHLIGHTED_STATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList),None:int,None:bool,None:bool)->void";
  pub const SET_ITEM_HIGHLIGHTED_STATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SETUP_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList))->void";
  pub const SETUP_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList),None:float)->void";
  pub const UPDATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_LIST_ITEMS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList))->void";
  pub const UPDATE_LIST_ITEMS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
