// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SchedulerStateVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  pub __tail: [u8; 40]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SchedulerStateVirtualTable {
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Scheduler.Base.SchedulerState),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.System.Scheduler.Base.SchedulerState)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
