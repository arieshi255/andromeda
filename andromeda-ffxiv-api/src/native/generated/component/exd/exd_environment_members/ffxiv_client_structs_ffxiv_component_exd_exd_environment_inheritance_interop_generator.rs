// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ExdEnvironmentVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: MemAlloc"]
  pub mem_alloc: u64,
  #[doc = "source-name: Free"]
  pub free: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExdEnvironmentVirtualTable {
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.Exd.ExdEnvironment),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Common.Component.Environment.AllocatorInterface)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const FREE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.Exd.ExdEnvironment),None:pointer(void))->pointer(void)";
  pub const FREE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const MEM_ALLOC_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.Exd.ExdEnvironment),None:ulong)->pointer(void)";
  pub const MEM_ALLOC_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
