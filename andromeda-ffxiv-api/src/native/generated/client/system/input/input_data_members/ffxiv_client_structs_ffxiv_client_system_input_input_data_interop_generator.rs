// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct InputDataVirtualTable {
  pub __pad_0: [u8; 16],
  #[doc = "source-name: SetKeybind"]
  pub set_keybind: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputDataVirtualTable {
  pub const SET_KEYBIND_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.InputData),None:global::FFXIVClientStructs.FFXIV.Client.System.Input.InputId,None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.Keybind))->void";
  pub const SET_KEYBIND_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
