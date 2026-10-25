// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PVShader {
  pub __storage: [u8; 96]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PVShader {
  #[doc = "source-name: ConstantBufferCount"]
  pub const CONSTANT_BUFFER_COUNT_OFFSET: usize = 64;
  #[doc = "source-name: ConstantBufferCount"]
  pub unsafe fn constant_buffer_count(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONSTANT_BUFFER_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: ConstantBufferCount"]
  pub unsafe fn set_constant_buffer_count(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONSTANT_BUFFER_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PVShader {
  #[doc = "source-name: ConstantBuffers"]
  pub const CONSTANT_BUFFERS_OFFSET: usize = 40;
  #[doc = "source-name: ConstantBuffers"]
  pub unsafe fn constant_buffers(
    &self
  ) -> *mut crate::native::client::graphics::kernel::pv_shader_members::ResourceEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONSTANT_BUFFERS_OFFSET).cast())
  }
  #[doc = "source-name: ConstantBuffers"]
  pub unsafe fn set_constant_buffers(
    &mut self,
    value: *mut crate::native::client::graphics::kernel::pv_shader_members::ResourceEntry
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONSTANT_BUFFERS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PVShader {
  #[doc = "source-name: DxbcBlobSize"]
  pub const DXBC_BLOB_SIZE_OFFSET: usize = 88;
  #[doc = "source-name: DxbcBlobSize"]
  pub unsafe fn dxbc_blob_size(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DXBC_BLOB_SIZE_OFFSET).cast())
  }
  #[doc = "source-name: DxbcBlobSize"]
  pub unsafe fn set_dxbc_blob_size(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DXBC_BLOB_SIZE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PVShader {
  #[doc = "source-name: SamplerCount"]
  pub const SAMPLER_COUNT_OFFSET: usize = 68;
  #[doc = "source-name: SamplerCount"]
  pub unsafe fn sampler_count(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SAMPLER_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: SamplerCount"]
  pub unsafe fn set_sampler_count(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SAMPLER_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PVShader {
  #[doc = "source-name: Samplers"]
  pub const SAMPLERS_OFFSET: usize = 48;
  #[doc = "source-name: Samplers"]
  pub unsafe fn samplers(&self) -> *mut crate::native::client::graphics::kernel::pv_shader_members::ResourceEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SAMPLERS_OFFSET).cast())
  }
  #[doc = "source-name: Samplers"]
  pub unsafe fn set_samplers(
    &mut self,
    value: *mut crate::native::client::graphics::kernel::pv_shader_members::ResourceEntry
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SAMPLERS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PVShader {
  #[doc = "source-name: Shader"]
  pub const SHADER_OFFSET: usize = 0;
  #[doc = "source-name: Shader"]
  pub unsafe fn shader(&self) -> crate::native::client::graphics::kernel::Shader {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHADER_OFFSET).cast())
  }
  #[doc = "source-name: Shader"]
  pub unsafe fn set_shader(&mut self, value: crate::native::client::graphics::kernel::Shader) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SHADER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PVShader {
  #[doc = "source-name: Unk2Count"]
  pub const UNK2_COUNT_OFFSET: usize = 76;
  #[doc = "source-name: Unk2Count"]
  pub unsafe fn unk2_count(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK2_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: Unk2Count"]
  pub unsafe fn set_unk2_count(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK2_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PVShader {
  #[doc = "source-name: UnkCount"]
  pub const UNK_COUNT_OFFSET: usize = 72;
  #[doc = "source-name: UnkCount"]
  pub unsafe fn unk_count(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: UnkCount"]
  pub unsafe fn set_unk_count(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PVShader {
  #[doc = "source-name: Unknowns"]
  pub const UNKNOWNS_OFFSET: usize = 56;
  #[doc = "source-name: Unknowns"]
  pub unsafe fn unknowns(&self) -> *mut crate::native::client::graphics::kernel::pv_shader_members::ResourceEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWNS_OFFSET).cast())
  }
  #[doc = "source-name: Unknowns"]
  pub unsafe fn set_unknowns(
    &mut self,
    value: *mut crate::native::client::graphics::kernel::pv_shader_members::ResourceEntry
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWNS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PVShader {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::graphics::kernel::pv_shader_members::PVShaderVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::graphics::kernel::pv_shader_members::PVShaderVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PVShader {
  #[doc = "source-name: Shader.RefCount"]
  pub const BASE_SHADER_REF_COUNT_OFFSET: usize = 8;
  #[doc = "source-name: Shader.RefCount"]
  pub unsafe fn base_shader_ref_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_SHADER_REF_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PVShader {
  #[doc = "source-name: Shader.ReferencedClassBase"]
  pub const BASE_SHADER_REFERENCED_CLASS_BASE_OFFSET: usize = 0;
  #[doc = "source-name: Shader.ReferencedClassBase"]
  pub unsafe fn base_shader_referenced_class_base_ptr(
    &self
  ) -> *const crate::native::client::graphics::ReferencedClassBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_SHADER_REFERENCED_CLASS_BASE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PVShader {
  #[doc = "source-name: Shader.VirtualTable"]
  pub const BASE_SHADER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: Shader.VirtualTable"]
  pub unsafe fn base_shader_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::kernel::shader_members::ShaderVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_SHADER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
