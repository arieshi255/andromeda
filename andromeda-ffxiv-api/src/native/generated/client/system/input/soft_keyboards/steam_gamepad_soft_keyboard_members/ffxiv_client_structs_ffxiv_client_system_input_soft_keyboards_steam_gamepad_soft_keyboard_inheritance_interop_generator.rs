// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SteamGamepadSoftKeyboardVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: Enable"]
  pub enable: u64,
  #[doc = "source-name: DumpInput"]
  pub dump_input: u64,
  #[doc = "source-name: Disable"]
  pub disable: u64,
  #[doc = "source-name: IsEnabled"]
  pub is_enabled: u64,
  #[doc = "source-name: OpenSoftKeyboard"]
  pub open_soft_keyboard: u64,
  #[doc = "source-name: CloseSoftKeyboard"]
  pub close_soft_keyboard: u64,
  #[doc = "source-name: IsSoftKeyboardOpen"]
  pub is_soft_keyboard_open: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SteamGamepadSoftKeyboardVirtualTable {
  pub const CLOSE_SOFT_KEYBOARD_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.SoftKeyboards.SteamGamepadSoftKeyboard))->void";
  pub const CLOSE_SOFT_KEYBOARD_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DISABLE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.SoftKeyboards.SteamGamepadSoftKeyboard))->void";
  pub const DISABLE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.SoftKeyboards.SteamGamepadSoftKeyboard),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.SoftKeyboardDeviceInterface)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DUMP_INPUT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.SoftKeyboards.SteamGamepadSoftKeyboard))->void";
  pub const DUMP_INPUT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ENABLE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.SoftKeyboards.SteamGamepadSoftKeyboard))->bool";
  pub const ENABLE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_ENABLED_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.SoftKeyboards.SteamGamepadSoftKeyboard))->bool";
  pub const IS_ENABLED_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_SOFT_KEYBOARD_OPEN_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.SoftKeyboards.SteamGamepadSoftKeyboard))->bool";
  pub const IS_SOFT_KEYBOARD_OPEN_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const OPEN_SOFT_KEYBOARD_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.SoftKeyboards.SteamGamepadSoftKeyboard),None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.SoftKeyboardDeviceInterface.SoftKeyboardInputInterface))->bool";
  pub const OPEN_SOFT_KEYBOARD_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
