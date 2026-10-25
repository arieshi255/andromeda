// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct InstanceContentTextClipVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  pub __pad_0: [u8; 48],
  #[doc = "source-name: IsFinished"]
  pub is_finished: u64,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: ProcessEvent"]
  pub process_event: u64,
  pub __pad_2: [u8; 48],
  #[doc = "source-name: ResolveText"]
  pub resolve_text: u64,
  pub __pad_3: [u8; 112],
  #[doc = "source-name: Publish"]
  pub publish: u64,
  pub __pad_4: [u8; 120],
  #[doc = "source-name: Event10"]
  pub event10: u64,
  pub __pad_5: [u8; 8],
  #[doc = "source-name: Event15"]
  pub event15: u64,
  pub __pad_6: [u8; 8],
  #[doc = "source-name: Event16"]
  pub event16: u64,
  pub __tail: [u8; 88]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentTextClipVirtualTable {
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Scheduler.Clip.InstanceContentTextClip),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.System.Scheduler.Base.SchedulerState)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const EVENT10_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Scheduler.Clip.InstanceContentTextClip),None:pointer(void))->void";
  pub const EVENT10_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const EVENT15_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Scheduler.Clip.InstanceContentTextClip),None:float)->void";
  pub const EVENT15_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const EVENT16_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Scheduler.Clip.InstanceContentTextClip),None:float)->void";
  pub const EVENT16_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_FINISHED_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Scheduler.Clip.InstanceContentTextClip))->bool";
  pub const IS_FINISHED_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const PROCESS_EVENT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Scheduler.Clip.InstanceContentTextClip),None:int,None:pointer(void))->void";
  pub const PROCESS_EVENT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const PUBLISH_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Scheduler.Clip.InstanceContentTextClip))->void";
  pub const PUBLISH_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RESOLVE_TEXT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Scheduler.Clip.InstanceContentTextClip))->bool";
  pub const RESOLVE_TEXT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
