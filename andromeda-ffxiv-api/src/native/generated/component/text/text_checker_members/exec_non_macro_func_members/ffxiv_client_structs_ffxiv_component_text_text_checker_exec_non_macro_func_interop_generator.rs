// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ExecNonMacroFuncVirtualTable {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: ProcessString"]
  pub process_string: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExecNonMacroFuncVirtualTable {
  pub const PROCESS_STRING_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.Text.TextChecker.ExecNonMacroFunc),None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.String.Utf8String))->pointer(global::FFXIVClientStructs.FFXIV.Client.System.String.Utf8String)";
  pub const PROCESS_STRING_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
