// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SGClockActionController {
  pub __storage: [u8; 128]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGClockActionController {
  #[doc = "source-name: Instance1"]
  pub const INSTANCE1_OFFSET: usize = 40;
  #[doc = "source-name: Instance1"]
  pub unsafe fn instance1(&self) -> *mut crate::native::client::layout_engine::ILayoutInstance {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INSTANCE1_OFFSET).cast())
  }
  #[doc = "source-name: Instance1"]
  pub unsafe fn set_instance1(&mut self, value: *mut crate::native::client::layout_engine::ILayoutInstance) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::INSTANCE1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGClockActionController {
  #[doc = "source-name: Instance2"]
  pub const INSTANCE2_OFFSET: usize = 48;
  #[doc = "source-name: Instance2"]
  pub unsafe fn instance2(&self) -> *mut crate::native::client::layout_engine::ILayoutInstance {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INSTANCE2_OFFSET).cast())
  }
  #[doc = "source-name: Instance2"]
  pub unsafe fn set_instance2(&mut self, value: *mut crate::native::client::layout_engine::ILayoutInstance) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::INSTANCE2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGClockActionController {
  #[doc = "source-name: Rotation1"]
  pub const ROTATION1_OFFSET: usize = 96;
  #[doc = "source-name: Rotation1"]
  pub unsafe fn rotation1(&self) -> crate::native::interop::framework::Quaternion {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ROTATION1_OFFSET).cast())
  }
  #[doc = "source-name: Rotation1"]
  pub unsafe fn set_rotation1(&mut self, value: crate::native::interop::framework::Quaternion) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ROTATION1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGClockActionController {
  #[doc = "source-name: Rotation2"]
  pub const ROTATION2_OFFSET: usize = 112;
  #[doc = "source-name: Rotation2"]
  pub unsafe fn rotation2(&self) -> crate::native::interop::framework::Quaternion {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ROTATION2_OFFSET).cast())
  }
  #[doc = "source-name: Rotation2"]
  pub unsafe fn set_rotation2(&mut self, value: crate::native::interop::framework::Quaternion) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ROTATION2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGClockActionController {
  #[doc = "source-name: RotationBase1"]
  pub const ROTATION_BASE1_OFFSET: usize = 64;
  #[doc = "source-name: RotationBase1"]
  pub unsafe fn rotation_base1(&self) -> crate::native::interop::framework::Quaternion {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ROTATION_BASE1_OFFSET).cast())
  }
  #[doc = "source-name: RotationBase1"]
  pub unsafe fn set_rotation_base1(&mut self, value: crate::native::interop::framework::Quaternion) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ROTATION_BASE1_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGClockActionController {
  #[doc = "source-name: RotationBase2"]
  pub const ROTATION_BASE2_OFFSET: usize = 80;
  #[doc = "source-name: RotationBase2"]
  pub unsafe fn rotation_base2(&self) -> crate::native::interop::framework::Quaternion {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ROTATION_BASE2_OFFSET).cast())
  }
  #[doc = "source-name: RotationBase2"]
  pub unsafe fn set_rotation_base2(&mut self, value: crate::native::interop::framework::Quaternion) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ROTATION_BASE2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGClockActionController {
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
impl SGClockActionController {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::layout_engine::group::sg_clock_action_controller_members::SGClockActionControllerVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::layout_engine::group::sg_clock_action_controller_members::SGClockActionControllerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGClockActionController {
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
impl SGClockActionController {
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
impl SGClockActionController {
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
impl SGClockActionController {
  #[doc = "source-name: SGActionController.VirtualTable"]
  pub const BASE_SG_ACTION_CONTROLLER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: SGActionController.VirtualTable"]  pub unsafe fn base_sg_action_controller_virtual_table_ptr(&self) -> *const *mut crate::native::client::layout_engine::group::sg_action_controller_members::SGActionControllerVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_SG_ACTION_CONTROLLER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
