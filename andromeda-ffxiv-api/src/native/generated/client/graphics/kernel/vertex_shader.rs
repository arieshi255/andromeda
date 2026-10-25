// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct VertexShader {
  pub __storage: [u8; 120]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VertexShader {
  #[doc = "source-name: DeclaredInputs"]
  pub const DECLARED_INPUTS_OFFSET: usize = 96;
  #[doc = "source-name: DeclaredInputs"]
  pub unsafe fn declared_inputs(&self) -> crate::native::client::graphics::kernel::vertex_shader_members::Input {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DECLARED_INPUTS_OFFSET).cast())
  }
  #[doc = "source-name: DeclaredInputs"]
  pub unsafe fn set_declared_inputs(
    &mut self,
    value: crate::native::client::graphics::kernel::vertex_shader_members::Input
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DECLARED_INPUTS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VertexShader {
  #[doc = "source-name: DirectXObject"]
  pub const DIRECT_X_OBJECT_OFFSET: usize = 112;
  #[doc = "source-name: DirectXObject"]
  pub unsafe fn direct_x_object(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DIRECT_X_OBJECT_OFFSET).cast())
  }
  #[doc = "source-name: DirectXObject"]
  pub unsafe fn set_direct_x_object(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DIRECT_X_OBJECT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VertexShader {
  #[doc = "source-name: DxbcBlob"]
  pub const DXBC_BLOB_OFFSET: usize = 104;
  #[doc = "source-name: DxbcBlob"]
  pub unsafe fn dxbc_blob(&self) -> *mut u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DXBC_BLOB_OFFSET).cast())
  }
  #[doc = "source-name: DxbcBlob"]
  pub unsafe fn set_dxbc_blob(&mut self, value: *mut u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DXBC_BLOB_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VertexShader {
  #[doc = "source-name: PVShader"]
  pub const PV_SHADER_OFFSET: usize = 0;
  #[doc = "source-name: PVShader"]
  pub unsafe fn pv_shader(&self) -> crate::native::client::graphics::kernel::PVShader {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PV_SHADER_OFFSET).cast())
  }
  #[doc = "source-name: PVShader"]
  pub unsafe fn set_pv_shader(&mut self, value: crate::native::client::graphics::kernel::PVShader) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PV_SHADER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VertexShader {
  #[doc = "source-name: UsedInputs"]
  pub const USED_INPUTS_OFFSET: usize = 100;
  #[doc = "source-name: UsedInputs"]
  pub unsafe fn used_inputs(&self) -> crate::native::client::graphics::kernel::vertex_shader_members::Input {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::USED_INPUTS_OFFSET).cast())
  }
  #[doc = "source-name: UsedInputs"]
  pub unsafe fn set_used_inputs(
    &mut self,
    value: crate::native::client::graphics::kernel::vertex_shader_members::Input
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::USED_INPUTS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VertexShader {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::graphics::kernel::vertex_shader_members::VertexShaderVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::graphics::kernel::vertex_shader_members::VertexShaderVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VertexShader {
  #[doc = "source-name: PVShader.ConstantBufferCount"]
  pub const BASE_PV_SHADER_CONSTANT_BUFFER_COUNT_OFFSET: usize = 64;
  #[doc = "source-name: PVShader.ConstantBufferCount"]
  pub unsafe fn base_pv_shader_constant_buffer_count_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PV_SHADER_CONSTANT_BUFFER_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VertexShader {
  #[doc = "source-name: PVShader.ConstantBuffers"]
  pub const BASE_PV_SHADER_CONSTANT_BUFFERS_OFFSET: usize = 40;
  #[doc = "source-name: PVShader.ConstantBuffers"]
  pub unsafe fn base_pv_shader_constant_buffers_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::kernel::pv_shader_members::ResourceEntry {
    (self as *const Self as *const u8)
      .add(Self::BASE_PV_SHADER_CONSTANT_BUFFERS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VertexShader {
  #[doc = "source-name: PVShader.DxbcBlobSize"]
  pub const BASE_PV_SHADER_DXBC_BLOB_SIZE_OFFSET: usize = 88;
  #[doc = "source-name: PVShader.DxbcBlobSize"]
  pub unsafe fn base_pv_shader_dxbc_blob_size_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PV_SHADER_DXBC_BLOB_SIZE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VertexShader {
  #[doc = "source-name: PVShader.RefCount"]
  pub const BASE_PV_SHADER_REF_COUNT_OFFSET: usize = 8;
  #[doc = "source-name: PVShader.RefCount"]
  pub unsafe fn base_pv_shader_ref_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PV_SHADER_REF_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VertexShader {
  #[doc = "source-name: PVShader.SamplerCount"]
  pub const BASE_PV_SHADER_SAMPLER_COUNT_OFFSET: usize = 68;
  #[doc = "source-name: PVShader.SamplerCount"]
  pub unsafe fn base_pv_shader_sampler_count_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PV_SHADER_SAMPLER_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VertexShader {
  #[doc = "source-name: PVShader.Samplers"]
  pub const BASE_PV_SHADER_SAMPLERS_OFFSET: usize = 48;
  #[doc = "source-name: PVShader.Samplers"]
  pub unsafe fn base_pv_shader_samplers_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::kernel::pv_shader_members::ResourceEntry {
    (self as *const Self as *const u8)
      .add(Self::BASE_PV_SHADER_SAMPLERS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VertexShader {
  #[doc = "source-name: PVShader.Shader"]
  pub const BASE_PV_SHADER_SHADER_OFFSET: usize = 0;
  #[doc = "source-name: PVShader.Shader"]
  pub unsafe fn base_pv_shader_shader_ptr(&self) -> *const crate::native::client::graphics::kernel::Shader {
    (self as *const Self as *const u8)
      .add(Self::BASE_PV_SHADER_SHADER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VertexShader {
  #[doc = "source-name: PVShader.Unk2Count"]
  pub const BASE_PV_SHADER_UNK2_COUNT_OFFSET: usize = 76;
  #[doc = "source-name: PVShader.Unk2Count"]
  pub unsafe fn base_pv_shader_unk2_count_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PV_SHADER_UNK2_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VertexShader {
  #[doc = "source-name: PVShader.UnkCount"]
  pub const BASE_PV_SHADER_UNK_COUNT_OFFSET: usize = 72;
  #[doc = "source-name: PVShader.UnkCount"]
  pub unsafe fn base_pv_shader_unk_count_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PV_SHADER_UNK_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VertexShader {
  #[doc = "source-name: PVShader.Unknowns"]
  pub const BASE_PV_SHADER_UNKNOWNS_OFFSET: usize = 56;
  #[doc = "source-name: PVShader.Unknowns"]
  pub unsafe fn base_pv_shader_unknowns_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::kernel::pv_shader_members::ResourceEntry {
    (self as *const Self as *const u8)
      .add(Self::BASE_PV_SHADER_UNKNOWNS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VertexShader {
  #[doc = "source-name: PVShader.VirtualTable"]
  pub const BASE_PV_SHADER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: PVShader.VirtualTable"]
  pub unsafe fn base_pv_shader_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::kernel::pv_shader_members::PVShaderVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_PV_SHADER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
