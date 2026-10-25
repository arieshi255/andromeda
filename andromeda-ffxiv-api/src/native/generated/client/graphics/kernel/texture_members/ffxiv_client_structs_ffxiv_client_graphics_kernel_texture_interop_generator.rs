// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TextureVirtualTable {
  pub __pad_0: [u8; 16],
  #[doc = "source-name: IncRef"]
  pub inc_ref: u64,
  #[doc = "source-name: DecRef"]
  pub dec_ref: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureVirtualTable {
  pub const DEC_REF_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Texture))->void";
  pub const DEC_REF_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const INC_REF_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Texture))->void";
  pub const INC_REF_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
