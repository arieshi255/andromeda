// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ConfigEventInterfaceVirtualTable {
  #[doc = "source-name: OnConfigChange"]
  pub on_config_change: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigEventInterfaceVirtualTable {
  pub const ON_CONFIG_CHANGE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.ConfigModule.ConfigEventInterface),None:int,None:bool)->void";
  pub const ON_CONFIG_CHANGE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
