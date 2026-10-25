// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Model {
  pub __storage: [u8; 384]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Model {
  #[doc = "source-name: BoneCount"]
  pub const BONE_COUNT_OFFSET: usize = 96;
  #[doc = "source-name: BoneCount"]
  pub unsafe fn bone_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BONE_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: BoneCount"]
  pub unsafe fn set_bone_count(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BONE_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Model {
  #[doc = "source-name: BoneList"]
  pub const BONE_LIST_OFFSET: usize = 88;
  #[doc = "source-name: BoneList"]
  pub unsafe fn bone_list(&self) -> *mut *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BONE_LIST_OFFSET).cast())
  }
  #[doc = "source-name: BoneList"]
  pub unsafe fn set_bone_list(&mut self, value: *mut *mut core::ffi::c_void) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BONE_LIST_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Model {
  #[doc = "source-name: EnabledAttributeIndexMask"]
  pub const ENABLED_ATTRIBUTE_INDEX_MASK_OFFSET: usize = 172;
  #[doc = "source-name: EnabledAttributeIndexMask"]
  pub unsafe fn enabled_attribute_index_mask(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::ENABLED_ATTRIBUTE_INDEX_MASK_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: EnabledAttributeIndexMask"]
  pub unsafe fn set_enabled_attribute_index_mask(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ENABLED_ATTRIBUTE_INDEX_MASK_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Model {
  #[doc = "source-name: EnabledShapeKeyIndexMask"]
  pub const ENABLED_SHAPE_KEY_INDEX_MASK_OFFSET: usize = 200;
  #[doc = "source-name: EnabledShapeKeyIndexMask"]
  pub unsafe fn enabled_shape_key_index_mask(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::ENABLED_SHAPE_KEY_INDEX_MASK_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: EnabledShapeKeyIndexMask"]
  pub unsafe fn set_enabled_shape_key_index_mask(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ENABLED_SHAPE_KEY_INDEX_MASK_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Model {
  #[doc = "source-name: MaterialCount"]
  pub const MATERIAL_COUNT_OFFSET: usize = 160;
  #[doc = "source-name: MaterialCount"]
  pub unsafe fn material_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MATERIAL_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: MaterialCount"]
  pub unsafe fn set_material_count(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MATERIAL_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Model {
  #[doc = "source-name: Materials"]
  pub const MATERIALS_OFFSET: usize = 152;
  #[doc = "source-name: Materials"]
  pub unsafe fn materials(&self) -> *mut *mut crate::native::client::graphics::render::Material {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MATERIALS_OFFSET).cast())
  }
  #[doc = "source-name: Materials"]
  pub unsafe fn set_materials(&mut self, value: *mut *mut crate::native::client::graphics::render::Material) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MATERIALS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Model {
  #[doc = "source-name: ModelResourceHandle"]
  pub const MODEL_RESOURCE_HANDLE_OFFSET: usize = 48;
  #[doc = "source-name: ModelResourceHandle"]
  pub unsafe fn model_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::ModelResourceHandle {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MODEL_RESOURCE_HANDLE_OFFSET).cast())
  }
  #[doc = "source-name: ModelResourceHandle"]
  pub unsafe fn set_model_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::ModelResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MODEL_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Model {
  #[doc = "source-name: Next"]
  pub const NEXT_OFFSET: usize = 32;
  #[doc = "source-name: Next"]
  pub unsafe fn next(&self) -> *mut crate::native::client::graphics::render::Model {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NEXT_OFFSET).cast())
  }
  #[doc = "source-name: Next"]
  pub unsafe fn set_next(&mut self, value: *mut crate::native::client::graphics::render::Model) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NEXT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Model {
  #[doc = "source-name: Previous"]
  pub const PREVIOUS_OFFSET: usize = 24;
  #[doc = "source-name: Previous"]
  pub unsafe fn previous(&self) -> *mut crate::native::client::graphics::render::Model {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PREVIOUS_OFFSET).cast())
  }
  #[doc = "source-name: Previous"]
  pub unsafe fn set_previous(&mut self, value: *mut crate::native::client::graphics::render::Model) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PREVIOUS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Model {
  #[doc = "source-name: ReferencedClassBase"]
  pub const REFERENCED_CLASS_BASE_OFFSET: usize = 0;
  #[doc = "source-name: ReferencedClassBase"]
  pub unsafe fn referenced_class_base(&self) -> crate::native::client::graphics::ReferencedClassBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REFERENCED_CLASS_BASE_OFFSET).cast())
  }
  #[doc = "source-name: ReferencedClassBase"]
  pub unsafe fn set_referenced_class_base(&mut self, value: crate::native::client::graphics::ReferencedClassBase) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::REFERENCED_CLASS_BASE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Model {
  #[doc = "source-name: RenderMaterialCallback"]
  pub const RENDER_MATERIAL_CALLBACK_OFFSET: usize = 80;
  #[doc = "source-name: RenderMaterialCallback"]
  pub unsafe fn render_material_callback(
    &self
  ) -> *mut crate::native::client::graphics::render::model_renderer_members::Callback {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::RENDER_MATERIAL_CALLBACK_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: RenderMaterialCallback"]
  pub unsafe fn set_render_material_callback(
    &mut self,
    value: *mut crate::native::client::graphics::render::model_renderer_members::Callback
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RENDER_MATERIAL_CALLBACK_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Model {
  #[doc = "source-name: RenderModelCallback"]
  pub const RENDER_MODEL_CALLBACK_OFFSET: usize = 72;
  #[doc = "source-name: RenderModelCallback"]
  pub unsafe fn render_model_callback(
    &self
  ) -> *mut crate::native::client::graphics::render::model_renderer_members::Callback {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RENDER_MODEL_CALLBACK_OFFSET).cast())
  }
  #[doc = "source-name: RenderModelCallback"]
  pub unsafe fn set_render_model_callback(
    &mut self,
    value: *mut crate::native::client::graphics::render::model_renderer_members::Callback
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RENDER_MODEL_CALLBACK_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Model {
  #[doc = "source-name: Skeleton"]
  pub const SKELETON_OFFSET: usize = 64;
  #[doc = "source-name: Skeleton"]
  pub unsafe fn skeleton(&self) -> *mut crate::native::client::graphics::render::Skeleton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SKELETON_OFFSET).cast())
  }
  #[doc = "source-name: Skeleton"]
  pub unsafe fn set_skeleton(&mut self, value: *mut crate::native::client::graphics::render::Skeleton) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SKELETON_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Model {
  #[doc = "source-name: SlotIndex"]
  pub const SLOT_INDEX_OFFSET: usize = 280;
  #[doc = "source-name: SlotIndex"]
  pub unsafe fn slot_index(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SLOT_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: SlotIndex"]
  pub unsafe fn set_slot_index(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SLOT_INDEX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Model {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::graphics::render::model_members::ModelVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::graphics::render::model_members::ModelVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Model {
  #[doc = "source-name: ReferencedClassBase.RefCount"]
  pub const BASE_REFERENCED_CLASS_BASE_REF_COUNT_OFFSET: usize = 8;
  #[doc = "source-name: ReferencedClassBase.RefCount"]
  pub unsafe fn base_referenced_class_base_ref_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_REFERENCED_CLASS_BASE_REF_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Model {
  #[doc = "source-name: ReferencedClassBase.VirtualTable"]
  pub const BASE_REFERENCED_CLASS_BASE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ReferencedClassBase.VirtualTable"]
  pub unsafe fn base_referenced_class_base_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::referenced_class_base_members::ReferencedClassBaseVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_REFERENCED_CLASS_BASE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::render::Model {
  /// source-name: ModelDrawInit
  /// Generated native callable for ModelDrawInit.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn model_draw_init_5c3e82f208<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    mdl_handle: *mut crate::native::client::system::resource::handle::ModelResourceHandle,
    render_model_callback: *mut crate::native::client::graphics::render::model_renderer_members::Callback,
    render_material_callback: *mut crate::native::client::graphics::render::model_renderer_members::Callback
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_5c3e82f20871>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::system::resource::handle::ModelResourceHandle,
        *mut crate::native::client::graphics::render::model_renderer_members::Callback,
        *mut crate::native::client::graphics::render::model_renderer_members::Callback
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          mdl_handle,
          render_model_callback,
          render_material_callback
        )
      });
    }
  }
}