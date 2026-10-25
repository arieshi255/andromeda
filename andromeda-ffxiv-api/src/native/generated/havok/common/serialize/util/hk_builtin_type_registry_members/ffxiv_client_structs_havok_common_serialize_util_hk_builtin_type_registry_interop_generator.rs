// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Havok.Common.Serialize.Util.hkBuiltinTypeRegistry.StaticAddressPointers: unsupported-native-kind-class
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum StaticAddressPointers {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct hkBuiltinTypeRegistryVirtualTable {
  #[doc = "source-name: VirtDtor"]
  pub virt_dtor: u64,
  pub __pad_0: [u8; 24],
  #[doc = "source-name: GetTypeInfoRegistry"]
  pub get_type_info_registry: u64,
  #[doc = "source-name: GetClassNameRegistry"]
  pub get_class_name_registry: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkBuiltinTypeRegistryVirtualTable {
  pub const GET_CLASS_NAME_REGISTRY_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.Havok.Common.Serialize.Util.hkBuiltinTypeRegistry))->pointer(global::FFXIVClientStructs.Havok.Common.Base.Reflection.Registry.hkClassNameRegistry)";
  pub const GET_CLASS_NAME_REGISTRY_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_TYPE_INFO_REGISTRY_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.Havok.Common.Serialize.Util.hkBuiltinTypeRegistry))->pointer(global::FFXIVClientStructs.Havok.Common.Base.Reflection.Registry.hkTypeInfoRegistry)";
  pub const GET_TYPE_INFO_REGISTRY_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const VIRT_DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.Havok.Common.Serialize.Util.hkBuiltinTypeRegistry),None:byte)->pointer(global::FFXIVClientStructs.Havok.Common.Base.Object.hkBaseObject)";
  pub const VIRT_DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
