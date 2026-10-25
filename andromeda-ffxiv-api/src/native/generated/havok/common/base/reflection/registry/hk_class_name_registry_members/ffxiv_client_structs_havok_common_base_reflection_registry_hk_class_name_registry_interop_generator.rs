// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct hkClassNameRegistryVirtualTable {
  #[doc = "source-name: VirtDtor"]
  pub virt_dtor: u64,
  pub __pad_0: [u8; 32],
  #[doc = "source-name: GetClassByName"]
  pub get_class_by_name: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkClassNameRegistryVirtualTable {
  pub const GET_CLASS_BY_NAME_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.Havok.Common.Base.Reflection.Registry.hkClassNameRegistry),None:global::InteropGenerator.Runtime.CStringPointer)->pointer(global::FFXIVClientStructs.Havok.Common.Base.Reflection.hkClass)";
  pub const GET_CLASS_BY_NAME_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const VIRT_DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.Havok.Common.Base.Reflection.Registry.hkClassNameRegistry),None:byte)->pointer(global::FFXIVClientStructs.Havok.Common.Base.Object.hkBaseObject)";
  pub const VIRT_DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
