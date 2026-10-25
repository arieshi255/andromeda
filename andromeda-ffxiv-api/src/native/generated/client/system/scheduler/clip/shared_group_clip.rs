// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SharedGroupClip {
  pub __storage: [u8; 208]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SharedGroupClip {
  #[doc = "source-name: BaseClip"]
  pub const BASE_CLIP_OFFSET: usize = 0;
  #[doc = "source-name: BaseClip"]
  pub unsafe fn base_clip(&self) -> crate::native::client::system::scheduler::clip::BaseClip {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BASE_CLIP_OFFSET).cast())
  }
  #[doc = "source-name: BaseClip"]
  pub unsafe fn set_base_clip(&mut self, value: crate::native::client::system::scheduler::clip::BaseClip) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BASE_CLIP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SharedGroupClip {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::system::scheduler::clip::shared_group_clip_members::SharedGroupClipVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::system::scheduler::clip::shared_group_clip_members::SharedGroupClipVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SharedGroupClip {
  #[doc = "source-name: BaseClip.Data"]
  pub const BASE_BASE_CLIP_DATA_OFFSET: usize = 72;
  #[doc = "source-name: BaseClip.Data"]
  pub unsafe fn base_base_clip_data_ptr(&self) -> *const *mut core::ffi::c_void {
    (self as *const Self as *const u8)
      .add(Self::BASE_BASE_CLIP_DATA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SharedGroupClip {
  #[doc = "source-name: BaseClip.List"]
  pub const BASE_BASE_CLIP_LIST_OFFSET: usize = 24;
  #[doc = "source-name: BaseClip.List"]  pub unsafe fn base_base_clip_list_ptr(&self) -> *const crate::native::client::system::scheduler::base::LinkedList__ffxivclientstructs_ffxiv_client_system_scheduler_clip_baseclip{
    (self as *const Self as *const u8)
      .add(Self::BASE_BASE_CLIP_LIST_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SharedGroupClip {
  #[doc = "source-name: BaseClip.SchedulerState"]
  pub const BASE_BASE_CLIP_SCHEDULER_STATE_OFFSET: usize = 0;
  #[doc = "source-name: BaseClip.SchedulerState"]
  pub unsafe fn base_base_clip_scheduler_state_ptr(
    &self
  ) -> *const crate::native::client::system::scheduler::base::SchedulerState {
    (self as *const Self as *const u8)
      .add(Self::BASE_BASE_CLIP_SCHEDULER_STATE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SharedGroupClip {
  #[doc = "source-name: BaseClip.VirtualTable"]
  pub const BASE_BASE_CLIP_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: BaseClip.VirtualTable"]
  pub unsafe fn base_base_clip_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::system::scheduler::clip::base_clip_members::BaseClipVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_BASE_CLIP_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
