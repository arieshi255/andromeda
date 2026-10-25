// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct UiSavePackModuleVirtualTable {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: ReadFile"]
  pub read_file: u64,
  #[doc = "source-name: WriteFile"]
  pub write_file: u64,
  pub __pad_1: [u8; 16],
  #[doc = "source-name: GetFileSize"]
  pub get_file_size: u64,
  #[doc = "source-name: GetDataSize"]
  pub get_data_size: u64,
  #[doc = "source-name: GetFileVersion"]
  pub get_file_version: u64,
  #[doc = "source-name: GetFileType"]
  pub get_file_type: u64,
  pub __pad_2: [u8; 16],
  #[doc = "source-name: GetHasChanges"]
  pub get_has_changes: u64,
  #[doc = "source-name: GetIsSavePending"]
  pub get_is_save_pending: u64,
  #[doc = "source-name: SetCharacterContentId"]
  pub set_character_content_id: u64,
  #[doc = "source-name: SaveFile"]
  pub save_file: u64,
  #[doc = "source-name: GetSegment"]
  pub get_segment: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UiSavePackModuleVirtualTable {
  pub const GET_DATA_SIZE_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.UiSavePackModule))->uint";
  pub const GET_DATA_SIZE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_FILE_SIZE_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.UiSavePackModule))->uint";
  pub const GET_FILE_SIZE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_FILE_TYPE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.UiSavePackModule))->ushort";
  pub const GET_FILE_TYPE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_FILE_VERSION_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.UiSavePackModule))->ushort";
  pub const GET_FILE_VERSION_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_HAS_CHANGES_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.UiSavePackModule))->bool";
  pub const GET_HAS_CHANGES_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_IS_SAVE_PENDING_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.UiSavePackModule))->bool";
  pub const GET_IS_SAVE_PENDING_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_SEGMENT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.UiSavePackModule),None:byte)->nint";
  pub const GET_SEGMENT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const READ_FILE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.UiSavePackModule),None:bool,None:pointer(byte),None:ushort,None:uint)->bool";
  pub const READ_FILE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SAVE_FILE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.UiSavePackModule),None:bool)->void";
  pub const SAVE_FILE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_CHARACTER_CONTENT_ID_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.UiSavePackModule),None:ulong)->void";
  pub const SET_CHARACTER_CONTENT_ID_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const WRITE_FILE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.UiSavePackModule),None:pointer(byte),None:uint)->uint";
  pub const WRITE_FILE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
