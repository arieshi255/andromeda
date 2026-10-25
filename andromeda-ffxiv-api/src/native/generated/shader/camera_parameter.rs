// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct CameraParameter {
  #[doc = "source-name: ViewMatrixX"]
  pub view_matrix_x: crate::native::common::math::Vector4,
  #[doc = "source-name: ViewMatrixY"]
  pub view_matrix_y: crate::native::common::math::Vector4,
  #[doc = "source-name: ViewMatrixZ"]
  pub view_matrix_z: crate::native::common::math::Vector4,
  #[doc = "source-name: InverseViewMatrixX"]
  pub inverse_view_matrix_x: crate::native::common::math::Vector4,
  #[doc = "source-name: InverseViewMatrixY"]
  pub inverse_view_matrix_y: crate::native::common::math::Vector4,
  #[doc = "source-name: InverseViewMatrixZ"]
  pub inverse_view_matrix_z: crate::native::common::math::Vector4,
  #[doc = "source-name: ViewProjectionMatrix"]
  pub view_projection_matrix: crate::native::common::math::Matrix4x4,
  #[doc = "source-name: InverseViewProjectionMatrix"]
  pub inverse_view_projection_matrix: crate::native::common::math::Matrix4x4,
  #[doc = "source-name: InverseProjectionMatrix"]
  pub inverse_projection_matrix: crate::native::common::math::Matrix4x4,
  #[doc = "source-name: ProjectionMatrix"]
  pub projection_matrix: crate::native::common::math::Matrix4x4,
  #[doc = "source-name: MainViewToProjectionMatrix"]
  pub main_view_to_projection_matrix: crate::native::common::math::Matrix4x4,
  #[doc = "source-name: EyePosition"]
  pub eye_position: crate::native::common::math::Vector3,
  #[doc = "source-name: LookAtVector"]
  pub look_at_vector: crate::native::common::math::Vector3
}
