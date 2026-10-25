// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AchievementVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: OnReceivePacket"]
  pub on_receive_packet: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AchievementVirtualTable {
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.UI.Achievement))->pointer(global::FFXIVClientStructs.FFXIV.Client.Game.ServerRequestCallbackInterface)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ON_RECEIVE_PACKET_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.UI.Achievement),None:int,None:pointer(void),None:nuint)->void";
  pub const ON_RECEIVE_PACKET_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
