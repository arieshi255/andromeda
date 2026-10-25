// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct EnvSpace {
  pub __storage: [u8; 240]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnvSpace {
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
impl EnvSpace {
  #[doc = "source-name: EnvLocation"]
  pub const ENV_LOCATION_OFFSET: usize = 176;
  #[doc = "source-name: EnvLocation"]
  pub unsafe fn env_location(&self) -> *mut crate::native::client::graphics::scene::EnvLocation {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENV_LOCATION_OFFSET).cast())
  }
  #[doc = "source-name: EnvLocation"]
  pub unsafe fn set_env_location(&mut self, value: *mut crate::native::client::graphics::scene::EnvLocation) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ENV_LOCATION_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnvSpace {
  #[doc = "source-name: EnvSetResourceHandle"]
  pub const ENV_SET_RESOURCE_HANDLE_OFFSET: usize = 144;
  #[doc = "source-name: EnvSetResourceHandle"]
  pub unsafe fn env_set_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::EnvSetResourceHandle {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENV_SET_RESOURCE_HANDLE_OFFSET).cast())
  }
  #[doc = "source-name: EnvSetResourceHandle"]
  pub unsafe fn set_env_set_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::EnvSetResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ENV_SET_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnvSpace {
  #[doc = "source-name: SoundSetResourceHandle"]
  pub const SOUND_SET_RESOURCE_HANDLE_OFFSET: usize = 152;
  #[doc = "source-name: SoundSetResourceHandle"]
  pub unsafe fn sound_set_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::SoundSetResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SOUND_SET_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SoundSetResourceHandle"]
  pub unsafe fn set_sound_set_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::SoundSetResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SOUND_SET_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnvSpace {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::graphics::scene::env_space_members::EnvSpaceVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::graphics::scene::env_space_members::EnvSpaceVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnvSpace {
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
impl EnvSpace {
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
impl EnvSpace {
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
impl EnvSpace {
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
impl EnvSpace {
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
impl EnvSpace {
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
impl EnvSpace {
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
impl EnvSpace {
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
impl EnvSpace {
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
impl EnvSpace {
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
impl EnvSpace {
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
impl EnvSpace {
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
