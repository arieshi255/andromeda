// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct InnerThreadVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: RequestStop"]
  pub request_stop: u64,
  pub __pad_0: [u8; 24],
  #[doc = "source-name: Run"]
  pub run: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InnerThreadVirtualTable {
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Framework.TaskManager.JobPool.InnerThread),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.System.Threading.Thread)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const REQUEST_STOP_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Framework.TaskManager.JobPool.InnerThread))->void";
  pub const REQUEST_STOP_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RUN_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Framework.TaskManager.JobPool.InnerThread))->void";
  pub const RUN_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
