// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct hkResourceVirtualTable {
  #[doc = "source-name: VirtDtor"]
  pub virt_dtor: u64,
  pub __pad_0: [u8; 48],
  #[doc = "source-name: GetContentsPointer"]
  pub get_contents_pointer: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkResourceVirtualTable {
  pub const GET_CONTENTS_POINTER_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.Havok.Common.Serialize.Resource.hkResource),None:global::InteropGenerator.Runtime.CStringPointer,None:pointer(global::FFXIVClientStructs.Havok.Common.Base.Reflection.Registry.hkTypeInfoRegistry))->pointer(void)";
  pub const GET_CONTENTS_POINTER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const VIRT_DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.Havok.Common.Serialize.Resource.hkResource),None:byte)->pointer(global::FFXIVClientStructs.Havok.Common.Base.Object.hkBaseObject)";
  pub const VIRT_DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
