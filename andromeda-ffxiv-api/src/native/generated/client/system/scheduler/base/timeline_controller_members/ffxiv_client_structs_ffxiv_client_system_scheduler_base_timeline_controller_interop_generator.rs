// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TimelineControllerVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  pub __pad_0: [u8; 56],
  #[doc = "source-name: ProcessAll"]
  pub process_all: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TimelineControllerVirtualTable {
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Scheduler.Base.TimelineController),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.System.Scheduler.Base.SchedulerState)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const PROCESS_ALL_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Scheduler.Base.TimelineController),None:int,None:pointer(byte))->void";
  pub const PROCESS_ALL_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
