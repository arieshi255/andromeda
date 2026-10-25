// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CutSceneController {
  pub __storage: [u8; 656]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CutSceneController {
  #[doc = "source-name: CutsceneId"]
  pub const CUTSCENE_ID_OFFSET: usize = 488;
  #[doc = "source-name: CutsceneId"]
  pub unsafe fn cutscene_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CUTSCENE_ID_OFFSET).cast())
  }
  #[doc = "source-name: CutsceneId"]
  pub unsafe fn set_cutscene_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CUTSCENE_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CutSceneController {
  #[doc = "source-name: LinkedList"]
  pub const LINKED_LIST_OFFSET: usize = 24;
  #[doc = "source-name: LinkedList"]
  pub unsafe fn linked_list(&self) -> crate::native::client::system::scheduler::base::LinkedList__ffxivclientstructs_ffxiv_client_system_scheduler_base_cutscenecontroller{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LINKED_LIST_OFFSET).cast())
  }
  #[doc = "source-name: LinkedList"]
  pub unsafe fn set_linked_list(
    &mut self,
    value: crate::native::client::system::scheduler::base::LinkedList__ffxivclientstructs_ffxiv_client_system_scheduler_base_cutscenecontroller
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LINKED_LIST_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CutSceneController {
  #[doc = "source-name: SchedulerResource"]
  pub const SCHEDULER_RESOURCE_OFFSET: usize = 48;
  #[doc = "source-name: SchedulerResource"]
  pub unsafe fn scheduler_resource(
    &self
  ) -> *mut crate::native::client::system::scheduler::resource::SchedulerResource {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCHEDULER_RESOURCE_OFFSET).cast())
  }
  #[doc = "source-name: SchedulerResource"]
  pub unsafe fn set_scheduler_resource(
    &mut self,
    value: *mut crate::native::client::system::scheduler::resource::SchedulerResource
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SCHEDULER_RESOURCE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CutSceneController {
  #[doc = "source-name: SchedulerState"]
  pub const SCHEDULER_STATE_OFFSET: usize = 0;
  #[doc = "source-name: SchedulerState"]
  pub unsafe fn scheduler_state(&self) -> crate::native::client::system::scheduler::base::SchedulerState {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCHEDULER_STATE_OFFSET).cast())
  }
  #[doc = "source-name: SchedulerState"]
  pub unsafe fn set_scheduler_state(&mut self, value: crate::native::client::system::scheduler::base::SchedulerState) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SCHEDULER_STATE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CutSceneController {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::system::scheduler::base::cut_scene_controller_members::CutSceneControllerVirtualTable
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::system::scheduler::base::cut_scene_controller_members::CutSceneControllerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CutSceneController {
  #[doc = "source-name: SchedulerState.VirtualTable"]
  pub const BASE_SCHEDULER_STATE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: SchedulerState.VirtualTable"]
  pub unsafe fn base_scheduler_state_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::system::scheduler::base::scheduler_state_members::SchedulerStateVirtualTable
  {
    (self as *const Self as *const u8)
      .add(Self::BASE_SCHEDULER_STATE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
