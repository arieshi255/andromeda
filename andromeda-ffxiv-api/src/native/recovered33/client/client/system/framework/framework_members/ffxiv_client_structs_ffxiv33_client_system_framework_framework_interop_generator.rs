// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct FrameworkVirtualTable {
  pub __pad_0: [u8; 32],
  #[doc = "source-name: Update"]
  pub update: u64,
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FrameworkVirtualTable {
  pub const UPDATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV33.Client.System.Framework.Framework))->byte";
  pub const UPDATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV33.Client.System.Framework.Framework.StaticAddressPointers: unsupported-native-kind-class
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum StaticAddressPointers {}
