// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct EquipmentDeformerParameterResourceHandleVirtualTable {
  pub __pad_0: [u8; 48],
  #[doc = "source-name: GetUserData"]
  pub get_user_data: u64,
  pub __pad_1: [u8; 64],
  #[doc = "source-name: GetHandleSize"]
  pub get_handle_size: u64,
  pub __pad_2: [u8; 8],
  #[doc = "source-name: GetLength"]
  pub get_length: u64,
  pub __pad_3: [u8; 8],
  #[doc = "source-name: GetBlobAlignment"]
  pub get_blob_alignment: u64,
  pub __pad_4: [u8; 24],
  #[doc = "source-name: GetData"]
  pub get_data: u64,
  pub __pad_5: [u8; 8],
  #[doc = "source-name: Close"]
  pub close: u64,
  pub __pad_6: [u8; 40],
  #[doc = "source-name: LoadIntoKernel"]
  pub load_into_kernel: u64,
  #[doc = "source-name: Read"]
  pub read: u64,
  #[doc = "source-name: Load"]
  pub load: u64,
  #[doc = "source-name: Reread"]
  pub reread: u64,
  pub __pad_7: [u8; 40],
  #[doc = "source-name: LoadDependentResources"]
  pub load_dependent_resources: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EquipmentDeformerParameterResourceHandleVirtualTable {
  pub const CLOSE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.EquipmentDeformerParameterResourceHandle))->void";
  pub const CLOSE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_BLOB_ALIGNMENT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.EquipmentDeformerParameterResourceHandle))->ulong";
  pub const GET_BLOB_ALIGNMENT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_DATA_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.EquipmentDeformerParameterResourceHandle))->pointer(byte)";
  pub const GET_DATA_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_HANDLE_SIZE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.EquipmentDeformerParameterResourceHandle))->ulong";
  pub const GET_HANDLE_SIZE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_LENGTH_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.EquipmentDeformerParameterResourceHandle))->ulong";
  pub const GET_LENGTH_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_USER_DATA_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.EquipmentDeformerParameterResourceHandle))->byte";
  pub const GET_USER_DATA_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const LOAD_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.EquipmentDeformerParameterResourceHandle),None:pointer(void),None:byte)->byte";
  pub const LOAD_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const LOAD_DEPENDENT_RESOURCES_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.EquipmentDeformerParameterResourceHandle),None:byte)->byte";
  pub const LOAD_DEPENDENT_RESOURCES_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const LOAD_INTO_KERNEL_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.EquipmentDeformerParameterResourceHandle))->bool";
  pub const LOAD_INTO_KERNEL_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const READ_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.EquipmentDeformerParameterResourceHandle),None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.File.FileDescriptor),None:bool)->byte";
  pub const READ_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const REREAD_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.EquipmentDeformerParameterResourceHandle),None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.File.FileDescriptor),None:bool)->byte";
  pub const REREAD_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
