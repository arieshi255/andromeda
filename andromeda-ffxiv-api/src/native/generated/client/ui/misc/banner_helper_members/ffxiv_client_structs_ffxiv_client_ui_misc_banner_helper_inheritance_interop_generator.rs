// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct BannerHelperVirtualTable {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: OnLogin"]
  pub on_login: u64,
  #[doc = "source-name: OnLogout"]
  pub on_logout: u64,
  #[doc = "source-name: Update"]
  pub update: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BannerHelperVirtualTable {
  pub const ON_LOGIN_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerHelper))->void";
  pub const ON_LOGIN_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ON_LOGOUT_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerHelper))->void";
  pub const ON_LOGOUT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerHelper))->void";
  pub const UPDATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
