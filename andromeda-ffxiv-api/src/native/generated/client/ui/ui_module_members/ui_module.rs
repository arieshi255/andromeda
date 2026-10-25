// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct UIModuleHandler {
  #[doc = "source-name: FunctionPtr"]
  pub function_ptr: u64,
  #[doc = "source-name: UIModuleOffset"]
  pub ui_module_offset: u32,
  pub __tail: [u8; 4]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIModuleHandler {
  pub const FUNCTION_PTR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(void),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkValue),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkValue),None:uint)->pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkValue)";
  pub const FUNCTION_PTR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
