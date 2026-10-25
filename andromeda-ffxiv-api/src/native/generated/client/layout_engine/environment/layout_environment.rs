// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LayoutEnvironment {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: LayoutManager"]
  pub layout_manager: *mut crate::native::client::layout_engine::LayoutManager,
  #[doc = "source-name: GraphicsEnvironment"]
  pub graphics_environment: *mut crate::native::client::graphics::scene::EnvScene,
  #[doc = "source-name: Unk18"]
  pub unk18: *mut core::ffi::c_void,
  pub __tail: [u8; 8]
}
