// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Material {
  pub __storage: [u8; 88]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Material {
  #[doc = "source-name: MaterialParameterCBuffer"]
  pub const MATERIAL_PARAMETER_C_BUFFER_OFFSET: usize = 40;
  #[doc = "source-name: MaterialParameterCBuffer"]
  pub unsafe fn material_parameter_c_buffer(&self) -> *mut crate::native::client::graphics::kernel::ConstantBuffer {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::MATERIAL_PARAMETER_C_BUFFER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: MaterialParameterCBuffer"]
  pub unsafe fn set_material_parameter_c_buffer(
    &mut self,
    value: *mut crate::native::client::graphics::kernel::ConstantBuffer
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MATERIAL_PARAMETER_C_BUFFER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Material {
  #[doc = "source-name: MaterialResourceHandle"]
  pub const MATERIAL_RESOURCE_HANDLE_OFFSET: usize = 16;
  #[doc = "source-name: MaterialResourceHandle"]
  pub unsafe fn material_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::MaterialResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::MATERIAL_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: MaterialResourceHandle"]
  pub unsafe fn set_material_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::MaterialResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MATERIAL_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Material {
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
impl Material {
  #[doc = "source-name: ShaderFlags"]
  pub const SHADER_FLAGS_OFFSET: usize = 24;
  #[doc = "source-name: ShaderFlags"]
  pub unsafe fn shader_flags(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHADER_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: ShaderFlags"]
  pub unsafe fn set_shader_flags(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SHADER_FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Material {
  #[doc = "source-name: ShaderKeyValues"]
  pub const SHADER_KEY_VALUES_OFFSET: usize = 32;
  #[doc = "source-name: ShaderKeyValues"]
  pub unsafe fn shader_key_values(&self) -> *mut u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHADER_KEY_VALUES_OFFSET).cast())
  }
  #[doc = "source-name: ShaderKeyValues"]
  pub unsafe fn set_shader_key_values(&mut self, value: *mut u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SHADER_KEY_VALUES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Material {
  #[doc = "source-name: TextureCount"]
  pub const TEXTURE_COUNT_OFFSET: usize = 80;
  #[doc = "source-name: TextureCount"]
  pub unsafe fn texture_count(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEXTURE_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: TextureCount"]
  pub unsafe fn set_texture_count(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TEXTURE_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Material {
  #[doc = "source-name: Textures"]
  pub const TEXTURES_OFFSET: usize = 72;
  #[doc = "source-name: Textures"]
  pub unsafe fn textures(&self) -> *mut crate::native::client::graphics::render::material_members::TextureEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEXTURES_OFFSET).cast())
  }
  #[doc = "source-name: Textures"]
  pub unsafe fn set_textures(
    &mut self,
    value: *mut crate::native::client::graphics::render::material_members::TextureEntry
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TEXTURES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Material {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::graphics::render::material_members::MaterialVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::graphics::render::material_members::MaterialVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Material {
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
impl Material {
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
