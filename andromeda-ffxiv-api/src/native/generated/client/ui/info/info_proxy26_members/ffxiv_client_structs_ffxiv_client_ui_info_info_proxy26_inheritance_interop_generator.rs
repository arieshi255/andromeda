// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct InfoProxy26VirtualTable {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: AddData"]
  pub add_data: u64,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: RequestData"]
  pub request_data: u64,
  #[doc = "source-name: GetEntryCount"]
  pub get_entry_count: u64,
  #[doc = "source-name: ClearListData"]
  pub clear_list_data: u64,
  pub __pad_2: [u8; 8],
  #[doc = "source-name: HandleZoneInitPacket"]
  pub handle_zone_init_packet: u64,
  pub __pad_3: [u8; 16],
  #[doc = "source-name: EndRequest"]
  pub end_request: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxy26VirtualTable {
  pub const ADD_DATA_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxy26),None:nint,None:uint)->nint";
  pub const ADD_DATA_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const CLEAR_LIST_DATA_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxy26))->void";
  pub const CLEAR_LIST_DATA_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const END_REQUEST_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxy26))->void";
  pub const END_REQUEST_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_ENTRY_COUNT_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxy26))->uint";
  pub const GET_ENTRY_COUNT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const HANDLE_ZONE_INIT_PACKET_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxy26),None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Network.ZoneInitPacket))->void";
  pub const HANDLE_ZONE_INIT_PACKET_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const REQUEST_DATA_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxy26))->bool";
  pub const REQUEST_DATA_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
