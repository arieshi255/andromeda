// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkDragDropManagerVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: ReceiveGlobalEvent"]
  pub receive_global_event: u64,
  #[doc = "source-name: ReceiveEvent"]
  pub receive_event: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkDragDropManagerVirtualTable {
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkDragDropManager),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEventListener)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RECEIVE_EVENT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkDragDropManager),None:global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEventType,None:int,None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEvent),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEventData))->void";
  pub const RECEIVE_EVENT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RECEIVE_GLOBAL_EVENT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkDragDropManager),None:global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEventType,None:int,None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEvent),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEventData))->void";
  pub const RECEIVE_GLOBAL_EVENT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
