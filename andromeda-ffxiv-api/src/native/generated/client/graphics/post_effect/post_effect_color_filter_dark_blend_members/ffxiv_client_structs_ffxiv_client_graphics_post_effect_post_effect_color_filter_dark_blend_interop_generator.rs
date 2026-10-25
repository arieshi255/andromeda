// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PostEffectColorFilterDarkBlendVirtualTable {
  pub __pad_0: [u8; 24],
  #[doc = "source-name: Resolve"]
  pub resolve: u64,
  #[doc = "source-name: IsValid"]
  pub is_valid: u64,
  #[doc = "source-name: Draw"]
  pub draw: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectColorFilterDarkBlendVirtualTable {
  pub const DRAW_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.PostEffect.PostEffectColorFilterDarkBlend))->void";
  pub const DRAW_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_VALID_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.PostEffect.PostEffectColorFilterDarkBlend))->bool";
  pub const IS_VALID_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RESOLVE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.PostEffect.PostEffectColorFilterDarkBlend))->bool";
  pub const RESOLVE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
