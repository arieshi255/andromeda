// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct OptionHandler {
  #[doc = "source-name: FunctionPtr"]
  pub function_ptr: u64,
  #[doc = "source-name: ConfigModuleOffset"]
  pub config_module_offset: u32,
  pub __tail: [u8; 4]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OptionHandler {
  pub const FUNCTION_PTR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(void),None:int,None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.ConfigModule.Option),None:int,None:int,None:int)->int";
  pub const FUNCTION_PTR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
