// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TextureEntry {
  #[doc = "source-name: Id"]
  pub id: u32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: SamplerFlags"]
  pub sampler_flags: u32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: Texture"]
  pub texture: *mut crate::native::client::system::resource::handle::TextureResourceHandle
}
