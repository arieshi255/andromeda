// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct Light {
  #[doc = "source-name: IsEnabled"]
  pub is_enabled: u8,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: Red"]
  pub red: f32,
  #[doc = "source-name: Green"]
  pub green: f32,
  #[doc = "source-name: Blue"]
  pub blue: f32,
  #[doc = "source-name: Type"]
  pub type_: u32,
  pub __pad_1: [u8; 12],
  #[doc = "source-name: Position"]
  pub position: crate::native::common::math::Vector4
}
