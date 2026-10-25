// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ScreenShotVirtualTable {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: Execute"]
  pub execute: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenShotVirtualTable {
  pub const EXECUTE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Photo.ScreenShot),None:pointer(void))->void";
  pub const EXECUTE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
