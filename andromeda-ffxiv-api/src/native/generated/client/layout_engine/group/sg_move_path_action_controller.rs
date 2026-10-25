// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SGMovePathActionController {
  pub __storage: [u8; 256]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGMovePathActionController {
  #[doc = "source-name: DurationSeconds"]
  pub const DURATION_SECONDS_OFFSET: usize = 52;
  #[doc = "source-name: DurationSeconds"]
  pub unsafe fn duration_seconds(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DURATION_SECONDS_OFFSET).cast())
  }
  #[doc = "source-name: DurationSeconds"]
  pub unsafe fn set_duration_seconds(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DURATION_SECONDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGMovePathActionController {
  #[doc = "source-name: Progress"]
  pub const PROGRESS_OFFSET: usize = 48;
  #[doc = "source-name: Progress"]
  pub unsafe fn progress(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PROGRESS_OFFSET).cast())
  }
  #[doc = "source-name: Progress"]
  pub unsafe fn set_progress(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PROGRESS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGMovePathActionController {
  #[doc = "source-name: ProgressSeconds"]
  pub const PROGRESS_SECONDS_OFFSET: usize = 64;
  #[doc = "source-name: ProgressSeconds"]
  pub unsafe fn progress_seconds(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PROGRESS_SECONDS_OFFSET).cast())
  }
  #[doc = "source-name: ProgressSeconds"]
  pub unsafe fn set_progress_seconds(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PROGRESS_SECONDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGMovePathActionController {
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
impl SGMovePathActionController {
  #[doc = "source-name: TransformBase"]
  pub const TRANSFORM_BASE_OFFSET: usize = 80;
  #[doc = "source-name: TransformBase"]
  pub unsafe fn transform_base(&self) -> crate::native::client::layout_engine::Transform {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TRANSFORM_BASE_OFFSET).cast())
  }
  #[doc = "source-name: TransformBase"]
  pub unsafe fn set_transform_base(&mut self, value: crate::native::client::layout_engine::Transform) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TRANSFORM_BASE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGMovePathActionController {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::layout_engine::group::sg_move_path_action_controller_members::SGMovePathActionControllerVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::layout_engine::group::sg_move_path_action_controller_members::SGMovePathActionControllerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGMovePathActionController {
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
impl SGMovePathActionController {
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
impl SGMovePathActionController {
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
impl SGMovePathActionController {
  #[doc = "source-name: SGActionController.VirtualTable"]
  pub const BASE_SG_ACTION_CONTROLLER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: SGActionController.VirtualTable"]  pub unsafe fn base_sg_action_controller_virtual_table_ptr(&self) -> *const *mut crate::native::client::layout_engine::group::sg_action_controller_members::SGActionControllerVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_SG_ACTION_CONTROLLER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
