// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct WKSMechaEventModuleVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: SetIntData"]
  pub set_int_data: u64,
  #[doc = "source-name: ProcessPacket"]
  pub process_packet: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSMechaEventModuleVirtualTable {
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSMechaEventModule),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSModuleBase)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const PROCESS_PACKET_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSMechaEventModule),None:pointer(byte))->bool";
  pub const PROCESS_PACKET_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_INT_DATA_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSMechaEventModule),None:int,None:int,None:int,None:int,None:int,None:int)->bool";
  pub const SET_INT_DATA_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
