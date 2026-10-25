// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AllocatorLowLevelVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: Cleanup"]
  pub cleanup: u64,
  #[doc = "source-name: Allocate"]
  pub allocate: u64,
  #[doc = "source-name: Reallocate"]
  pub reallocate: u64,
  #[doc = "source-name: Free"]
  pub free: u64,
  pub __pad_0: [u8; 32],
  #[doc = "source-name: GetSize"]
  pub get_size: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AllocatorLowLevelVirtualTable {
  pub const ALLOCATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.AllocatorLowLevel),None:nint,None:nint)->pointer(void)";
  pub const ALLOCATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const CLEANUP_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.AllocatorLowLevel))->void";
  pub const CLEANUP_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.AllocatorLowLevel),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.IAllocator)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const FREE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.AllocatorLowLevel),None:pointer(void))->void";
  pub const FREE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_SIZE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.AllocatorLowLevel),None:pointer(void))->ulong";
  pub const GET_SIZE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const REALLOCATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.AllocatorLowLevel),None:pointer(void),None:nint,None:nint)->pointer(void)";
  pub const REALLOCATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
