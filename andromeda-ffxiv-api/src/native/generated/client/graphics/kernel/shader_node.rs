// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ShaderNode {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: OwnerPackage"]
  pub owner_package: *mut crate::native::client::graphics::kernel::ShaderPackage,
  #[doc = "source-name: PassNum"]
  pub pass_num: u32,
  #[doc = "source-name: _passIndices"]
  pub _pass_indices: [u8; 16],
  pub __pad_1: [u8; 4],
  #[doc = "source-name: Passes"]
  pub passes: *mut crate::native::client::graphics::kernel::shader_node_members::ShaderPass,
  #[doc = "source-name: ShaderKeys"]
  pub shader_keys: *mut u32
}
