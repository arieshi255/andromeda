// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MouseDeviceVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: Initialize"]
  pub initialize: u64,
  #[doc = "source-name: Update"]
  pub update: u64,
  #[doc = "source-name: Deinitialize"]
  pub deinitialize: u64,
  #[doc = "source-name: GetData"]
  pub get_data: u64,
  #[doc = "source-name: ResetState"]
  pub reset_state: u64,
  #[doc = "source-name: SetAcquired"]
  pub set_acquired: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MouseDeviceVirtualTable {
  pub const DEINITIALIZE_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.MouseDevice))->void";
  pub const DEINITIALIZE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.MouseDevice),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.MouseDeviceInterface)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_DATA_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.MouseDevice))->pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.CursorInputData)";
  pub const GET_DATA_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const INITIALIZE_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.MouseDevice))->bool";
  pub const INITIALIZE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RESET_STATE_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.MouseDevice))->void";
  pub const RESET_STATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_ACQUIRED_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.MouseDevice),None:bool)->void";
  pub const SET_ACQUIRED_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.MouseDevice),None:float)->void";
  pub const UPDATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
