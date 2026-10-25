// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SchedulerTimelineVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  pub __pad_0: [u8; 56],
  #[doc = "source-name: ProcessAll"]
  pub process_all: u64,
  pub __pad_1: [u8; 160],
  #[doc = "source-name: GetOwningGameObjectIndex"]
  pub get_owning_game_object_index: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SchedulerTimelineVirtualTable {
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Scheduler.Base.SchedulerTimeline),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.System.Scheduler.Base.SchedulerState)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_OWNING_GAME_OBJECT_INDEX_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Scheduler.Base.SchedulerTimeline))->int";
  pub const GET_OWNING_GAME_OBJECT_INDEX_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const PROCESS_ALL_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Scheduler.Base.SchedulerTimeline),None:int,None:pointer(byte))->void";
  pub const PROCESS_ALL_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
