// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SoftKeyboardInputInterfaceVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: WriteString"]
  pub write_string: u64,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: GetInputMaxLength"]
  pub get_input_max_length: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoftKeyboardInputInterfaceVirtualTable {
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.SoftKeyboardDeviceInterface.SoftKeyboardInputInterface),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.SoftKeyboardDeviceInterface.SoftKeyboardInputInterface)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_INPUT_MAX_LENGTH_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.SoftKeyboardDeviceInterface.SoftKeyboardInputInterface))->uint";
  pub const GET_INPUT_MAX_LENGTH_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const WRITE_STRING_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.SoftKeyboardDeviceInterface.SoftKeyboardInputInterface),None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.String.Utf8String))->void";
  pub const WRITE_STRING_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
