// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct QuestEffectBaseVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: GetResult"]
  pub get_result: u64,
  pub __pad_0: [u8; 24],
  #[doc = "source-name: GetLogMessageId"]
  pub get_log_message_id: u64,
  #[doc = "source-name: SuppressLogMessage"]
  pub suppress_log_message: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEffectBaseVirtualTable {
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.QuestEffectBase),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.Game.QuestEffectBase)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_LOG_MESSAGE_ID_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.QuestEffectBase))->uint";
  pub const GET_LOG_MESSAGE_ID_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_RESULT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.QuestEffectBase),None:uint,None:uint,None:ushort)->int";
  pub const GET_RESULT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SUPPRESS_LOG_MESSAGE_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.QuestEffectBase))->bool";
  pub const SUPPRESS_LOG_MESSAGE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
