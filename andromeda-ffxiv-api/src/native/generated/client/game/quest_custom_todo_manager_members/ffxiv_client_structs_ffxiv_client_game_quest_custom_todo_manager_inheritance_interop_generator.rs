// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct QuestCustomTodoManagerVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: OnReceivePacket"]
  pub on_receive_packet: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestCustomTodoManagerVirtualTable {
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.QuestCustomTodoManager))->pointer(global::FFXIVClientStructs.FFXIV.Client.Game.ServerRequestCallbackInterface)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ON_RECEIVE_PACKET_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.QuestCustomTodoManager),None:int,None:pointer(void),None:nuint)->void";
  pub const ON_RECEIVE_PACKET_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
