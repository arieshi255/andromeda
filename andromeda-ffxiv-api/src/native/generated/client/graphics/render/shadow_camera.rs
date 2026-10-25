// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ShadowCamera {
  pub __storage: [u8; 688]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShadowCamera {
  #[doc = "source-name: Camera"]
  pub const CAMERA_OFFSET: usize = 0;
  #[doc = "source-name: Camera"]
  pub unsafe fn camera(&self) -> crate::native::client::graphics::render::Camera {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAMERA_OFFSET).cast())
  }
  #[doc = "source-name: Camera"]
  pub unsafe fn set_camera(&mut self, value: crate::native::client::graphics::render::Camera) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CAMERA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShadowCamera {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::graphics::render::shadow_camera_members::ShadowCameraVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::graphics::render::shadow_camera_members::ShadowCameraVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShadowCamera {
  #[doc = "source-name: Camera.AspectRatio"]
  pub const BASE_CAMERA_ASPECT_RATIO_OFFSET: usize = 496;
  #[doc = "source-name: Camera.AspectRatio"]
  pub unsafe fn base_camera_aspect_ratio_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_ASPECT_RATIO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShadowCamera {
  #[doc = "source-name: Camera.FarPlane"]
  pub const BASE_CAMERA_FAR_PLANE_OFFSET: usize = 504;
  #[doc = "source-name: Camera.FarPlane"]
  pub unsafe fn base_camera_far_plane_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_FAR_PLANE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShadowCamera {
  #[doc = "source-name: Camera.FiniteFarPlane"]
  pub const BASE_CAMERA_FINITE_FAR_PLANE_OFFSET: usize = 516;
  #[doc = "source-name: Camera.FiniteFarPlane"]
  pub unsafe fn base_camera_finite_far_plane_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_FINITE_FAR_PLANE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShadowCamera {
  #[doc = "source-name: Camera.FoV"]
  pub const BASE_CAMERA_FO_V_OFFSET: usize = 488;
  #[doc = "source-name: Camera.FoV"]
  pub unsafe fn base_camera_fo_v_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_FO_V_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShadowCamera {
  #[doc = "source-name: Camera.FoV_2"]
  pub const BASE_CAMERA_FO_V_2_OFFSET: usize = 492;
  #[doc = "source-name: Camera.FoV_2"]
  pub unsafe fn base_camera_fo_v_2_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_FO_V_2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShadowCamera {
  #[doc = "source-name: Camera.IsOrtho"]
  pub const BASE_CAMERA_IS_ORTHO_OFFSET: usize = 512;
  #[doc = "source-name: Camera.IsOrtho"]
  pub unsafe fn base_camera_is_ortho_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_IS_ORTHO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShadowCamera {
  #[doc = "source-name: Camera.NearPlane"]
  pub const BASE_CAMERA_NEAR_PLANE_OFFSET: usize = 500;
  #[doc = "source-name: Camera.NearPlane"]
  pub unsafe fn base_camera_near_plane_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_NEAR_PLANE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShadowCamera {
  #[doc = "source-name: Camera.Origin"]
  pub const BASE_CAMERA_ORIGIN_OFFSET: usize = 144;
  #[doc = "source-name: Camera.Origin"]
  pub unsafe fn base_camera_origin_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_ORIGIN_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShadowCamera {
  #[doc = "source-name: Camera.OrthoHeight"]
  pub const BASE_CAMERA_ORTHO_HEIGHT_OFFSET: usize = 508;
  #[doc = "source-name: Camera.OrthoHeight"]
  pub unsafe fn base_camera_ortho_height_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_ORTHO_HEIGHT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShadowCamera {
  #[doc = "source-name: Camera.ProjectionMatrix"]
  pub const BASE_CAMERA_PROJECTION_MATRIX_OFFSET: usize = 416;
  #[doc = "source-name: Camera.ProjectionMatrix"]
  pub unsafe fn base_camera_projection_matrix_ptr(&self) -> *const crate::native::common::math::Matrix4x4 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_PROJECTION_MATRIX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShadowCamera {
  #[doc = "source-name: Camera.ProjectionMatrix2"]
  pub const BASE_CAMERA_PROJECTION_MATRIX2_OFFSET: usize = 80;
  #[doc = "source-name: Camera.ProjectionMatrix2"]
  pub unsafe fn base_camera_projection_matrix2_ptr(&self) -> *const crate::native::common::math::Matrix4x4 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_PROJECTION_MATRIX2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShadowCamera {
  #[doc = "source-name: Camera.RefCount"]
  pub const BASE_CAMERA_REF_COUNT_OFFSET: usize = 8;
  #[doc = "source-name: Camera.RefCount"]
  pub unsafe fn base_camera_ref_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_REF_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShadowCamera {
  #[doc = "source-name: Camera.ReferencedClassBase"]
  pub const BASE_CAMERA_REFERENCED_CLASS_BASE_OFFSET: usize = 0;
  #[doc = "source-name: Camera.ReferencedClassBase"]
  pub unsafe fn base_camera_referenced_class_base_ptr(
    &self
  ) -> *const crate::native::client::graphics::ReferencedClassBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_REFERENCED_CLASS_BASE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShadowCamera {
  #[doc = "source-name: Camera.StandardZ"]
  pub const BASE_CAMERA_STANDARD_Z_OFFSET: usize = 515;
  #[doc = "source-name: Camera.StandardZ"]
  pub unsafe fn base_camera_standard_z_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_STANDARD_Z_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShadowCamera {
  #[doc = "source-name: Camera.ViewMatrix"]
  pub const BASE_CAMERA_VIEW_MATRIX_OFFSET: usize = 16;
  #[doc = "source-name: Camera.ViewMatrix"]
  pub unsafe fn base_camera_view_matrix_ptr(&self) -> *const crate::native::common::math::Matrix4x4 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_VIEW_MATRIX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShadowCamera {
  #[doc = "source-name: Camera.VirtualTable"]
  pub const BASE_CAMERA_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: Camera.VirtualTable"]
  pub unsafe fn base_camera_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::render::camera_members::CameraVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
