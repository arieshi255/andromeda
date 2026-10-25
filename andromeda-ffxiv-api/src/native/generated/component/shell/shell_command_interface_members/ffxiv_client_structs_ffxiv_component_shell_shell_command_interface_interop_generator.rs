// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ShellCommandInterfaceVirtualTable {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: ExecuteCommand"]
  pub execute_command: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShellCommandInterfaceVirtualTable {
  pub const EXECUTE_COMMAND_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.Shell.ShellCommandInterface),None:pointer(global::FFXIVClientStructs.FFXIV.Component.Shell.ShellCommandInterface.CommandContext),None:pointer(void))->int";
  pub const EXECUTE_COMMAND_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
