// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LobbyRequestCallbackVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  pub __pad_0: [u8; 24],
  #[doc = "source-name: ReportError"]
  pub report_error: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyRequestCallbackVirtualTable {
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Application.Network.LobbyClient.LobbyRequestCallback),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Application.Network.LobbyClient.LobbyRequestCallback)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const REPORT_ERROR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Application.Network.LobbyClient.LobbyRequestCallback),None:pointer(global::FFXIVClientStructs.FFXIV.Application.Network.LobbyClient.LobbyStatusCode))->void";
  pub const REPORT_ERROR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
