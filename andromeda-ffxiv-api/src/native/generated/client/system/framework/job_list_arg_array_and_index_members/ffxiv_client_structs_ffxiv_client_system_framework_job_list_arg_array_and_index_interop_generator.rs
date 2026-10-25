// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct JobListArgArrayAndIndexVirtualTable {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: GetJob"]
  pub get_job: u64,
  #[doc = "source-name: Prepare"]
  pub prepare: u64,
  #[doc = "source-name: Wait"]
  pub wait: u64,
  #[doc = "source-name: GetTaskCount"]
  pub get_task_count: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobListArgArrayAndIndexVirtualTable {
  pub const GET_JOB_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Framework.JobListArgArrayAndIndex),None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Framework.JobListInterface.JobDescriptor))->pointer(global::FFXIVClientStructs.FFXIV.Client.System.Framework.JobListInterface.JobDescriptor)";
  pub const GET_JOB_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_TASK_COUNT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Framework.JobListArgArrayAndIndex))->uint";
  pub const GET_TASK_COUNT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const PREPARE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Framework.JobListArgArrayAndIndex))->void";
  pub const PREPARE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const WAIT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Framework.JobListArgArrayAndIndex))->void";
  pub const WAIT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
