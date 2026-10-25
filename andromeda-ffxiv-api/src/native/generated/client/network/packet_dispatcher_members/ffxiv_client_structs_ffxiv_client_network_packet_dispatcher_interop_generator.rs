// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PacketDispatcherVirtualTable {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: OnReceivePacket"]
  pub on_receive_packet: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PacketDispatcherVirtualTable {
  pub const ON_RECEIVE_PACKET_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Network.PacketDispatcher),None:uint,None:nint)->void";
  pub const ON_RECEIVE_PACKET_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
