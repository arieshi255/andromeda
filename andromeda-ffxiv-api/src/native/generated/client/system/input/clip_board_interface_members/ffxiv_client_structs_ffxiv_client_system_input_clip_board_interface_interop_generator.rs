// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ClipBoardInterfaceVirtualTable {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: WriteToSystemClipboard"]
  pub write_to_system_clipboard: u64,
  #[doc = "source-name: GetSystemClipboardText"]
  pub get_system_clipboard_text: u64,
  #[doc = "source-name: SetCopyStagingText"]
  pub set_copy_staging_text: u64,
  #[doc = "source-name: ApplyCopyStagingText"]
  pub apply_copy_staging_text: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClipBoardInterfaceVirtualTable {
  pub const APPLY_COPY_STAGING_TEXT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.ClipBoardInterface))->void";
  pub const APPLY_COPY_STAGING_TEXT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_SYSTEM_CLIPBOARD_TEXT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.ClipBoardInterface))->pointer(global::FFXIVClientStructs.FFXIV.Client.System.String.Utf8String)";
  pub const GET_SYSTEM_CLIPBOARD_TEXT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_COPY_STAGING_TEXT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.ClipBoardInterface),None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.String.Utf8String))->void";
  pub const SET_COPY_STAGING_TEXT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const WRITE_TO_SYSTEM_CLIPBOARD_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.ClipBoardInterface),None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.String.Utf8String),None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.String.Utf8String))->void";
  pub const WRITE_TO_SYSTEM_CLIPBOARD_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
