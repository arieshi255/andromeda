// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SGRotationActionController {
  pub __storage: [u8; 224]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGRotationActionController {
  #[doc = "source-name: Child1"]
  pub const CHILD1_OFFSET: usize = 80;
  #[doc = "source-name: Child1"]
  pub unsafe fn child1(&self) -> *mut crate::native::client::layout_engine::ILayoutInstance {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHILD1_OFFSET).cast())
  }
  #[doc = "source-name: Child1"]
  pub unsafe fn set_child1(&mut self, value: *mut crate::native::client::layout_engine::ILayoutInstance) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CHILD1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGRotationActionController {
  #[doc = "source-name: Child2"]
  pub const CHILD2_OFFSET: usize = 88;
  #[doc = "source-name: Child2"]
  pub unsafe fn child2(&self) -> *mut crate::native::client::layout_engine::ILayoutInstance {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHILD2_OFFSET).cast())
  }
  #[doc = "source-name: Child2"]
  pub unsafe fn set_child2(&mut self, value: *mut crate::native::client::layout_engine::ILayoutInstance) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CHILD2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGRotationActionController {
  #[doc = "source-name: ChildGroup"]
  pub const CHILD_GROUP_OFFSET: usize = 72;
  #[doc = "source-name: ChildGroup"]
  pub unsafe fn child_group(&self) -> *mut crate::native::client::layout_engine::group::SharedGroupLayoutInstance {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHILD_GROUP_OFFSET).cast())
  }
  #[doc = "source-name: ChildGroup"]
  pub unsafe fn set_child_group(
    &mut self,
    value: *mut crate::native::client::layout_engine::group::SharedGroupLayoutInstance
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CHILD_GROUP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGRotationActionController {
  #[doc = "source-name: ChildRotation1"]
  pub const CHILD_ROTATION1_OFFSET: usize = 144;
  #[doc = "source-name: ChildRotation1"]
  pub unsafe fn child_rotation1(&self) -> crate::native::interop::framework::Quaternion {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHILD_ROTATION1_OFFSET).cast())
  }
  #[doc = "source-name: ChildRotation1"]
  pub unsafe fn set_child_rotation1(&mut self, value: crate::native::interop::framework::Quaternion) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CHILD_ROTATION1_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGRotationActionController {
  #[doc = "source-name: ChildRotation2"]
  pub const CHILD_ROTATION2_OFFSET: usize = 160;
  #[doc = "source-name: ChildRotation2"]
  pub unsafe fn child_rotation2(&self) -> crate::native::interop::framework::Quaternion {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHILD_ROTATION2_OFFSET).cast())
  }
  #[doc = "source-name: ChildRotation2"]
  pub unsafe fn set_child_rotation2(&mut self, value: crate::native::interop::framework::Quaternion) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CHILD_ROTATION2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGRotationActionController {
  #[doc = "source-name: GroupRotation"]
  pub const GROUP_ROTATION_OFFSET: usize = 128;
  #[doc = "source-name: GroupRotation"]
  pub unsafe fn group_rotation(&self) -> crate::native::interop::framework::Quaternion {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GROUP_ROTATION_OFFSET).cast())
  }
  #[doc = "source-name: GroupRotation"]
  pub unsafe fn set_group_rotation(&mut self, value: crate::native::interop::framework::Quaternion) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GROUP_ROTATION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGRotationActionController {
  #[doc = "source-name: HasChild1"]
  pub const HAS_CHILD1_OFFSET: usize = 65;
  #[doc = "source-name: HasChild1"]
  pub unsafe fn has_child1(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HAS_CHILD1_OFFSET).cast())
  }
  #[doc = "source-name: HasChild1"]
  pub unsafe fn set_has_child1(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HAS_CHILD1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGRotationActionController {
  #[doc = "source-name: HasChild2"]
  pub const HAS_CHILD2_OFFSET: usize = 66;
  #[doc = "source-name: HasChild2"]
  pub unsafe fn has_child2(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HAS_CHILD2_OFFSET).cast())
  }
  #[doc = "source-name: HasChild2"]
  pub unsafe fn set_has_child2(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HAS_CHILD2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGRotationActionController {
  #[doc = "source-name: SGActionController"]
  pub const SG_ACTION_CONTROLLER_OFFSET: usize = 0;
  #[doc = "source-name: SGActionController"]
  pub unsafe fn sg_action_controller(&self) -> crate::native::client::layout_engine::group::SGActionController {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SG_ACTION_CONTROLLER_OFFSET).cast())
  }
  #[doc = "source-name: SGActionController"]
  pub unsafe fn set_sg_action_controller(
    &mut self,
    value: crate::native::client::layout_engine::group::SGActionController
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SG_ACTION_CONTROLLER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGRotationActionController {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::layout_engine::group::sg_rotation_action_controller_members::SGRotationActionControllerVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::layout_engine::group::sg_rotation_action_controller_members::SGRotationActionControllerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGRotationActionController {
  #[doc = "source-name: SGActionController.AnimationType"]
  pub const BASE_SG_ACTION_CONTROLLER_ANIMATION_TYPE_OFFSET: usize = 24;
  #[doc = "source-name: SGActionController.AnimationType"]
  pub unsafe fn base_sg_action_controller_animation_type_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_SG_ACTION_CONTROLLER_ANIMATION_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGRotationActionController {
  #[doc = "source-name: SGActionController.Owner"]
  pub const BASE_SG_ACTION_CONTROLLER_OWNER_OFFSET: usize = 8;
  #[doc = "source-name: SGActionController.Owner"]
  pub unsafe fn base_sg_action_controller_owner_ptr(
    &self
  ) -> *const *mut crate::native::client::layout_engine::group::SharedGroupLayoutInstance {
    (self as *const Self as *const u8)
      .add(Self::BASE_SG_ACTION_CONTROLLER_OWNER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGRotationActionController {
  #[doc = "source-name: SGActionController.SpeedFactor"]
  pub const BASE_SG_ACTION_CONTROLLER_SPEED_FACTOR_OFFSET: usize = 32;
  #[doc = "source-name: SGActionController.SpeedFactor"]
  pub unsafe fn base_sg_action_controller_speed_factor_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_SG_ACTION_CONTROLLER_SPEED_FACTOR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGRotationActionController {
  #[doc = "source-name: SGActionController.VirtualTable"]
  pub const BASE_SG_ACTION_CONTROLLER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: SGActionController.VirtualTable"]  pub unsafe fn base_sg_action_controller_virtual_table_ptr(&self) -> *const *mut crate::native::client::layout_engine::group::sg_action_controller_members::SGActionControllerVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_SG_ACTION_CONTROLLER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
