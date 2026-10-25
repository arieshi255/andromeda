// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RaptureAtkUnitManagerVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: ReceiveGlobalEvent"]
  pub receive_global_event: u64,
  #[doc = "source-name: ReceiveEvent"]
  pub receive_event: u64,
  pub __pad_0: [u8; 32],
  #[doc = "source-name: GetAddonCollision"]
  pub get_addon_collision: u64,
  #[doc = "source-name: SetAddonVisibility"]
  pub set_addon_visibility: u64,
  #[doc = "source-name: GetAddonStatus"]
  pub get_addon_status: u64,
  #[doc = "source-name: RefreshAddon"]
  pub refresh_addon: u64,
  #[doc = "source-name: AddonRequestUpdateById"]
  pub addon_request_update_by_id: u64,
  pub __pad_1: [u8; 96],
  #[doc = "source-name: ToggleUi"]
  pub toggle_ui: u64,
  #[doc = "source-name: IsUiFlagsSet"]
  pub is_ui_flags_set: u64,
  pub __pad_2: [u8; 104],
  #[doc = "source-name: ShouldApplyUiBaseScale"]
  pub should_apply_ui_base_scale: u64,
  #[doc = "source-name: ShouldApplyScreenTextBaseScale"]
  pub should_apply_screen_text_base_scale: u64,
  pub __tail: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManagerVirtualTable {
  pub const ADDON_REQUEST_UPDATE_BY_ID_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkUnitManager),None:ushort,None:pointer(pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.NumberArrayData)),None:pointer(pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.StringArrayData)),None:bool)->void";
  pub const ADDON_REQUEST_UPDATE_BY_ID_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkUnitManager),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEventListener)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_ADDON_COLLISION_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkUnitManager),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AddonCollision),None:short,None:short)->void";
  pub const GET_ADDON_COLLISION_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_ADDON_STATUS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkUnitManager),None:ushort)->global::FFXIVClientStructs.FFXIV.Component.GUI.AddonStatus";
  pub const GET_ADDON_STATUS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_UI_FLAGS_SET_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkUnitManager),None:global::FFXIVClientStructs.FFXIV.Client.UI.UiFlags)->bool";
  pub const IS_UI_FLAGS_SET_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RECEIVE_EVENT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkUnitManager),None:global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEventType,None:int,None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEvent),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEventData))->void";
  pub const RECEIVE_EVENT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RECEIVE_GLOBAL_EVENT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkUnitManager),None:global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEventType,None:int,None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEvent),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEventData))->void";
  pub const RECEIVE_GLOBAL_EVENT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const REFRESH_ADDON_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkUnitManager),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase),None:uint,None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkValue))->bool";
  pub const REFRESH_ADDON_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_ADDON_VISIBILITY_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkUnitManager),None:ushort,None:bool)->bool";
  pub const SET_ADDON_VISIBILITY_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SHOULD_APPLY_SCREEN_TEXT_BASE_SCALE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkUnitManager),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase))->bool";
  pub const SHOULD_APPLY_SCREEN_TEXT_BASE_SCALE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SHOULD_APPLY_UI_BASE_SCALE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkUnitManager),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase))->bool";
  pub const SHOULD_APPLY_UI_BASE_SCALE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const TOGGLE_UI_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkUnitManager),None:global::FFXIVClientStructs.FFXIV.Client.UI.UiFlags,None:bool,None:bool,None:bool)->void";
  pub const TOGGLE_UI_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
