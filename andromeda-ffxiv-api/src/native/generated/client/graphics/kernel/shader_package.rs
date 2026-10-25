// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ShaderPackage {
  pub __storage: [u8; 376]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShaderPackage {
  #[doc = "source-name: ConstantCount"]
  pub const CONSTANT_COUNT_OFFSET: usize = 216;
  #[doc = "source-name: ConstantCount"]
  pub unsafe fn constant_count(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONSTANT_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: ConstantCount"]
  pub unsafe fn set_constant_count(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONSTANT_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShaderPackage {
  #[doc = "source-name: Constants"]
  pub const CONSTANTS_OFFSET: usize = 256;
  #[doc = "source-name: Constants"]
  pub unsafe fn constants(
    &self
  ) -> *mut crate::native::client::graphics::kernel::shader_package_members::ConstantSamplerUnknown {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONSTANTS_OFFSET).cast())
  }
  #[doc = "source-name: Constants"]
  pub unsafe fn set_constants(
    &mut self,
    value: *mut crate::native::client::graphics::kernel::shader_package_members::ConstantSamplerUnknown
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CONSTANTS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShaderPackage {
  #[doc = "source-name: DomainShaders"]
  pub const DOMAIN_SHADERS_OFFSET: usize = 112;
  #[doc = "source-name: DomainShaders"]
  pub unsafe fn domain_shaders(&self) -> crate::native::client::graphics::kernel::CVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_domainshader{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DOMAIN_SHADERS_OFFSET).cast())
  }
  #[doc = "source-name: DomainShaders"]
  pub unsafe fn set_domain_shaders(
    &mut self,
    value: crate::native::client::graphics::kernel::CVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_domainshader
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DOMAIN_SHADERS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShaderPackage {
  #[doc = "source-name: GeometryShaders"]
  pub const GEOMETRY_SHADERS_OFFSET: usize = 144;
  #[doc = "source-name: GeometryShaders"]
  pub unsafe fn geometry_shaders(&self) -> crate::native::client::graphics::kernel::CVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_geometryshader{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GEOMETRY_SHADERS_OFFSET).cast())
  }
  #[doc = "source-name: GeometryShaders"]
  pub unsafe fn set_geometry_shaders(
    &mut self,
    value: crate::native::client::graphics::kernel::CVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_geometryshader
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GEOMETRY_SHADERS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShaderPackage {
  #[doc = "source-name: HullShaders"]
  pub const HULL_SHADERS_OFFSET: usize = 80;
  #[doc = "source-name: HullShaders"]
  pub unsafe fn hull_shaders(&self) -> crate::native::client::graphics::kernel::CVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_hullshader{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HULL_SHADERS_OFFSET).cast())
  }
  #[doc = "source-name: HullShaders"]
  pub unsafe fn set_hull_shaders(
    &mut self,
    value: crate::native::client::graphics::kernel::CVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_hullshader
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HULL_SHADERS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShaderPackage {
  #[doc = "source-name: MaterialConstantBufferSize"]
  pub const MATERIAL_CONSTANT_BUFFER_SIZE_OFFSET: usize = 208;
  #[doc = "source-name: MaterialConstantBufferSize"]
  pub unsafe fn material_constant_buffer_size(&self) -> u16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::MATERIAL_CONSTANT_BUFFER_SIZE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: MaterialConstantBufferSize"]
  pub unsafe fn set_material_constant_buffer_size(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MATERIAL_CONSTANT_BUFFER_SIZE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShaderPackage {
  #[doc = "source-name: MaterialElementCount"]
  pub const MATERIAL_ELEMENT_COUNT_OFFSET: usize = 212;
  #[doc = "source-name: MaterialElementCount"]
  pub unsafe fn material_element_count(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MATERIAL_ELEMENT_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: MaterialElementCount"]
  pub unsafe fn set_material_element_count(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MATERIAL_ELEMENT_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShaderPackage {
  #[doc = "source-name: MaterialElementDefaults"]
  pub const MATERIAL_ELEMENT_DEFAULTS_OFFSET: usize = 288;
  #[doc = "source-name: MaterialElementDefaults"]
  pub unsafe fn material_element_defaults(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::MATERIAL_ELEMENT_DEFAULTS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: MaterialElementDefaults"]
  pub unsafe fn set_material_element_defaults(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MATERIAL_ELEMENT_DEFAULTS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShaderPackage {
  #[doc = "source-name: MaterialElements"]
  pub const MATERIAL_ELEMENTS_OFFSET: usize = 248;
  #[doc = "source-name: MaterialElements"]
  pub unsafe fn material_elements(
    &self
  ) -> *mut crate::native::client::graphics::kernel::shader_package_members::MaterialElement {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MATERIAL_ELEMENTS_OFFSET).cast())
  }
  #[doc = "source-name: MaterialElements"]
  pub unsafe fn set_material_elements(
    &mut self,
    value: *mut crate::native::client::graphics::kernel::shader_package_members::MaterialElement
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MATERIAL_ELEMENTS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShaderPackage {
  #[doc = "source-name: MaterialKeyCount"]
  pub const MATERIAL_KEY_COUNT_OFFSET: usize = 240;
  #[doc = "source-name: MaterialKeyCount"]
  pub unsafe fn material_key_count(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MATERIAL_KEY_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: MaterialKeyCount"]
  pub unsafe fn set_material_key_count(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MATERIAL_KEY_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShaderPackage {
  #[doc = "source-name: MaterialKeys"]
  pub const MATERIAL_KEYS_OFFSET: usize = 312;
  #[doc = "source-name: MaterialKeys"]
  pub unsafe fn material_keys(&self) -> *mut u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MATERIAL_KEYS_OFFSET).cast())
  }
  #[doc = "source-name: MaterialKeys"]
  pub unsafe fn set_material_keys(&mut self, value: *mut u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MATERIAL_KEYS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShaderPackage {
  #[doc = "source-name: MaterialValues"]
  pub const MATERIAL_VALUES_OFFSET: usize = 336;
  #[doc = "source-name: MaterialValues"]
  pub unsafe fn material_values(&self) -> *mut u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MATERIAL_VALUES_OFFSET).cast())
  }
  #[doc = "source-name: MaterialValues"]
  pub unsafe fn set_material_values(&mut self, value: *mut u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MATERIAL_VALUES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShaderPackage {
  #[doc = "source-name: PixelShaders"]
  pub const PIXEL_SHADERS_OFFSET: usize = 48;
  #[doc = "source-name: PixelShaders"]
  pub unsafe fn pixel_shaders(&self) -> crate::native::client::graphics::kernel::CVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_pixelshader{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PIXEL_SHADERS_OFFSET).cast())
  }
  #[doc = "source-name: PixelShaders"]
  pub unsafe fn set_pixel_shaders(
    &mut self,
    value: crate::native::client::graphics::kernel::CVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_pixelshader
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PIXEL_SHADERS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShaderPackage {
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
impl ShaderPackage {
  #[doc = "source-name: SamplerCount"]
  pub const SAMPLER_COUNT_OFFSET: usize = 220;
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
impl ShaderPackage {
  #[doc = "source-name: Samplers"]
  pub const SAMPLERS_OFFSET: usize = 264;
  #[doc = "source-name: Samplers"]
  pub unsafe fn samplers(
    &self
  ) -> *mut crate::native::client::graphics::kernel::shader_package_members::ConstantSamplerUnknown {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SAMPLERS_OFFSET).cast())
  }
  #[doc = "source-name: Samplers"]
  pub unsafe fn set_samplers(
    &mut self,
    value: *mut crate::native::client::graphics::kernel::shader_package_members::ConstantSamplerUnknown
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SAMPLERS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShaderPackage {
  #[doc = "source-name: SceneKeyCount"]
  pub const SCENE_KEY_COUNT_OFFSET: usize = 236;
  #[doc = "source-name: SceneKeyCount"]
  pub unsafe fn scene_key_count(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCENE_KEY_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: SceneKeyCount"]
  pub unsafe fn set_scene_key_count(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SCENE_KEY_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShaderPackage {
  #[doc = "source-name: SceneKeys"]
  pub const SCENE_KEYS_OFFSET: usize = 304;
  #[doc = "source-name: SceneKeys"]
  pub unsafe fn scene_keys(&self) -> *mut u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCENE_KEYS_OFFSET).cast())
  }
  #[doc = "source-name: SceneKeys"]
  pub unsafe fn set_scene_keys(&mut self, value: *mut u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SCENE_KEYS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShaderPackage {
  #[doc = "source-name: SceneValues"]
  pub const SCENE_VALUES_OFFSET: usize = 328;
  #[doc = "source-name: SceneValues"]
  pub unsafe fn scene_values(&self) -> *mut u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCENE_VALUES_OFFSET).cast())
  }
  #[doc = "source-name: SceneValues"]
  pub unsafe fn set_scene_values(&mut self, value: *mut u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SCENE_VALUES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShaderPackage {
  #[doc = "source-name: ShaderNodes"]
  pub const SHADER_NODES_OFFSET: usize = 176;
  #[doc = "source-name: ShaderNodes"]
  pub unsafe fn shader_nodes(&self) -> crate::native::client::graphics::kernel::CVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_shadernode{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHADER_NODES_OFFSET).cast())
  }
  #[doc = "source-name: ShaderNodes"]
  pub unsafe fn set_shader_nodes(
    &mut self,
    value: crate::native::client::graphics::kernel::CVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_shadernode
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SHADER_NODES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShaderPackage {
  #[doc = "source-name: SubviewValue1"]
  pub const SUBVIEW_VALUE1_OFFSET: usize = 344;
  #[doc = "source-name: SubviewValue1"]
  pub unsafe fn subview_value1(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SUBVIEW_VALUE1_OFFSET).cast())
  }
  #[doc = "source-name: SubviewValue1"]
  pub unsafe fn set_subview_value1(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SUBVIEW_VALUE1_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShaderPackage {
  #[doc = "source-name: SubviewValue2"]
  pub const SUBVIEW_VALUE2_OFFSET: usize = 348;
  #[doc = "source-name: SubviewValue2"]
  pub unsafe fn subview_value2(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SUBVIEW_VALUE2_OFFSET).cast())
  }
  #[doc = "source-name: SubviewValue2"]
  pub unsafe fn set_subview_value2(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SUBVIEW_VALUE2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShaderPackage {
  #[doc = "source-name: SystemKeyCount"]
  pub const SYSTEM_KEY_COUNT_OFFSET: usize = 232;
  #[doc = "source-name: SystemKeyCount"]
  pub unsafe fn system_key_count(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SYSTEM_KEY_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: SystemKeyCount"]
  pub unsafe fn set_system_key_count(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SYSTEM_KEY_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShaderPackage {
  #[doc = "source-name: SystemKeys"]
  pub const SYSTEM_KEYS_OFFSET: usize = 296;
  #[doc = "source-name: SystemKeys"]
  pub unsafe fn system_keys(&self) -> *mut u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SYSTEM_KEYS_OFFSET).cast())
  }
  #[doc = "source-name: SystemKeys"]
  pub unsafe fn set_system_keys(&mut self, value: *mut u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SYSTEM_KEYS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShaderPackage {
  #[doc = "source-name: SystemValues"]
  pub const SYSTEM_VALUES_OFFSET: usize = 320;
  #[doc = "source-name: SystemValues"]
  pub unsafe fn system_values(&self) -> *mut u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SYSTEM_VALUES_OFFSET).cast())
  }
  #[doc = "source-name: SystemValues"]
  pub unsafe fn set_system_values(&mut self, value: *mut u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SYSTEM_VALUES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShaderPackage {
  #[doc = "source-name: TextureCount"]
  pub const TEXTURE_COUNT_OFFSET: usize = 224;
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
impl ShaderPackage {
  #[doc = "source-name: Textures"]
  pub const TEXTURES_OFFSET: usize = 272;
  #[doc = "source-name: Textures"]
  pub unsafe fn textures(
    &self
  ) -> *mut crate::native::client::graphics::kernel::shader_package_members::ConstantSamplerUnknown {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEXTURES_OFFSET).cast())
  }
  #[doc = "source-name: Textures"]
  pub unsafe fn set_textures(
    &mut self,
    value: *mut crate::native::client::graphics::kernel::shader_package_members::ConstantSamplerUnknown
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TEXTURES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShaderPackage {
  #[doc = "source-name: Unk2Count"]
  pub const UNK2_COUNT_OFFSET: usize = 228;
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
impl ShaderPackage {
  #[doc = "source-name: Unknowns2"]
  pub const UNKNOWNS2_OFFSET: usize = 280;
  #[doc = "source-name: Unknowns2"]
  pub unsafe fn unknowns2(
    &self
  ) -> *mut crate::native::client::graphics::kernel::shader_package_members::ConstantSamplerUnknown {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWNS2_OFFSET).cast())
  }
  #[doc = "source-name: Unknowns2"]
  pub unsafe fn set_unknowns2(
    &mut self,
    value: *mut crate::native::client::graphics::kernel::shader_package_members::ConstantSamplerUnknown
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWNS2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShaderPackage {
  #[doc = "source-name: VertexShaders"]
  pub const VERTEX_SHADERS_OFFSET: usize = 16;
  #[doc = "source-name: VertexShaders"]
  pub unsafe fn vertex_shaders(&self) -> crate::native::client::graphics::kernel::CVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_vertexshader{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VERTEX_SHADERS_OFFSET).cast())
  }
  #[doc = "source-name: VertexShaders"]
  pub unsafe fn set_vertex_shaders(
    &mut self,
    value: crate::native::client::graphics::kernel::CVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_vertexshader
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VERTEX_SHADERS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShaderPackage {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::graphics::kernel::shader_package_members::ShaderPackageVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::graphics::kernel::shader_package_members::ShaderPackageVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShaderPackage {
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
impl ShaderPackage {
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
