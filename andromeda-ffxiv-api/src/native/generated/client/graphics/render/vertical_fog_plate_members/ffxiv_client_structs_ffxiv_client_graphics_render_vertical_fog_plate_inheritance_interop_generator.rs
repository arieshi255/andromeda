// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct VerticalFogPlateVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: Cleanup"]
  pub cleanup: u64,
  #[doc = "source-name: IncRef"]
  pub inc_ref: u64,
  #[doc = "source-name: DecRef"]
  pub dec_ref: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VerticalFogPlateVirtualTable {
  pub const CLEANUP_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Render.VerticalFogPlate))->void";
  pub const CLEANUP_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DEC_REF_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Render.VerticalFogPlate))->int";
  pub const DEC_REF_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Render.VerticalFogPlate),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.ReferencedClassBase)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const INC_REF_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Render.VerticalFogPlate))->int";
  pub const INC_REF_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
