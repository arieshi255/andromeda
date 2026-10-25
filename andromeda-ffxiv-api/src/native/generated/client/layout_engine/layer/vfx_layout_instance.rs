// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct VfxLayoutInstance {
  pub __storage: [u8; 176]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxLayoutInstance {
  #[doc = "source-name: Color"]
  pub const COLOR_OFFSET: usize = 144;
  #[doc = "source-name: Color"]
  pub unsafe fn color(&self) -> crate::native::client::graphics::ByteColor {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLOR_OFFSET).cast())
  }
  #[doc = "source-name: Color"]
  pub unsafe fn set_color(&mut self, value: crate::native::client::graphics::ByteColor) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::COLOR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxLayoutInstance {
  #[doc = "source-name: FadeFarEnd"]
  pub const FADE_FAR_END_OFFSET: usize = 132;
  #[doc = "source-name: FadeFarEnd"]
  pub unsafe fn fade_far_end(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FADE_FAR_END_OFFSET).cast())
  }
  #[doc = "source-name: FadeFarEnd"]
  pub unsafe fn set_fade_far_end(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FADE_FAR_END_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxLayoutInstance {
  #[doc = "source-name: FadeFarStart"]
  pub const FADE_FAR_START_OFFSET: usize = 124;
  #[doc = "source-name: FadeFarStart"]
  pub unsafe fn fade_far_start(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FADE_FAR_START_OFFSET).cast())
  }
  #[doc = "source-name: FadeFarStart"]
  pub unsafe fn set_fade_far_start(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FADE_FAR_START_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxLayoutInstance {
  #[doc = "source-name: FadeNearEnd"]
  pub const FADE_NEAR_END_OFFSET: usize = 120;
  #[doc = "source-name: FadeNearEnd"]
  pub unsafe fn fade_near_end(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FADE_NEAR_END_OFFSET).cast())
  }
  #[doc = "source-name: FadeNearEnd"]
  pub unsafe fn set_fade_near_end(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FADE_NEAR_END_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxLayoutInstance {
  #[doc = "source-name: FadeNearStart"]
  pub const FADE_NEAR_START_OFFSET: usize = 116;
  #[doc = "source-name: FadeNearStart"]
  pub unsafe fn fade_near_start(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FADE_NEAR_START_OFFSET).cast())
  }
  #[doc = "source-name: FadeNearStart"]
  pub unsafe fn set_fade_near_start(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FADE_NEAR_START_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxLayoutInstance {
  #[doc = "source-name: Flags"]
  pub const FLAGS_OFFSET: usize = 156;
  #[doc = "source-name: Flags"]
  pub unsafe fn flags(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: Flags"]
  pub unsafe fn set_flags(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxLayoutInstance {
  #[doc = "source-name: GraphicsObject"]
  pub const GRAPHICS_OBJECT_OFFSET: usize = 48;
  #[doc = "source-name: GraphicsObject"]
  pub unsafe fn graphics_object(&self) -> *mut crate::native::client::graphics::scene::VfxObject {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GRAPHICS_OBJECT_OFFSET).cast())
  }
  #[doc = "source-name: GraphicsObject"]
  pub unsafe fn set_graphics_object(&mut self, value: *mut crate::native::client::graphics::scene::VfxObject) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GRAPHICS_OBJECT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxLayoutInstance {
  #[doc = "source-name: ILayoutInstance"]
  pub const I_LAYOUT_INSTANCE_OFFSET: usize = 0;
  #[doc = "source-name: ILayoutInstance"]
  pub unsafe fn i_layout_instance(&self) -> crate::native::client::layout_engine::ILayoutInstance {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::I_LAYOUT_INSTANCE_OFFSET).cast())
  }
  #[doc = "source-name: ILayoutInstance"]
  pub unsafe fn set_i_layout_instance(&mut self, value: crate::native::client::layout_engine::ILayoutInstance) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::I_LAYOUT_INSTANCE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxLayoutInstance {
  #[doc = "source-name: PathCrc"]
  pub const PATH_CRC_OFFSET: usize = 112;
  #[doc = "source-name: PathCrc"]
  pub unsafe fn path_crc(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PATH_CRC_OFFSET).cast())
  }
  #[doc = "source-name: PathCrc"]
  pub unsafe fn set_path_crc(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PATH_CRC_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxLayoutInstance {
  #[doc = "source-name: SoftParticleFadeRange"]
  pub const SOFT_PARTICLE_FADE_RANGE_OFFSET: usize = 140;
  #[doc = "source-name: SoftParticleFadeRange"]
  pub unsafe fn soft_particle_fade_range(&self) -> f32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SOFT_PARTICLE_FADE_RANGE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SoftParticleFadeRange"]
  pub unsafe fn set_soft_particle_fade_range(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SOFT_PARTICLE_FADE_RANGE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxLayoutInstance {
  #[doc = "source-name: Transform"]
  pub const TRANSFORM_OFFSET: usize = 64;
  #[doc = "source-name: Transform"]
  pub unsafe fn transform(&self) -> crate::native::client::layout_engine::Transform {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TRANSFORM_OFFSET).cast())
  }
  #[doc = "source-name: Transform"]
  pub unsafe fn set_transform(&mut self, value: crate::native::client::layout_engine::Transform) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TRANSFORM_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxLayoutInstance {
  #[doc = "source-name: Unk80"]
  pub const UNK80_OFFSET: usize = 128;
  #[doc = "source-name: Unk80"]
  pub unsafe fn unk80(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK80_OFFSET).cast())
  }
  #[doc = "source-name: Unk80"]
  pub unsafe fn set_unk80(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK80_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxLayoutInstance {
  #[doc = "source-name: Unk94"]
  pub const UNK94_OFFSET: usize = 148;
  #[doc = "source-name: Unk94"]
  pub unsafe fn unk94(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK94_OFFSET).cast())
  }
  #[doc = "source-name: Unk94"]
  pub unsafe fn set_unk94(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK94_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxLayoutInstance {
  #[doc = "source-name: Unk98"]
  pub const UNK98_OFFSET: usize = 152;
  #[doc = "source-name: Unk98"]
  pub unsafe fn unk98(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK98_OFFSET).cast())
  }
  #[doc = "source-name: Unk98"]
  pub unsafe fn set_unk98(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK98_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxLayoutInstance {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::layout_engine::layer::vfx_layout_instance_members::VfxLayoutInstanceVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::layout_engine::layer::vfx_layout_instance_members::VfxLayoutInstanceVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxLayoutInstance {
  #[doc = "source-name: ZCorrect"]
  pub const Z_CORRECT_OFFSET: usize = 136;
  #[doc = "source-name: ZCorrect"]
  pub unsafe fn z_correct(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::Z_CORRECT_OFFSET).cast())
  }
  #[doc = "source-name: ZCorrect"]
  pub unsafe fn set_z_correct(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::Z_CORRECT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxLayoutInstance {
  #[doc = "source-name: ILayoutInstance.Flags1"]
  pub const BASE_I_LAYOUT_INSTANCE_FLAGS1_OFFSET: usize = 41;
  #[doc = "source-name: ILayoutInstance.Flags1"]
  pub unsafe fn base_i_layout_instance_flags1_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_LAYOUT_INSTANCE_FLAGS1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxLayoutInstance {
  #[doc = "source-name: ILayoutInstance.Flags2"]
  pub const BASE_I_LAYOUT_INSTANCE_FLAGS2_OFFSET: usize = 42;
  #[doc = "source-name: ILayoutInstance.Flags2"]
  pub unsafe fn base_i_layout_instance_flags2_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_LAYOUT_INSTANCE_FLAGS2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxLayoutInstance {
  #[doc = "source-name: ILayoutInstance.Flags3"]
  pub const BASE_I_LAYOUT_INSTANCE_FLAGS3_OFFSET: usize = 43;
  #[doc = "source-name: ILayoutInstance.Flags3"]
  pub unsafe fn base_i_layout_instance_flags3_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_LAYOUT_INSTANCE_FLAGS3_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxLayoutInstance {
  #[doc = "source-name: ILayoutInstance.Id"]
  pub const BASE_I_LAYOUT_INSTANCE_ID_OFFSET: usize = 24;
  #[doc = "source-name: ILayoutInstance.Id"]
  pub unsafe fn base_i_layout_instance_id_ptr(
    &self
  ) -> *const crate::native::client::layout_engine::i_layout_instance_members::Identifier {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_LAYOUT_INSTANCE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxLayoutInstance {
  #[doc = "source-name: ILayoutInstance.IndexInPool"]
  pub const BASE_I_LAYOUT_INSTANCE_INDEX_IN_POOL_OFFSET: usize = 36;
  #[doc = "source-name: ILayoutInstance.IndexInPool"]
  pub unsafe fn base_i_layout_instance_index_in_pool_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_LAYOUT_INSTANCE_INDEX_IN_POOL_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxLayoutInstance {
  #[doc = "source-name: ILayoutInstance.IndexInPrefab"]
  pub const BASE_I_LAYOUT_INSTANCE_INDEX_IN_PREFAB_OFFSET: usize = 40;
  #[doc = "source-name: ILayoutInstance.IndexInPrefab"]
  pub unsafe fn base_i_layout_instance_index_in_prefab_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_LAYOUT_INSTANCE_INDEX_IN_PREFAB_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxLayoutInstance {
  #[doc = "source-name: ILayoutInstance.Layer"]
  pub const BASE_I_LAYOUT_INSTANCE_LAYER_OFFSET: usize = 8;
  #[doc = "source-name: ILayoutInstance.Layer"]
  pub unsafe fn base_i_layout_instance_layer_ptr(
    &self
  ) -> *const *mut crate::native::client::layout_engine::layer::LayerManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_LAYOUT_INSTANCE_LAYER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxLayoutInstance {
  #[doc = "source-name: ILayoutInstance.Layout"]
  pub const BASE_I_LAYOUT_INSTANCE_LAYOUT_OFFSET: usize = 16;
  #[doc = "source-name: ILayoutInstance.Layout"]
  pub unsafe fn base_i_layout_instance_layout_ptr(
    &self
  ) -> *const *mut crate::native::client::layout_engine::LayoutManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_LAYOUT_INSTANCE_LAYOUT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxLayoutInstance {
  #[doc = "source-name: ILayoutInstance.SubId"]
  pub const BASE_I_LAYOUT_INSTANCE_SUB_ID_OFFSET: usize = 32;
  #[doc = "source-name: ILayoutInstance.SubId"]
  pub unsafe fn base_i_layout_instance_sub_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_LAYOUT_INSTANCE_SUB_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxLayoutInstance {
  #[doc = "source-name: ILayoutInstance.VirtualTable"]
  pub const BASE_I_LAYOUT_INSTANCE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ILayoutInstance.VirtualTable"]
  pub unsafe fn base_i_layout_instance_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_LAYOUT_INSTANCE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
