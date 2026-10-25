// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PostEffectChain {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: Parts"]
  pub parts: *mut *mut crate::native::client::graphics::post_effect::PostEffectPart,
  #[doc = "source-name: PartCount"]
  pub part_count: u32,
  pub __pad_1: [u8; 12],
  #[doc = "source-name: CommonParameterIndex"]
  pub common_parameter_index: u32,
  pub __pad_2: [u8; 4],
  #[doc = "source-name: CommonBuffer"]
  pub common_buffer: *mut crate::native::client::graphics::kernel::ConstantBuffer,
  #[doc = "source-name: Scale"]
  pub scale: f32,
  #[doc = "source-name: EnabledPartMask"]
  pub enabled_part_mask: u32
}
