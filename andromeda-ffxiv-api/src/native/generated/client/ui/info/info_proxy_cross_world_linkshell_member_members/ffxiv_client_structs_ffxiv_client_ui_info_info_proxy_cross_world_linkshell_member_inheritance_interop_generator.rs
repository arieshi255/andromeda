// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct InfoProxyCrossWorldLinkshellMemberVirtualTable {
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
  pub end_request: u64,
  #[doc = "source-name: AddPage"]
  pub add_page: u64,
  pub __pad_4: [u8; 64],
  #[doc = "source-name: ClearData"]
  pub clear_data: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCrossWorldLinkshellMemberVirtualTable {
  pub const ADD_DATA_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyCrossWorldLinkshellMember),None:nint,None:uint)->nint";
  pub const ADD_DATA_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ADD_PAGE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyCrossWorldLinkshellMember),None:nint)->void";
  pub const ADD_PAGE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const CLEAR_DATA_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyCrossWorldLinkshellMember))->void";
  pub const CLEAR_DATA_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const CLEAR_LIST_DATA_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyCrossWorldLinkshellMember))->void";
  pub const CLEAR_LIST_DATA_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const END_REQUEST_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyCrossWorldLinkshellMember))->void";
  pub const END_REQUEST_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_ENTRY_COUNT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyCrossWorldLinkshellMember))->uint";
  pub const GET_ENTRY_COUNT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const HANDLE_ZONE_INIT_PACKET_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyCrossWorldLinkshellMember),None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Network.ZoneInitPacket))->void";
  pub const HANDLE_ZONE_INIT_PACKET_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const REQUEST_DATA_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyCrossWorldLinkshellMember))->bool";
  pub const REQUEST_DATA_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
