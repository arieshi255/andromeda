// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PronounModuleVirtualTable {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: ProcessString"]
  pub process_string: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PronounModuleVirtualTable {
  pub const PROCESS_STRING_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.PronounModule),None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.String.Utf8String),None:bool,None:int)->pointer(global::FFXIVClientStructs.FFXIV.Client.System.String.Utf8String)";
  pub const PROCESS_STRING_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
