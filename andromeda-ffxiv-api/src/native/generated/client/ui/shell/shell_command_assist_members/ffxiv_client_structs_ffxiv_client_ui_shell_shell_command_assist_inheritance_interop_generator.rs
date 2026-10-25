// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ShellCommandAssistVirtualTable {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: ExecuteCommand"]
  pub execute_command: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShellCommandAssistVirtualTable {
  pub const EXECUTE_COMMAND_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Shell.ShellCommandAssist),None:pointer(global::FFXIVClientStructs.FFXIV.Component.Shell.ShellCommandInterface.CommandContext),None:pointer(void))->int";
  pub const EXECUTE_COMMAND_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
