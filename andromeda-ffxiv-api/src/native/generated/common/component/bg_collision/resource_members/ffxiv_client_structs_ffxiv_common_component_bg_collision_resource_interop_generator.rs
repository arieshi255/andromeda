// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ResourceVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: GetPath"]
  pub get_path: u64,
  #[doc = "source-name: LoadSucceeded"]
  pub load_succeeded: u64,
  #[doc = "source-name: LoadFailed"]
  pub load_failed: u64,
  #[doc = "source-name: GetData"]
  pub get_data: u64,
  #[doc = "source-name: GetSize"]
  pub get_size: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ResourceVirtualTable {
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Resource),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Resource)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_DATA_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Resource))->pointer(byte)";
  pub const GET_DATA_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_PATH_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Resource))->global::InteropGenerator.Runtime.CStringPointer";
  pub const GET_PATH_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_SIZE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Resource))->uint";
  pub const GET_SIZE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const LOAD_FAILED_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Resource))->bool";
  pub const LOAD_FAILED_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const LOAD_SUCCEEDED_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Resource))->bool";
  pub const LOAD_SUCCEEDED_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
