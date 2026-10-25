// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct InputCodeModifiedInterfaceVirtualTable {
  #[doc = "source-name: OnInputCodeModified"]
  pub on_input_code_modified: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputCodeModifiedInterfaceVirtualTable {
  pub const ON_INPUT_CODE_MODIFIED_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.InputData.InputCodeModifiedInterface),None:global::FFXIVClientStructs.FFXIV.Client.System.Input.InputId,None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.Keybind))->void";
  pub const ON_INPUT_CODE_MODIFIED_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
