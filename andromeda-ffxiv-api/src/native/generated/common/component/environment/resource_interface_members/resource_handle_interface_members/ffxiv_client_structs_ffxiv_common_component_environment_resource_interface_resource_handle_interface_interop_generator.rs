// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ResourceHandleInterfaceVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: GetPath"]
  pub get_path: u64,
  #[doc = "source-name: IsLoadSucceed"]
  pub is_load_succeed: u64,
  #[doc = "source-name: IsLoadFail"]
  pub is_load_fail: u64,
  #[doc = "source-name: GetData"]
  pub get_data: u64,
  #[doc = "source-name: GetSize"]
  pub get_size: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ResourceHandleInterfaceVirtualTable {
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.Environment.ResourceInterface.ResourceHandleInterface),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Common.Component.Environment.ResourceInterface.ResourceHandleInterface)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_DATA_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.Environment.ResourceInterface.ResourceHandleInterface))->pointer(byte)";
  pub const GET_DATA_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_PATH_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.Environment.ResourceInterface.ResourceHandleInterface))->global::InteropGenerator.Runtime.CStringPointer";
  pub const GET_PATH_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_SIZE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.Environment.ResourceInterface.ResourceHandleInterface))->uint";
  pub const GET_SIZE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_LOAD_FAIL_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.Environment.ResourceInterface.ResourceHandleInterface))->bool";
  pub const IS_LOAD_FAIL_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_LOAD_SUCCEED_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.Environment.ResourceInterface.ResourceHandleInterface))->bool";
  pub const IS_LOAD_SUCCEED_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
