// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkTextInputEventInterfaceVirtualTable {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: UpdateTextSelection"]
  pub update_text_selection: u64,
  pub __pad_1: [u8; 16],
  #[doc = "source-name: GetOwnerNode"]
  pub get_owner_node: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextInputEventInterfaceVirtualTable {
  pub const GET_OWNER_NODE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkTextInput.AtkTextInputEventInterface))->pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode)";
  pub const GET_OWNER_NODE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_TEXT_SELECTION_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkTextInput.AtkTextInputEventInterface),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkTextInput.TextSelectionInfo))->void";
  pub const UPDATE_TEXT_SELECTION_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
