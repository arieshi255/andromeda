// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct ColorFilterParameters {
  #[doc = "source-name: _matrix"]
  pub _matrix: [crate::native::common::math::Vector4; 3],
  #[doc = "source-name: _darkMatrix"]
  pub _dark_matrix: [crate::native::common::math::Vector4; 3],
  #[doc = "source-name: DarkParameters"]
  pub dark_parameters: crate::native::interop::framework::Vector3,
  #[doc = "source-name: Strength"]
  pub strength: f32
}
