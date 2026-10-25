// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ClearCallbackVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: ResetAllHotbars"]
  pub reset_all_hotbars: u64,
  #[doc = "source-name: ResetPvEHotbarsForClass"]
  pub reset_pv_e_hotbars_for_class: u64,
  #[doc = "source-name: ResetPvPHotbarsForClass"]
  pub reset_pv_p_hotbars_for_class: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClearCallbackVirtualTable {
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule.ClearCallback),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule.ClearCallback)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RESET_ALL_HOTBARS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule.ClearCallback),None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule))->bool";
  pub const RESET_ALL_HOTBARS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RESET_PV_E_HOTBARS_FOR_CLASS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule.ClearCallback),None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule),None:uint)->bool";
  pub const RESET_PV_E_HOTBARS_FOR_CLASS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RESET_PV_P_HOTBARS_FOR_CLASS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule.ClearCallback),None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule),None:uint)->byte";
  pub const RESET_PV_P_HOTBARS_FOR_CLASS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
