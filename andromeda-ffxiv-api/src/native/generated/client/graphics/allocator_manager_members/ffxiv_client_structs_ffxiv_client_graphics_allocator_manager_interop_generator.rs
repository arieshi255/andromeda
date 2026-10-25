// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AllocatorManagerVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: Cleanup"]
  pub cleanup: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AllocatorManagerVirtualTable {
  pub const CLEANUP_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.AllocatorManager))->void";
  pub const CLEANUP_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.AllocatorManager),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.AllocatorManager)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.Graphics.AllocatorManager.StaticAddressPointers: unsupported-native-kind-class
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum StaticAddressPointers {}
