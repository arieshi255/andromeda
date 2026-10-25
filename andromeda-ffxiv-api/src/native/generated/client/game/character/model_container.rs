// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ModelContainer {
  pub __storage: [u8; 88]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModelContainer {
  #[doc = "source-name: ContainerInterface"]
  pub const CONTAINER_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: ContainerInterface"]
  pub unsafe fn container_interface(&self) -> crate::native::client::game::character::ContainerInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTAINER_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: ContainerInterface"]
  pub unsafe fn set_container_interface(&mut self, value: crate::native::client::game::character::ContainerInterface) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTAINER_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModelContainer {
  #[doc = "source-name: ModeAttributeFlags"]
  pub const MODE_ATTRIBUTE_FLAGS_OFFSET: usize = 34;
  #[doc = "source-name: ModeAttributeFlags"]
  pub unsafe fn mode_attribute_flags(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MODE_ATTRIBUTE_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: ModeAttributeFlags"]
  pub unsafe fn set_mode_attribute_flags(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MODE_ATTRIBUTE_FLAGS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModelContainer {
  #[doc = "source-name: ModelCharaId"]
  pub const MODEL_CHARA_ID_OFFSET: usize = 16;
  #[doc = "source-name: ModelCharaId"]
  pub unsafe fn model_chara_id(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MODEL_CHARA_ID_OFFSET).cast())
  }
  #[doc = "source-name: ModelCharaId"]
  pub unsafe fn set_model_chara_id(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MODEL_CHARA_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModelContainer {
  #[doc = "source-name: ModelCharaId_2"]
  pub const MODEL_CHARA_ID_2_OFFSET: usize = 24;
  #[doc = "source-name: ModelCharaId_2"]
  pub unsafe fn model_chara_id_2(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MODEL_CHARA_ID_2_OFFSET).cast())
  }
  #[doc = "source-name: ModelCharaId_2"]
  pub unsafe fn set_model_chara_id_2(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MODEL_CHARA_ID_2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModelContainer {
  #[doc = "source-name: ModelScaleId"]
  pub const MODEL_SCALE_ID_OFFSET: usize = 33;
  #[doc = "source-name: ModelScaleId"]
  pub unsafe fn model_scale_id(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MODEL_SCALE_ID_OFFSET).cast())
  }
  #[doc = "source-name: ModelScaleId"]
  pub unsafe fn set_model_scale_id(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MODEL_SCALE_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModelContainer {
  #[doc = "source-name: ModelSkeletonId"]
  pub const MODEL_SKELETON_ID_OFFSET: usize = 20;
  #[doc = "source-name: ModelSkeletonId"]
  pub unsafe fn model_skeleton_id(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MODEL_SKELETON_ID_OFFSET).cast())
  }
  #[doc = "source-name: ModelSkeletonId"]
  pub unsafe fn set_model_skeleton_id(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MODEL_SKELETON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModelContainer {
  #[doc = "source-name: ModelSkeletonId_2"]
  pub const MODEL_SKELETON_ID_2_OFFSET: usize = 28;
  #[doc = "source-name: ModelSkeletonId_2"]
  pub unsafe fn model_skeleton_id_2(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MODEL_SKELETON_ID_2_OFFSET).cast())
  }
  #[doc = "source-name: ModelSkeletonId_2"]
  pub unsafe fn set_model_skeleton_id_2(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MODEL_SKELETON_ID_2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModelContainer {
  #[doc = "source-name: UnscaledRadius"]
  pub const UNSCALED_RADIUS_OFFSET: usize = 36;
  #[doc = "source-name: UnscaledRadius"]
  pub unsafe fn unscaled_radius(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNSCALED_RADIUS_OFFSET).cast())
  }
  #[doc = "source-name: UnscaledRadius"]
  pub unsafe fn set_unscaled_radius(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UNSCALED_RADIUS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModelContainer {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::character::model_container_members::ModelContainerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::character::model_container_members::ModelContainerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModelContainer {
  #[doc = "source-name: ContainerInterface.OwnerObject"]
  pub const BASE_CONTAINER_INTERFACE_OWNER_OBJECT_OFFSET: usize = 8;
  #[doc = "source-name: ContainerInterface.OwnerObject"]
  pub unsafe fn base_container_interface_owner_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::character::Character {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTAINER_INTERFACE_OWNER_OBJECT_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::character::ModelContainer {
  /// source-name: CalculateHeight
  /// Generated native callable for CalculateHeight.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn calculate_height_29af35d9dc<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<f32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_29af35d9dc2a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> f32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}