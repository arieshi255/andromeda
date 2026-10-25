// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RaptureAtkModuleVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  pub __pad_0: [u8; 24],
  #[doc = "source-name: IsUIReady"]
  pub is_ui_ready: u64,
  pub __pad_1: [u8; 32],
  #[doc = "source-name: GetNumberArrayData"]
  pub get_number_array_data: u64,
  #[doc = "source-name: GetStringArrayData"]
  pub get_string_array_data: u64,
  #[doc = "source-name: GetExtendArrayData"]
  pub get_extend_array_data: u64,
  #[doc = "source-name: ClearNumberArrayData"]
  pub clear_number_array_data: u64,
  #[doc = "source-name: ClearStringArrayData"]
  pub clear_string_array_data: u64,
  #[doc = "source-name: ClearExtendArrayData"]
  pub clear_extend_array_data: u64,
  #[doc = "source-name: ResetNumberArrayDataSubscribers"]
  pub reset_number_array_data_subscribers: u64,
  #[doc = "source-name: ResetStringArrayDataSubscribers"]
  pub reset_string_array_data_subscribers: u64,
  pub __pad_2: [u8; 32],
  #[doc = "source-name: CloseAddon"]
  pub close_addon: u64,
  pub __pad_3: [u8; 8],
  #[doc = "source-name: RefreshAddon"]
  pub refresh_addon: u64,
  pub __pad_4: [u8; 8],
  #[doc = "source-name: SetAddonVisibility"]
  pub set_addon_visibility: u64,
  #[doc = "source-name: IsAddonReady"]
  pub is_addon_ready: u64,
  #[doc = "source-name: FocusAddon"]
  pub focus_addon: u64,
  #[doc = "source-name: ClearFocus"]
  pub clear_focus: u64,
  pub __pad_5: [u8; 32],
  #[doc = "source-name: IsCursorVisible"]
  pub is_cursor_visible: u64,
  pub __pad_6: [u8; 40],
  #[doc = "source-name: SetUiVisibility"]
  pub set_ui_visibility: u64,
  #[doc = "source-name: GetSoftKeyboardDeviceInterface"]
  pub get_soft_keyboard_device_interface: u64,
  pub __pad_7: [u8; 24],
  #[doc = "source-name: GetAddonStatus"]
  pub get_addon_status: u64,
  #[doc = "source-name: IsAddonFocused"]
  pub is_addon_focused: u64,
  pub __pad_8: [u8; 8],
  #[doc = "source-name: SetAddonDepthLayer"]
  pub set_addon_depth_layer: u64,
  pub __pad_9: [u8; 104],
  #[doc = "source-name: Update"]
  pub update: u64,
  pub __pad_10: [u8; 32],
  #[doc = "source-name: OpenMapWithMapLink"]
  pub open_map_with_map_link: u64,
  #[doc = "source-name: OnCursorTypeChange"]
  pub on_cursor_type_change: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkModuleVirtualTable {
  pub const CLEAR_EXTEND_ARRAY_DATA_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule),None:int)->void";
  pub const CLEAR_EXTEND_ARRAY_DATA_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const CLEAR_FOCUS_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule))->void";
  pub const CLEAR_FOCUS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const CLEAR_NUMBER_ARRAY_DATA_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule),None:int)->void";
  pub const CLEAR_NUMBER_ARRAY_DATA_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const CLEAR_STRING_ARRAY_DATA_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule),None:int)->void";
  pub const CLEAR_STRING_ARRAY_DATA_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const CLOSE_ADDON_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule),None:uint)->bool";
  pub const CLOSE_ADDON_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkModuleInterface)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const FOCUS_ADDON_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule),None:uint,None:bool)->bool";
  pub const FOCUS_ADDON_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_ADDON_STATUS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule),None:uint)->global::FFXIVClientStructs.FFXIV.Component.GUI.AddonStatus";
  pub const GET_ADDON_STATUS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_EXTEND_ARRAY_DATA_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule),None:int)->pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.ExtendArrayData)";
  pub const GET_EXTEND_ARRAY_DATA_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_NUMBER_ARRAY_DATA_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule),None:int)->pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.NumberArrayData)";
  pub const GET_NUMBER_ARRAY_DATA_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_SOFT_KEYBOARD_DEVICE_INTERFACE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule))->pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.SoftKeyboardDeviceInterface)";
  pub const GET_SOFT_KEYBOARD_DEVICE_INTERFACE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_STRING_ARRAY_DATA_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule),None:int)->pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.StringArrayData)";
  pub const GET_STRING_ARRAY_DATA_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_ADDON_FOCUSED_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule),None:uint)->bool";
  pub const IS_ADDON_FOCUSED_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_ADDON_READY_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule),None:uint)->bool";
  pub const IS_ADDON_READY_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_CURSOR_VISIBLE_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule))->bool";
  pub const IS_CURSOR_VISIBLE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_UI_READY_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule),None:bool)->bool";
  pub const IS_UI_READY_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ON_CURSOR_TYPE_CHANGE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule),None:global::FFXIVClientStructs.FFXIV.Component.GUI.AtkCursor.CursorType)->void";
  pub const ON_CURSOR_TYPE_CHANGE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const OPEN_MAP_WITH_MAP_LINK_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule),None:global::InteropGenerator.Runtime.CStringPointer)->bool";
  pub const OPEN_MAP_WITH_MAP_LINK_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const REFRESH_ADDON_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule),None:uint,None:uint,None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkValue))->bool";
  pub const REFRESH_ADDON_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RESET_NUMBER_ARRAY_DATA_SUBSCRIBERS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule),None:int)->void";
  pub const RESET_NUMBER_ARRAY_DATA_SUBSCRIBERS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RESET_STRING_ARRAY_DATA_SUBSCRIBERS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule),None:int)->void";
  pub const RESET_STRING_ARRAY_DATA_SUBSCRIBERS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_ADDON_DEPTH_LAYER_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule),None:uint,None:uint)->bool";
  pub const SET_ADDON_DEPTH_LAYER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_ADDON_VISIBILITY_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule),None:uint,None:bool)->bool";
  pub const SET_ADDON_VISIBILITY_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_UI_VISIBILITY_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule),None:bool)->void";
  pub const SET_UI_VISIBILITY_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule),None:float)->void";
  pub const UPDATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
