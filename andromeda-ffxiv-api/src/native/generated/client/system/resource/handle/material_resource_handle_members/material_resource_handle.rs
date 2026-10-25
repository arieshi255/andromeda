// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct AttributeSetEntry {
  #[doc = "source-name: NameOffset"]
  pub name_offset: u16,
  #[doc = "source-name: Index"]
  pub index: u16
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TextureEntry {
  #[doc = "source-name: TextureResourceHandle"]
  pub texture_resource_handle: *mut crate::native::client::system::resource::handle::TextureResourceHandle,
  #[doc = "source-name: PathOffset"]
  pub path_offset: u16,
  #[doc = "source-name: Flags"]
  pub flags: u16,
  pub __tail: [u8; 4]
}
