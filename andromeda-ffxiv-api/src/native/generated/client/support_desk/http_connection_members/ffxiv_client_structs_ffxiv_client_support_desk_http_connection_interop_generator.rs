// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct HttpConnectionVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: OpenSession"]
  pub open_session: u64,
  #[doc = "source-name: CloseSession"]
  pub close_session: u64,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: MakeRequest"]
  pub make_request: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HttpConnectionVirtualTable {
  pub const CLOSE_SESSION_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.SupportDesk.HttpConnection))->void";
  pub const CLOSE_SESSION_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.SupportDesk.HttpConnection),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.SupportDesk.HttpRequest)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const MAKE_REQUEST_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.SupportDesk.HttpConnection),None:global::InteropGenerator.Runtime.CStringPointer,None:global::InteropGenerator.Runtime.CStringPointer,None:pointer(byte),None:ulong)->pointer(global::FFXIVClientStructs.FFXIV.Client.SupportDesk.HttpRequest)";
  pub const MAKE_REQUEST_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const OPEN_SESSION_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.SupportDesk.HttpConnection))->void";
  pub const OPEN_SESSION_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
