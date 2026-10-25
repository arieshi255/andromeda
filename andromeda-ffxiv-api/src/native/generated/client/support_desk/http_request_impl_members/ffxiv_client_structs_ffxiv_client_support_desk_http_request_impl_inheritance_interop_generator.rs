// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct HttpRequestImplVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: Update"]
  pub update: u64,
  #[doc = "source-name: CloseHandle"]
  pub close_handle: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HttpRequestImplVirtualTable {
  pub const CLOSE_HANDLE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.SupportDesk.HttpRequestImpl))->bool";
  pub const CLOSE_HANDLE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.SupportDesk.HttpRequestImpl),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.SupportDesk.HttpRequest)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.SupportDesk.HttpRequestImpl))->bool";
  pub const UPDATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
