// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkExternalInterfaceVirtualTable {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: CallHandler"]
  pub call_handler: u64,
  #[doc = "source-name: PlaySoundEffect"]
  pub play_sound_effect: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkExternalInterfaceVirtualTable {
  pub const CALL_HANDLER_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkExternalInterface),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkValue),None:uint,None:uint,None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkValue))->pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkValue)";
  pub const CALL_HANDLER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const PLAY_SOUND_EFFECT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkExternalInterface),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkValue),None:int)->void";
  pub const PLAY_SOUND_EFFECT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
