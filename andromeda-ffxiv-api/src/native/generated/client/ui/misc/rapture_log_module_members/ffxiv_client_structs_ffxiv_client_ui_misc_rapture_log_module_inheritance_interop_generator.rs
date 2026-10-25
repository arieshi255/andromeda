// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RaptureLogModuleVirtualTable {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: ClearLog"]
  pub clear_log: u64,
  #[doc = "source-name: SetContentId"]
  pub set_content_id: u64,
  #[doc = "source-name: GetCurrentLogIndex"]
  pub get_current_log_index: u64,
  #[doc = "source-name: GetLogMessageOverflow"]
  pub get_log_message_overflow: u64,
  #[doc = "source-name: GetLogMessageCount"]
  pub get_log_message_count: u64,
  #[doc = "source-name: AddLogMessageRawString"]
  pub add_log_message_raw_string: u64,
  #[doc = "source-name: AddLogMessageRaw"]
  pub add_log_message_raw: u64,
  #[doc = "source-name: GetLogMessageRawString"]
  pub get_log_message_raw_string: u64,
  #[doc = "source-name: GetLogMessageRaw"]
  pub get_log_message_raw: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureLogModuleVirtualTable {
  pub const ADD_LOG_MESSAGE_RAW_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureLogModule),None:global::InteropGenerator.Runtime.CStringPointer,None:int)->uint";
  pub const ADD_LOG_MESSAGE_RAW_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ADD_LOG_MESSAGE_RAW_STRING_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureLogModule),None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.String.Utf8String))->uint";
  pub const ADD_LOG_MESSAGE_RAW_STRING_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const CLEAR_LOG_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureLogModule))->void";
  pub const CLEAR_LOG_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_CURRENT_LOG_INDEX_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureLogModule))->uint";
  pub const GET_CURRENT_LOG_INDEX_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_LOG_MESSAGE_COUNT_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureLogModule))->uint";
  pub const GET_LOG_MESSAGE_COUNT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_LOG_MESSAGE_OVERFLOW_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureLogModule))->int";
  pub const GET_LOG_MESSAGE_OVERFLOW_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_LOG_MESSAGE_RAW_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureLogModule),None:int,None:pointer(int))->pointer(byte)";
  pub const GET_LOG_MESSAGE_RAW_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_LOG_MESSAGE_RAW_STRING_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureLogModule),None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.String.Utf8String),None:uint)->pointer(global::FFXIVClientStructs.FFXIV.Client.System.String.Utf8String)";
  pub const GET_LOG_MESSAGE_RAW_STRING_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_CONTENT_ID_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureLogModule),None:ulong)->void";
  pub const SET_CONTENT_ID_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
