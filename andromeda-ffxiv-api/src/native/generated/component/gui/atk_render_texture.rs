// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkRenderTexture {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: Texture"]
  pub texture: *mut crate::native::client::graphics::kernel::Texture,
  #[doc = "source-name: TextureScale"]
  pub texture_scale: u8,
  pub __tail: [u8; 7]
}
