// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LogoutCallbackInterfaceVirtualTable {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: OnLogout"]
  pub on_logout: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LogoutCallbackInterfaceVirtualTable {
  pub const ON_LOGOUT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Application.Network.LogoutCallbackInterface),None:pointer(global::FFXIVClientStructs.FFXIV.Application.Network.LogoutCallbackInterface.LogoutParams))->void";
  pub const ON_LOGOUT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
