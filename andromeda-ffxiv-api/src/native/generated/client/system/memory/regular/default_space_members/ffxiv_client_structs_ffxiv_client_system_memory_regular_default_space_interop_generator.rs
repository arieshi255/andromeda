// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DefaultSpaceVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  pub __pad_0: [u8; 16],
  #[doc = "source-name: Malloc"]
  pub malloc: u64,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: AlignedMalloc"]
  pub aligned_malloc: u64,
  #[doc = "source-name: AlignedRealloc"]
  pub aligned_realloc: u64,
  #[doc = "source-name: AlignedFree"]
  pub aligned_free: u64,
  pub __pad_2: [u8; 8],
  #[doc = "source-name: GetMemoryModule"]
  pub get_memory_module: u64,
  pub __tail: [u8; 48]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultSpaceVirtualTable {
  pub const ALIGNED_FREE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Memory.Regular.DefaultSpace),None:pointer(void))->void";
  pub const ALIGNED_FREE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ALIGNED_MALLOC_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Memory.Regular.DefaultSpace),None:ulong,None:ulong)->pointer(void)";
  pub const ALIGNED_MALLOC_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ALIGNED_REALLOC_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Memory.Regular.DefaultSpace),None:pointer(void),None:ulong,None:ulong)->pointer(void)";
  pub const ALIGNED_REALLOC_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Memory.Regular.DefaultSpace),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.System.Memory.IMemorySpace)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_MEMORY_MODULE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Memory.Regular.DefaultSpace))->pointer(global::FFXIVClientStructs.FFXIV.Client.System.Memory.IMemoryModule)";
  pub const GET_MEMORY_MODULE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const MALLOC_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Memory.Regular.DefaultSpace),None:ulong,None:ulong)->pointer(void)";
  pub const MALLOC_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
