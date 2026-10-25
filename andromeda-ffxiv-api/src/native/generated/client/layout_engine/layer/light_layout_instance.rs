// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LightLayoutInstance {
  pub __storage: [u8; 80]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LightLayoutInstance {
  #[doc = "source-name: Color"]
  pub const COLOR_OFFSET: usize = 60;
  #[doc = "source-name: Color"]
  pub unsafe fn color(&self) -> crate::native::common::math::Vector4 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLOR_OFFSET).cast())
  }
  #[doc = "source-name: Color"]
  pub unsafe fn set_color(&mut self, value: crate::native::common::math::Vector4) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::COLOR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LightLayoutInstance {
  #[doc = "source-name: GraphicsObject"]
  pub const GRAPHICS_OBJECT_OFFSET: usize = 48;
  #[doc = "source-name: GraphicsObject"]
  pub unsafe fn graphics_object(&self) -> *mut crate::native::client::graphics::scene::Light {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GRAPHICS_OBJECT_OFFSET).cast())
  }
  #[doc = "source-name: GraphicsObject"]
  pub unsafe fn set_graphics_object(&mut self, value: *mut crate::native::client::graphics::scene::Light) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GRAPHICS_OBJECT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LightLayoutInstance {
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
impl LightLayoutInstance {
  #[doc = "source-name: LightType"]
  pub const LIGHT_TYPE_OFFSET: usize = 56;
  #[doc = "source-name: LightType"]
  pub unsafe fn light_type(&self) -> crate::native::client::layout_engine::layer::LightType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LIGHT_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: LightType"]
  pub unsafe fn set_light_type(&mut self, value: crate::native::client::layout_engine::layer::LightType) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LIGHT_TYPE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LightLayoutInstance {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::layout_engine::layer::light_layout_instance_members::LightLayoutInstanceVirtualTable
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::layout_engine::layer::light_layout_instance_members::LightLayoutInstanceVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LightLayoutInstance {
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
impl LightLayoutInstance {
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
impl LightLayoutInstance {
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
impl LightLayoutInstance {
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
impl LightLayoutInstance {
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
impl LightLayoutInstance {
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
impl LightLayoutInstance {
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
impl LightLayoutInstance {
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
impl LightLayoutInstance {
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
impl LightLayoutInstance {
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

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct LightType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LightType {
  #[doc = "source-name: Directional"]
  pub const DIRECTIONAL: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LightType {
  #[doc = "source-name: Line"]
  pub const LINE: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LightType {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LightType {
  #[doc = "source-name: Plane"]
  pub const PLANE: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LightType {
  #[doc = "source-name: Point"]
  pub const POINT: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LightType {
  #[doc = "source-name: Specular"]
  pub const SPECULAR: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LightType {
  #[doc = "source-name: Spot"]
  pub const SPOT: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LightType {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
