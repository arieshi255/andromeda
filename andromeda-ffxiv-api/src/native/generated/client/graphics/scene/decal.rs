// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Decal {
  pub __storage: [u8; 176]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Decal {
  #[doc = "source-name: DrawObject"]
  pub const DRAW_OBJECT_OFFSET: usize = 0;
  #[doc = "source-name: DrawObject"]
  pub unsafe fn draw_object(&self) -> crate::native::client::graphics::scene::DrawObject {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DRAW_OBJECT_OFFSET).cast())
  }
  #[doc = "source-name: DrawObject"]
  pub unsafe fn set_draw_object(&mut self, value: crate::native::client::graphics::scene::DrawObject) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DRAW_OBJECT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Decal {
  #[doc = "source-name: RenderDecal"]
  pub const RENDER_DECAL_OFFSET: usize = 144;
  #[doc = "source-name: RenderDecal"]
  pub unsafe fn render_decal(&self) -> *mut crate::native::client::graphics::render::Decal {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RENDER_DECAL_OFFSET).cast())
  }
  #[doc = "source-name: RenderDecal"]
  pub unsafe fn set_render_decal(&mut self, value: *mut crate::native::client::graphics::render::Decal) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::RENDER_DECAL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Decal {
  #[doc = "source-name: TextureResourceHandle"]
  pub const TEXTURE_RESOURCE_HANDLE_OFFSET: usize = 152;
  #[doc = "source-name: TextureResourceHandle"]
  pub unsafe fn texture_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::TextureResourceHandle {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEXTURE_RESOURCE_HANDLE_OFFSET).cast())
  }
  #[doc = "source-name: TextureResourceHandle"]
  pub unsafe fn set_texture_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::TextureResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TEXTURE_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Decal {
  #[doc = "source-name: UnkTextureResourceHandle"]
  pub const UNK_TEXTURE_RESOURCE_HANDLE_OFFSET: usize = 160;
  #[doc = "source-name: UnkTextureResourceHandle"]
  pub unsafe fn unk_texture_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::TextureResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::UNK_TEXTURE_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: UnkTextureResourceHandle"]
  pub unsafe fn set_unk_texture_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::TextureResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::UNK_TEXTURE_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Decal {
  #[doc = "source-name: UnkTextureResourceHandle2"]
  pub const UNK_TEXTURE_RESOURCE_HANDLE2_OFFSET: usize = 168;
  #[doc = "source-name: UnkTextureResourceHandle2"]
  pub unsafe fn unk_texture_resource_handle2(
    &self
  ) -> *mut crate::native::client::system::resource::handle::TextureResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::UNK_TEXTURE_RESOURCE_HANDLE2_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: UnkTextureResourceHandle2"]
  pub unsafe fn set_unk_texture_resource_handle2(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::TextureResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::UNK_TEXTURE_RESOURCE_HANDLE2_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Decal {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::graphics::scene::decal_members::DecalVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::graphics::scene::decal_members::DecalVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Decal {
  #[doc = "source-name: DrawObject.ChildObject"]
  pub const BASE_DRAW_OBJECT_CHILD_OBJECT_OFFSET: usize = 48;
  #[doc = "source-name: DrawObject.ChildObject"]
  pub unsafe fn base_draw_object_child_object_ptr(&self) -> *const *mut crate::native::client::graphics::scene::Object {
    (self as *const Self as *const u8)
      .add(Self::BASE_DRAW_OBJECT_CHILD_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Decal {
  #[doc = "source-name: DrawObject.Flags"]
  pub const BASE_DRAW_OBJECT_FLAGS_OFFSET: usize = 136;
  #[doc = "source-name: DrawObject.Flags"]
  pub unsafe fn base_draw_object_flags_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DRAW_OBJECT_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Decal {
  #[doc = "source-name: DrawObject.NextSiblingObject"]
  pub const BASE_DRAW_OBJECT_NEXT_SIBLING_OBJECT_OFFSET: usize = 40;
  #[doc = "source-name: DrawObject.NextSiblingObject"]
  pub unsafe fn base_draw_object_next_sibling_object_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::scene::Object {
    (self as *const Self as *const u8)
      .add(Self::BASE_DRAW_OBJECT_NEXT_SIBLING_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Decal {
  #[doc = "source-name: DrawObject.Object"]
  pub const BASE_DRAW_OBJECT_OBJECT_OFFSET: usize = 0;
  #[doc = "source-name: DrawObject.Object"]
  pub unsafe fn base_draw_object_object_ptr(&self) -> *const crate::native::client::graphics::scene::Object {
    (self as *const Self as *const u8)
      .add(Self::BASE_DRAW_OBJECT_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Decal {
  #[doc = "source-name: DrawObject.ObjectFlags"]
  pub const BASE_DRAW_OBJECT_OBJECT_FLAGS_OFFSET: usize = 56;
  #[doc = "source-name: DrawObject.ObjectFlags"]
  pub unsafe fn base_draw_object_object_flags_ptr(&self) -> *const u64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DRAW_OBJECT_OBJECT_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Decal {
  #[doc = "source-name: DrawObject.OutlineFlags"]
  pub const BASE_DRAW_OBJECT_OUTLINE_FLAGS_OFFSET: usize = 137;
  #[doc = "source-name: DrawObject.OutlineFlags"]
  pub unsafe fn base_draw_object_outline_flags_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DRAW_OBJECT_OUTLINE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Decal {
  #[doc = "source-name: DrawObject.ParentObject"]
  pub const BASE_DRAW_OBJECT_PARENT_OBJECT_OFFSET: usize = 24;
  #[doc = "source-name: DrawObject.ParentObject"]
  pub unsafe fn base_draw_object_parent_object_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::scene::Object {
    (self as *const Self as *const u8)
      .add(Self::BASE_DRAW_OBJECT_PARENT_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Decal {
  #[doc = "source-name: DrawObject.Position"]
  pub const BASE_DRAW_OBJECT_POSITION_OFFSET: usize = 80;
  #[doc = "source-name: DrawObject.Position"]
  pub unsafe fn base_draw_object_position_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DRAW_OBJECT_POSITION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Decal {
  #[doc = "source-name: DrawObject.PreviousSiblingObject"]
  pub const BASE_DRAW_OBJECT_PREVIOUS_SIBLING_OBJECT_OFFSET: usize = 32;
  #[doc = "source-name: DrawObject.PreviousSiblingObject"]
  pub unsafe fn base_draw_object_previous_sibling_object_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::scene::Object {
    (self as *const Self as *const u8)
      .add(Self::BASE_DRAW_OBJECT_PREVIOUS_SIBLING_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Decal {
  #[doc = "source-name: DrawObject.Rotation"]
  pub const BASE_DRAW_OBJECT_ROTATION_OFFSET: usize = 96;
  #[doc = "source-name: DrawObject.Rotation"]
  pub unsafe fn base_draw_object_rotation_ptr(&self) -> *const crate::native::common::math::Quaternion {
    (self as *const Self as *const u8)
      .add(Self::BASE_DRAW_OBJECT_ROTATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Decal {
  #[doc = "source-name: DrawObject.Scale"]
  pub const BASE_DRAW_OBJECT_SCALE_OFFSET: usize = 112;
  #[doc = "source-name: DrawObject.Scale"]
  pub unsafe fn base_draw_object_scale_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DRAW_OBJECT_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Decal {
  #[doc = "source-name: DrawObject.VirtualTable"]
  pub const BASE_DRAW_OBJECT_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: DrawObject.VirtualTable"]
  pub unsafe fn base_draw_object_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::scene::draw_object_members::DrawObjectVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_DRAW_OBJECT_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
