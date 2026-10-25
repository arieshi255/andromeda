// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ZoneLoginCallbackInterfaceVirtualTable {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: OnZoneLogin"]
  pub on_zone_login: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ZoneLoginCallbackInterfaceVirtualTable {
  pub const ON_ZONE_LOGIN_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Application.Network.ZoneLoginCallbackInterface))->void";
  pub const ON_ZONE_LOGIN_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
