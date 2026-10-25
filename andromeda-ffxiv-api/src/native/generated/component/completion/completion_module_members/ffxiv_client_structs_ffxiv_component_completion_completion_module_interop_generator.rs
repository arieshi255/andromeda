// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CompletionModuleVirtualTable {
  pub __pad_0: [u8; 40],
  #[doc = "source-name: GetSelection"]
  pub get_selection: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CompletionModuleVirtualTable {
  pub const GET_SELECTION_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.Completion.CompletionModule),None:pointer(global::FFXIVClientStructs.FFXIV.Component.Completion.CategoryData.CompletionDataStruct),None:int,None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.String.Utf8String),None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.String.Utf8String))->int";
  pub const GET_SELECTION_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
