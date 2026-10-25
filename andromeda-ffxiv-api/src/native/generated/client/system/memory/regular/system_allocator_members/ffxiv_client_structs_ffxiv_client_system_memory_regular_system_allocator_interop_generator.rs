// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SystemAllocatorVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  pub __pad_0: [u8; 24],
  #[doc = "source-name: AlignedMalloc"]
  pub aligned_malloc: u64,
  #[doc = "source-name: AlignedMalloc2"]
  pub aligned_malloc2: u64,
  #[doc = "source-name: AlignedRealloc"]
  pub aligned_realloc: u64,
  #[doc = "source-name: Free"]
  pub free: u64,
  pub __tail: [u8; 48]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SystemAllocatorVirtualTable {
  pub const ALIGNED_MALLOC_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Memory.Regular.SystemAllocator),None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Memory.IMemorySpace),None:ulong,None:ulong)->pointer(void)";
  pub const ALIGNED_MALLOC_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ALIGNED_MALLOC2_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Memory.Regular.SystemAllocator),None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Memory.IMemorySpace),None:ulong,None:ulong,None:byte)->pointer(void)";
  pub const ALIGNED_MALLOC2_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ALIGNED_REALLOC_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Memory.Regular.SystemAllocator),None:pointer(void),None:ulong,None:ulong)->pointer(void)";
  pub const ALIGNED_REALLOC_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Memory.Regular.SystemAllocator),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.System.Memory.IMemoryModule)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const FREE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Memory.Regular.SystemAllocator),None:pointer(void))->void";
  pub const FREE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
