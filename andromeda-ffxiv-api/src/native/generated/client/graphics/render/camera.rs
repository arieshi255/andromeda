// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Camera {
  pub __storage: [u8; 656]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: AspectRatio"]
  pub const ASPECT_RATIO_OFFSET: usize = 496;
  #[doc = "source-name: AspectRatio"]
  pub unsafe fn aspect_ratio(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ASPECT_RATIO_OFFSET).cast())
  }
  #[doc = "source-name: AspectRatio"]
  pub unsafe fn set_aspect_ratio(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ASPECT_RATIO_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: FarPlane"]
  pub const FAR_PLANE_OFFSET: usize = 504;
  #[doc = "source-name: FarPlane"]
  pub unsafe fn far_plane(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FAR_PLANE_OFFSET).cast())
  }
  #[doc = "source-name: FarPlane"]
  pub unsafe fn set_far_plane(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FAR_PLANE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: FiniteFarPlane"]
  pub const FINITE_FAR_PLANE_OFFSET: usize = 516;
  #[doc = "source-name: FiniteFarPlane"]
  pub unsafe fn finite_far_plane(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FINITE_FAR_PLANE_OFFSET).cast())
  }
  #[doc = "source-name: FiniteFarPlane"]
  pub unsafe fn set_finite_far_plane(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FINITE_FAR_PLANE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: FoV"]
  pub const FO_V_OFFSET: usize = 488;
  #[doc = "source-name: FoV"]
  pub unsafe fn fo_v(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FO_V_OFFSET).cast())
  }
  #[doc = "source-name: FoV"]
  pub unsafe fn set_fo_v(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FO_V_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: FoV_2"]
  pub const FO_V_2_OFFSET: usize = 492;
  #[doc = "source-name: FoV_2"]
  pub unsafe fn fo_v_2(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FO_V_2_OFFSET).cast())
  }
  #[doc = "source-name: FoV_2"]
  pub unsafe fn set_fo_v_2(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FO_V_2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: IsOrtho"]
  pub const IS_ORTHO_OFFSET: usize = 512;
  #[doc = "source-name: IsOrtho"]
  pub unsafe fn is_ortho(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_ORTHO_OFFSET).cast())
  }
  #[doc = "source-name: IsOrtho"]
  pub unsafe fn set_is_ortho(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IS_ORTHO_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: NearPlane"]
  pub const NEAR_PLANE_OFFSET: usize = 500;
  #[doc = "source-name: NearPlane"]
  pub unsafe fn near_plane(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NEAR_PLANE_OFFSET).cast())
  }
  #[doc = "source-name: NearPlane"]
  pub unsafe fn set_near_plane(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NEAR_PLANE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: Origin"]
  pub const ORIGIN_OFFSET: usize = 144;
  #[doc = "source-name: Origin"]
  pub unsafe fn origin(&self) -> crate::native::common::math::Vector3 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ORIGIN_OFFSET).cast())
  }
  #[doc = "source-name: Origin"]
  pub unsafe fn set_origin(&mut self, value: crate::native::common::math::Vector3) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ORIGIN_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: OrthoHeight"]
  pub const ORTHO_HEIGHT_OFFSET: usize = 508;
  #[doc = "source-name: OrthoHeight"]
  pub unsafe fn ortho_height(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ORTHO_HEIGHT_OFFSET).cast())
  }
  #[doc = "source-name: OrthoHeight"]
  pub unsafe fn set_ortho_height(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ORTHO_HEIGHT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: ProjectionMatrix"]
  pub const PROJECTION_MATRIX_OFFSET: usize = 416;
  #[doc = "source-name: ProjectionMatrix"]
  pub unsafe fn projection_matrix(&self) -> crate::native::common::math::Matrix4x4 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PROJECTION_MATRIX_OFFSET).cast())
  }
  #[doc = "source-name: ProjectionMatrix"]
  pub unsafe fn set_projection_matrix(&mut self, value: crate::native::common::math::Matrix4x4) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PROJECTION_MATRIX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: ProjectionMatrix2"]
  pub const PROJECTION_MATRIX2_OFFSET: usize = 80;
  #[doc = "source-name: ProjectionMatrix2"]
  pub unsafe fn projection_matrix2(&self) -> crate::native::common::math::Matrix4x4 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PROJECTION_MATRIX2_OFFSET).cast())
  }
  #[doc = "source-name: ProjectionMatrix2"]
  pub unsafe fn set_projection_matrix2(&mut self, value: crate::native::common::math::Matrix4x4) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PROJECTION_MATRIX2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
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
impl Camera {
  #[doc = "source-name: StandardZ"]
  pub const STANDARD_Z_OFFSET: usize = 515;
  #[doc = "source-name: StandardZ"]
  pub unsafe fn standard_z(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STANDARD_Z_OFFSET).cast())
  }
  #[doc = "source-name: StandardZ"]
  pub unsafe fn set_standard_z(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STANDARD_Z_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: ViewMatrix"]
  pub const VIEW_MATRIX_OFFSET: usize = 16;
  #[doc = "source-name: ViewMatrix"]
  pub unsafe fn view_matrix(&self) -> crate::native::common::math::Matrix4x4 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIEW_MATRIX_OFFSET).cast())
  }
  #[doc = "source-name: ViewMatrix"]
  pub unsafe fn set_view_matrix(&mut self, value: crate::native::common::math::Matrix4x4) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::VIEW_MATRIX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::graphics::render::camera_members::CameraVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::graphics::render::camera_members::CameraVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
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
impl Camera {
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
