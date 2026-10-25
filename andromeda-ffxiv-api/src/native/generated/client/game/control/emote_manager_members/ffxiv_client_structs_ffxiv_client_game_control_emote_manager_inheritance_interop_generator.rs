// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct EmoteManagerVirtualTable {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: OnConfigChange"]
  pub on_config_change: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmoteManagerVirtualTable {
  pub const ON_CONFIG_CHANGE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Control.EmoteManager),None:global::FFXIVClientStructs.FFXIV.Client.UI.Misc.ConfigOption,None:pointer(global::FFXIVClientStructs.FFXIV.Common.Configuration.ConfigEntry))->void";
  pub const ON_CONFIG_CHANGE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
