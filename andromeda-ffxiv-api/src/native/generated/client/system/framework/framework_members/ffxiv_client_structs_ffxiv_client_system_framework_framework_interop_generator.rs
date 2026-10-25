// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct FrameworkVirtualTable {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: Setup"]
  pub setup: u64,
  #[doc = "source-name: Destroy"]
  pub destroy: u64,
  #[doc = "source-name: Free"]
  pub free: u64,
  #[doc = "source-name: Tick"]
  pub tick: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FrameworkVirtualTable {
  pub const DESTROY_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Framework.Framework))->bool";
  pub const DESTROY_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const FREE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Framework.Framework))->void";
  pub const FREE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SETUP_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Framework.Framework))->bool";
  pub const SETUP_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const TICK_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Framework.Framework))->bool";
  pub const TICK_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.System.Framework.Framework.StaticAddressPointers: unsupported-native-kind-class
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum StaticAddressPointers {}
