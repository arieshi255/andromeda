// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SGTransformActionController {
  pub __storage: [u8; 560]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGTransformActionController {
  #[doc = "source-name: CurrentTransform"]
  pub const CURRENT_TRANSFORM_OFFSET: usize = 512;
  #[doc = "source-name: CurrentTransform"]
  pub unsafe fn current_transform(&self) -> crate::native::client::layout_engine::Transform {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_TRANSFORM_OFFSET).cast())
  }
  #[doc = "source-name: CurrentTransform"]
  pub unsafe fn set_current_transform(&mut self, value: crate::native::client::layout_engine::Transform) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_TRANSFORM_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGTransformActionController {
  #[doc = "source-name: Inverted"]
  pub const INVERTED_OFFSET: usize = 41;
  #[doc = "source-name: Inverted"]
  pub unsafe fn inverted(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INVERTED_OFFSET).cast())
  }
  #[doc = "source-name: Inverted"]
  pub unsafe fn set_inverted(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::INVERTED_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGTransformActionController {
  #[doc = "source-name: NumObjects"]
  pub const NUM_OBJECTS_OFFSET: usize = 304;
  #[doc = "source-name: NumObjects"]
  pub unsafe fn num_objects(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUM_OBJECTS_OFFSET).cast())
  }
  #[doc = "source-name: NumObjects"]
  pub unsafe fn set_num_objects(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NUM_OBJECTS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGTransformActionController {
  #[doc = "source-name: RotationTimer"]
  pub const ROTATION_TIMER_OFFSET: usize = 384;
  #[doc = "source-name: RotationTimer"]
  pub unsafe fn rotation_timer(
    &self
  ) -> crate::native::client::layout_engine::group::sg_transform_action_controller_members::Timer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ROTATION_TIMER_OFFSET).cast())
  }
  #[doc = "source-name: RotationTimer"]
  pub unsafe fn set_rotation_timer(
    &mut self,
    value: crate::native::client::layout_engine::group::sg_transform_action_controller_members::Timer
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ROTATION_TIMER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGTransformActionController {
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
impl SGTransformActionController {
  #[doc = "source-name: ScaleTimer"]
  pub const SCALE_TIMER_OFFSET: usize = 448;
  #[doc = "source-name: ScaleTimer"]
  pub unsafe fn scale_timer(
    &self
  ) -> crate::native::client::layout_engine::group::sg_transform_action_controller_members::Timer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCALE_TIMER_OFFSET).cast())
  }
  #[doc = "source-name: ScaleTimer"]
  pub unsafe fn set_scale_timer(
    &mut self,
    value: crate::native::client::layout_engine::group::sg_transform_action_controller_members::Timer
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SCALE_TIMER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGTransformActionController {
  #[doc = "source-name: TranslationTimer"]
  pub const TRANSLATION_TIMER_OFFSET: usize = 320;
  #[doc = "source-name: TranslationTimer"]
  pub unsafe fn translation_timer(
    &self
  ) -> crate::native::client::layout_engine::group::sg_transform_action_controller_members::Timer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TRANSLATION_TIMER_OFFSET).cast())
  }
  #[doc = "source-name: TranslationTimer"]
  pub unsafe fn set_translation_timer(
    &mut self,
    value: crate::native::client::layout_engine::group::sg_transform_action_controller_members::Timer
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TRANSLATION_TIMER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGTransformActionController {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::layout_engine::group::sg_transform_action_controller_members::SGTransformActionControllerVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::layout_engine::group::sg_transform_action_controller_members::SGTransformActionControllerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGTransformActionController {
  #[doc = "source-name: _objects"]
  pub const _OBJECTS_OFFSET: usize = 48;
  #[doc = "source-name: _objects"]
  pub unsafe fn _objects(
    &self
  ) -> [crate::native::client::layout_engine::group::sg_transform_action_controller_members::Object; 16] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_OBJECTS_OFFSET).cast())
  }
  #[doc = "source-name: _objects"]
  pub unsafe fn set__objects(
    &mut self,
    value: [crate::native::client::layout_engine::group::sg_transform_action_controller_members::Object; 16]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_OBJECTS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SGTransformActionController {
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
impl SGTransformActionController {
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
impl SGTransformActionController {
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
impl SGTransformActionController {
  #[doc = "source-name: SGActionController.VirtualTable"]
  pub const BASE_SG_ACTION_CONTROLLER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: SGActionController.VirtualTable"]  pub unsafe fn base_sg_action_controller_virtual_table_ptr(&self) -> *const *mut crate::native::client::layout_engine::group::sg_action_controller_members::SGActionControllerVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_SG_ACTION_CONTROLLER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::group::SGTransformActionController {
  /// source-name: LoadFromFile
  /// Generated native callable for LoadFromFile.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn load_from_file_3304710565<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    data: *mut u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_330471056502>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, data) });
    }
  }
}