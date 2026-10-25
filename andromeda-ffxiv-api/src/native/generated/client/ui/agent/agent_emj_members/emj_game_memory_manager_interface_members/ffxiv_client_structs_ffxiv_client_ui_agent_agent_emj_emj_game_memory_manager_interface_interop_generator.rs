// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct EmjGameMemoryManagerInterfaceVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: Malloc"]
  pub malloc: u64,
  #[doc = "source-name: Free"]
  pub free: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjGameMemoryManagerInterfaceVirtualTable {
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentEmj.EmjGameMemoryManagerInterface),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentEmj.EmjGameMemoryManagerInterface)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const FREE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentEmj.EmjGameMemoryManagerInterface),None:pointer(void))->void";
  pub const FREE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const MALLOC_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentEmj.EmjGameMemoryManagerInterface),None:nuint)->pointer(void)";
  pub const MALLOC_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
