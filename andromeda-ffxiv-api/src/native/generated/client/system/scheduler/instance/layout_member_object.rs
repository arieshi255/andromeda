// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LayoutMemberObject {
  pub __storage: [u8; 144]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutMemberObject {
  #[doc = "source-name: Instance"]
  pub const INSTANCE_OFFSET: usize = 128;
  #[doc = "source-name: Instance"]
  pub unsafe fn instance(&self) -> *mut crate::native::client::layout_engine::layer::BgPartsLayoutInstance {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INSTANCE_OFFSET).cast())
  }
  #[doc = "source-name: Instance"]
  pub unsafe fn set_instance(
    &mut self,
    value: *mut crate::native::client::layout_engine::layer::BgPartsLayoutInstance
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::INSTANCE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutMemberObject {
  #[doc = "source-name: LayoutReferenceObject"]
  pub const LAYOUT_REFERENCE_OBJECT_OFFSET: usize = 0;
  #[doc = "source-name: LayoutReferenceObject"]
  pub unsafe fn layout_reference_object(
    &self
  ) -> crate::native::client::system::scheduler::instance::LayoutReferenceObject {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LAYOUT_REFERENCE_OBJECT_OFFSET).cast())
  }
  #[doc = "source-name: LayoutReferenceObject"]
  pub unsafe fn set_layout_reference_object(
    &mut self,
    value: crate::native::client::system::scheduler::instance::LayoutReferenceObject
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LAYOUT_REFERENCE_OBJECT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutMemberObject {
  #[doc = "source-name: Parent"]
  pub const PARENT_OFFSET: usize = 136;
  #[doc = "source-name: Parent"]
  pub unsafe fn parent(&self) -> *mut crate::native::client::layout_engine::group::SharedGroupLayoutInstance {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PARENT_OFFSET).cast())
  }
  #[doc = "source-name: Parent"]
  pub unsafe fn set_parent(
    &mut self,
    value: *mut crate::native::client::layout_engine::group::SharedGroupLayoutInstance
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PARENT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutMemberObject {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::system::scheduler::instance::layout_member_object_members::LayoutMemberObjectVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::system::scheduler::instance::layout_member_object_members::LayoutMemberObjectVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutMemberObject {
  #[doc = "source-name: LayoutReferenceObject.SchedulerInstanceObject"]
  pub const BASE_LAYOUT_REFERENCE_OBJECT_SCHEDULER_INSTANCE_OBJECT_OFFSET: usize = 0;
  #[doc = "source-name: LayoutReferenceObject.SchedulerInstanceObject"]
  pub unsafe fn base_layout_reference_object_scheduler_instance_object_ptr(
    &self
  ) -> *const crate::native::client::system::scheduler::SchedulerInstanceObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_LAYOUT_REFERENCE_OBJECT_SCHEDULER_INSTANCE_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutMemberObject {
  #[doc = "source-name: LayoutReferenceObject.VirtualTable"]
  pub const BASE_LAYOUT_REFERENCE_OBJECT_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: LayoutReferenceObject.VirtualTable"]  pub unsafe fn base_layout_reference_object_virtual_table_ptr(&self) -> *const *mut crate::native::client::system::scheduler::instance::layout_reference_object_members::LayoutReferenceObjectVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_LAYOUT_REFERENCE_OBJECT_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
