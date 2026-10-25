// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkDragDropInterfaceVirtualTable {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: GetScreenPosition"]
  pub get_screen_position: u64,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: GetComponentNode"]
  pub get_component_node: u64,
  pub __pad_2: [u8; 8],
  #[doc = "source-name: SetComponentNode"]
  pub set_component_node: u64,
  #[doc = "source-name: GetActiveNode"]
  pub get_active_node: u64,
  pub __pad_3: [u8; 8],
  #[doc = "source-name: GetComponent"]
  pub get_component: u64,
  #[doc = "source-name: HandleMouseUpEvent"]
  pub handle_mouse_up_event: u64,
  pub __pad_4: [u8; 16],
  #[doc = "source-name: GetPayloadContainer"]
  pub get_payload_container: u64,
  pub __pad_5: [u8; 8],
  #[doc = "source-name: Cancel"]
  pub cancel: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkDragDropInterfaceVirtualTable {
  pub const CANCEL_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkDragDropInterface))->void";
  pub const CANCEL_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_ACTIVE_NODE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkDragDropInterface))->pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode)";
  pub const GET_ACTIVE_NODE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_COMPONENT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkDragDropInterface))->pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentBase)";
  pub const GET_COMPONENT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_COMPONENT_NODE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkDragDropInterface))->pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentNode)";
  pub const GET_COMPONENT_NODE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_PAYLOAD_CONTAINER_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkDragDropInterface))->pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkDragDropPayloadContainer)";
  pub const GET_PAYLOAD_CONTAINER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_SCREEN_POSITION_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkDragDropInterface),None:pointer(float),None:pointer(float))->void";
  pub const GET_SCREEN_POSITION_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const HANDLE_MOUSE_UP_EVENT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkDragDropInterface),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEventData.AtkMouseData))->bool";
  pub const HANDLE_MOUSE_UP_EVENT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_COMPONENT_NODE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkDragDropInterface),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentNode))->void";
  pub const SET_COMPONENT_NODE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
