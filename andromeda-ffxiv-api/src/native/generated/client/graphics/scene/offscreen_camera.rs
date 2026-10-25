// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct OffscreenCamera {
  pub __storage: [u8; 272]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OffscreenCamera {
  #[doc = "source-name: Camera"]
  pub const CAMERA_OFFSET: usize = 0;
  #[doc = "source-name: Camera"]
  pub unsafe fn camera(&self) -> crate::native::client::graphics::scene::Camera {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAMERA_OFFSET).cast())
  }
  #[doc = "source-name: Camera"]
  pub unsafe fn set_camera(&mut self, value: crate::native::client::graphics::scene::Camera) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CAMERA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OffscreenCamera {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::graphics::scene::offscreen_camera_members::OffscreenCameraVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::graphics::scene::offscreen_camera_members::OffscreenCameraVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OffscreenCamera {
  #[doc = "source-name: Camera.ChildObject"]
  pub const BASE_CAMERA_CHILD_OBJECT_OFFSET: usize = 48;
  #[doc = "source-name: Camera.ChildObject"]
  pub unsafe fn base_camera_child_object_ptr(&self) -> *const *mut crate::native::client::graphics::scene::Object {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_CHILD_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OffscreenCamera {
  #[doc = "source-name: Camera.Flags"]
  pub const BASE_CAMERA_FLAGS_OFFSET: usize = 240;
  #[doc = "source-name: Camera.Flags"]
  pub unsafe fn base_camera_flags_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OffscreenCamera {
  #[doc = "source-name: Camera.LookAtVector"]
  pub const BASE_CAMERA_LOOK_AT_VECTOR_OFFSET: usize = 128;
  #[doc = "source-name: Camera.LookAtVector"]
  pub unsafe fn base_camera_look_at_vector_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_LOOK_AT_VECTOR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OffscreenCamera {
  #[doc = "source-name: Camera.NextSiblingObject"]
  pub const BASE_CAMERA_NEXT_SIBLING_OBJECT_OFFSET: usize = 40;
  #[doc = "source-name: Camera.NextSiblingObject"]
  pub unsafe fn base_camera_next_sibling_object_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::scene::Object {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_NEXT_SIBLING_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OffscreenCamera {
  #[doc = "source-name: Camera.Object"]
  pub const BASE_CAMERA_OBJECT_OFFSET: usize = 0;
  #[doc = "source-name: Camera.Object"]
  pub unsafe fn base_camera_object_ptr(&self) -> *const crate::native::client::graphics::scene::Object {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OffscreenCamera {
  #[doc = "source-name: Camera.ObjectFlags"]
  pub const BASE_CAMERA_OBJECT_FLAGS_OFFSET: usize = 56;
  #[doc = "source-name: Camera.ObjectFlags"]
  pub unsafe fn base_camera_object_flags_ptr(&self) -> *const u64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_OBJECT_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OffscreenCamera {
  #[doc = "source-name: Camera.ParentObject"]
  pub const BASE_CAMERA_PARENT_OBJECT_OFFSET: usize = 24;
  #[doc = "source-name: Camera.ParentObject"]
  pub unsafe fn base_camera_parent_object_ptr(&self) -> *const *mut crate::native::client::graphics::scene::Object {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_PARENT_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OffscreenCamera {
  #[doc = "source-name: Camera.Position"]
  pub const BASE_CAMERA_POSITION_OFFSET: usize = 80;
  #[doc = "source-name: Camera.Position"]
  pub unsafe fn base_camera_position_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_POSITION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OffscreenCamera {
  #[doc = "source-name: Camera.PreviousSiblingObject"]
  pub const BASE_CAMERA_PREVIOUS_SIBLING_OBJECT_OFFSET: usize = 32;
  #[doc = "source-name: Camera.PreviousSiblingObject"]
  pub unsafe fn base_camera_previous_sibling_object_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::scene::Object {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_PREVIOUS_SIBLING_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OffscreenCamera {
  #[doc = "source-name: Camera.RenderCamera"]
  pub const BASE_CAMERA_RENDER_CAMERA_OFFSET: usize = 224;
  #[doc = "source-name: Camera.RenderCamera"]
  pub unsafe fn base_camera_render_camera_ptr(&self) -> *const *mut crate::native::client::graphics::render::Camera {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_RENDER_CAMERA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OffscreenCamera {
  #[doc = "source-name: Camera.Rotation"]
  pub const BASE_CAMERA_ROTATION_OFFSET: usize = 96;
  #[doc = "source-name: Camera.Rotation"]
  pub unsafe fn base_camera_rotation_ptr(&self) -> *const crate::native::common::math::Quaternion {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_ROTATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OffscreenCamera {
  #[doc = "source-name: Camera.Scale"]
  pub const BASE_CAMERA_SCALE_OFFSET: usize = 112;
  #[doc = "source-name: Camera.Scale"]
  pub unsafe fn base_camera_scale_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OffscreenCamera {
  #[doc = "source-name: Camera.Vector_1"]
  pub const BASE_CAMERA_VECTOR_1_OFFSET: usize = 144;
  #[doc = "source-name: Camera.Vector_1"]
  pub unsafe fn base_camera_vector_1_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_VECTOR_1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OffscreenCamera {
  #[doc = "source-name: Camera.ViewMatrix"]
  pub const BASE_CAMERA_VIEW_MATRIX_OFFSET: usize = 160;
  #[doc = "source-name: Camera.ViewMatrix"]
  pub unsafe fn base_camera_view_matrix_ptr(&self) -> *const crate::native::common::math::Matrix4x4 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_VIEW_MATRIX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OffscreenCamera {
  #[doc = "source-name: Camera.VirtualTable"]
  pub const BASE_CAMERA_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: Camera.VirtualTable"]
  pub unsafe fn base_camera_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::scene::camera_members::CameraVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
