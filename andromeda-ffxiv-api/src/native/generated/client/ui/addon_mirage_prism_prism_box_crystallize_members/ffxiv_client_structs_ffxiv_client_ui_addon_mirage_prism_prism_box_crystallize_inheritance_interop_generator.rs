// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AddonMiragePrismPrismBoxCrystallizeVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: ReceiveGlobalEvent"]
  pub receive_global_event: u64,
  #[doc = "source-name: ReceiveEvent"]
  pub receive_event: u64,
  #[doc = "source-name: Open"]
  pub open: u64,
  #[doc = "source-name: Close"]
  pub close: u64,
  #[doc = "source-name: Show"]
  pub show: u64,
  #[doc = "source-name: Hide"]
  pub hide: u64,
  #[doc = "source-name: SetPosition"]
  pub set_position: u64,
  #[doc = "source-name: SetX"]
  pub set_x: u64,
  #[doc = "source-name: SetY"]
  pub set_y: u64,
  #[doc = "source-name: GetX"]
  pub get_x: u64,
  #[doc = "source-name: GetY"]
  pub get_y: u64,
  #[doc = "source-name: GetPosition"]
  pub get_position: u64,
  #[doc = "source-name: SetAlpha"]
  pub set_alpha: u64,
  #[doc = "source-name: SetScale"]
  pub set_scale: u64,
  #[doc = "source-name: GetSize"]
  pub get_size: u64,
  #[doc = "source-name: Hide2"]
  pub hide2: u64,
  #[doc = "source-name: SetScaleToHudLayoutScale"]
  pub set_scale_to_hud_layout_scale: u64,
  #[doc = "source-name: ShouldCollideWithWindow"]
  pub should_collide_with_window: u64,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: OnMove"]
  pub on_move: u64,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: HandleCursorTypeChange"]
  pub handle_cursor_type_change: u64,
  #[doc = "source-name: ShouldIgnoreInputs"]
  pub should_ignore_inputs: u64,
  #[doc = "source-name: GetRootNode"]
  pub get_root_node: u64,
  pub __pad_2: [u8; 16],
  #[doc = "source-name: GetWindowBounds"]
  pub get_window_bounds: u64,
  pub __pad_3: [u8; 16],
  #[doc = "source-name: GetRootBounds"]
  pub get_root_bounds: u64,
  #[doc = "source-name: SetDepthLayer"]
  pub set_depth_layer: u64,
  #[doc = "source-name: ShouldAllowCursorFocus"]
  pub should_allow_cursor_focus: u64,
  pub __pad_4: [u8; 16],
  #[doc = "source-name: GetUnitBaseForFocus"]
  pub get_unit_base_for_focus: u64,
  pub __pad_5: [u8; 8],
  #[doc = "source-name: Focus"]
  pub focus: u64,
  pub __pad_6: [u8; 24],
  #[doc = "source-name: Initialize"]
  pub initialize: u64,
  #[doc = "source-name: Finalizer"]
  pub finalizer: u64,
  #[doc = "source-name: Update"]
  pub update: u64,
  #[doc = "source-name: Draw"]
  pub draw: u64,
  pub __pad_7: [u8; 8],
  #[doc = "source-name: LoadUldResourceHandle"]
  pub load_uld_resource_handle: u64,
  #[doc = "source-name: CheckWindowCollisionAtCoords"]
  pub check_window_collision_at_coords: u64,
  pub __pad_8: [u8; 8],
  #[doc = "source-name: OnSetup"]
  pub on_setup: u64,
  pub __pad_9: [u8; 8],
  #[doc = "source-name: OnRefresh"]
  pub on_refresh: u64,
  #[doc = "source-name: OnRequestedUpdate"]
  pub on_requested_update: u64,
  pub __pad_10: [u8; 8],
  #[doc = "source-name: FireCloseCallback"]
  pub fire_close_callback: u64,
  pub __pad_11: [u8; 8],
  #[doc = "source-name: SetSizeFromConfig"]
  pub set_size_from_config: u64,
  #[doc = "source-name: HandleCustomInput"]
  pub handle_custom_input: u64,
  pub __pad_12: [u8; 8],
  #[doc = "source-name: OnFocusChange"]
  pub on_focus_change: u64,
  #[doc = "source-name: OnScreenSizeChange"]
  pub on_screen_size_change: u64,
  #[doc = "source-name: OnConfigLoaded"]
  pub on_config_loaded: u64,
  #[doc = "source-name: OnMouseOver"]
  pub on_mouse_over: u64,
  #[doc = "source-name: OnMouseOut"]
  pub on_mouse_out: u64,
  pub __pad_13: [u8; 16],
  #[doc = "source-name: IsFullyLoaded"]
  pub is_fully_loaded: u64,
  #[doc = "source-name: PlaySoundEffect"]
  pub play_sound_effect: u64,
  pub __pad_14: [u8; 8],
  #[doc = "source-name: HandleDPadInput"]
  pub handle_d_pad_input: u64,
  pub __pad_15: [u8; 8],
  #[doc = "source-name: HandleBackButtonInput"]
  pub handle_back_button_input: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismPrismBoxCrystallizeVirtualTable {
  pub const CHECK_WINDOW_COLLISION_AT_COORDS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize),None:short,None:short)->bool";
  pub const CHECK_WINDOW_COLLISION_AT_COORDS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const CLOSE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize),None:bool)->bool";
  pub const CLOSE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DRAW_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize))->void";
  pub const DRAW_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEventListener)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const FINALIZER_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize))->void";
  pub const FINALIZER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const FIRE_CLOSE_CALLBACK_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize))->void";
  pub const FIRE_CLOSE_CALLBACK_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const FOCUS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize))->void";
  pub const FOCUS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_POSITION_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize),None:pointer(short),None:pointer(short))->void";
  pub const GET_POSITION_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_ROOT_BOUNDS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize),None:pointer(global::FFXIVClientStructs.FFXIV.Common.Math.Bounds))->void";
  pub const GET_ROOT_BOUNDS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_ROOT_NODE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize))->pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode)";
  pub const GET_ROOT_NODE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_SIZE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize),None:pointer(ushort),None:pointer(ushort),None:bool)->void";
  pub const GET_SIZE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_UNIT_BASE_FOR_FOCUS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize))->pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase)";
  pub const GET_UNIT_BASE_FOR_FOCUS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_WINDOW_BOUNDS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize),None:pointer(global::FFXIVClientStructs.FFXIV.Common.Math.Bounds))->void";
  pub const GET_WINDOW_BOUNDS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_X_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize))->short";
  pub const GET_X_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_Y_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize))->short";
  pub const GET_Y_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const HANDLE_BACK_BUTTON_INPUT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize),None:int,None:bool)->bool";
  pub const HANDLE_BACK_BUTTON_INPUT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const HANDLE_CURSOR_TYPE_CHANGE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize))->bool";
  pub const HANDLE_CURSOR_TYPE_CHANGE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const HANDLE_CUSTOM_INPUT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEventData.AtkInputData))->bool";
  pub const HANDLE_CUSTOM_INPUT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const HANDLE_D_PAD_INPUT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize),None:int,None:bool)->bool";
  pub const HANDLE_D_PAD_INPUT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const HIDE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize),None:bool,None:bool,None:uint)->void";
  pub const HIDE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const HIDE2_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize))->void";
  pub const HIDE2_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const INITIALIZE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize))->void";
  pub const INITIALIZE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_FULLY_LOADED_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize))->bool";
  pub const IS_FULLY_LOADED_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const LOAD_ULD_RESOURCE_HANDLE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize))->bool";
  pub const LOAD_ULD_RESOURCE_HANDLE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ON_CONFIG_LOADED_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize),None:bool)->void";
  pub const ON_CONFIG_LOADED_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ON_FOCUS_CHANGE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize),None:bool)->void";
  pub const ON_FOCUS_CHANGE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ON_MOUSE_OUT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize))->void";
  pub const ON_MOUSE_OUT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ON_MOUSE_OVER_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize))->void";
  pub const ON_MOUSE_OVER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ON_MOVE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize))->void";
  pub const ON_MOVE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ON_REFRESH_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize),None:uint,None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkValue))->bool";
  pub const ON_REFRESH_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ON_REQUESTED_UPDATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize),None:pointer(pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.NumberArrayData)),None:pointer(pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.StringArrayData)))->void";
  pub const ON_REQUESTED_UPDATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ON_SCREEN_SIZE_CHANGE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize),None:int,None:int)->void";
  pub const ON_SCREEN_SIZE_CHANGE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ON_SETUP_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize),None:uint,None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkValue))->void";
  pub const ON_SETUP_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const OPEN_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize),None:uint)->bool";
  pub const OPEN_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const PLAY_SOUND_EFFECT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize),None:int)->void";
  pub const PLAY_SOUND_EFFECT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RECEIVE_EVENT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize),None:global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEventType,None:int,None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEvent),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEventData))->void";
  pub const RECEIVE_EVENT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RECEIVE_GLOBAL_EVENT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize),None:global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEventType,None:int,None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEvent),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEventData))->void";
  pub const RECEIVE_GLOBAL_EVENT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_ALPHA_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize),None:byte)->void";
  pub const SET_ALPHA_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_DEPTH_LAYER_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize),None:uint)->bool";
  pub const SET_DEPTH_LAYER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_POSITION_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize),None:short,None:short)->void";
  pub const SET_POSITION_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_SCALE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize),None:float,None:bool)->void";
  pub const SET_SCALE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_SCALE_TO_HUD_LAYOUT_SCALE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize))->sbyte";
  pub const SET_SCALE_TO_HUD_LAYOUT_SCALE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_SIZE_FROM_CONFIG_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize),None:float,None:float)->void";
  pub const SET_SIZE_FROM_CONFIG_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_X_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize),None:short)->void";
  pub const SET_X_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_Y_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize),None:short)->void";
  pub const SET_Y_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SHOULD_ALLOW_CURSOR_FOCUS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize))->bool";
  pub const SHOULD_ALLOW_CURSOR_FOCUS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SHOULD_COLLIDE_WITH_WINDOW_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkCollisionNode))->bool";
  pub const SHOULD_COLLIDE_WITH_WINDOW_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SHOULD_IGNORE_INPUTS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize))->bool";
  pub const SHOULD_IGNORE_INPUTS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SHOW_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize),None:bool,None:uint)->void";
  pub const SHOW_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonMiragePrismPrismBoxCrystallize),None:float)->void";
  pub const UPDATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
