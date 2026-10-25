// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkTextureResource {
  #[doc = "source-name: TexPathHash"]
  pub tex_path_hash: u32,
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  #[doc = "source-name: TexFileResourceHandle"]
  pub tex_file_resource_handle: *mut crate::native::client::system::resource::handle::TextureResourceHandle,
  #[doc = "source-name: KernelTextureObject"]
  pub kernel_texture_object: *mut crate::native::client::graphics::kernel::Texture,
  #[doc = "source-name: Count"]
  pub count: u16,
  #[doc = "source-name: Version"]
  pub version: u8,
  #[doc = "source-name: ShareCount"]
  pub share_count: u8,
  pub __tail: [u8; 4]
}
