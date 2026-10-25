// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct EnvState {
  pub __pad_0: [u8; 300],
  #[doc = "source-name: Rain"]
  pub rain: f32,
  pub __pad_1: [u8; 244],
  #[doc = "source-name: ColorFilter"]
  pub color_filter: crate::native::client::graphics::environment::EnvColorFilterParameters,
  pub __tail: [u8; 120]
}
