// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct CameraLight {
  #[doc = "source-name: DiffuseSpecular"]
  pub diffuse_specular: crate::native::common::math::Vector4,
  #[doc = "source-name: Rim"]
  pub rim: crate::native::common::math::Vector4
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct InstanceParameter {
  #[doc = "source-name: MulColor"]
  pub mul_color: crate::native::common::math::Vector4,
  #[doc = "source-name: EnvParameter"]
  pub env_parameter: crate::native::common::math::Vector4,
  #[doc = "source-name: CameraLight"]
  pub camera_light: crate::native::shader::CameraLight,
  #[doc = "source-name: Wetness"]
  pub wetness: crate::native::common::math::Vector4
}
