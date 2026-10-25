// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ExcelModuleVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: OnResourceLoad"]
  pub on_resource_load: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelModuleVirtualTable {
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.Excel.ExcelModule),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Common.Component.Excel.ExcelResourceListener)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ON_RESOURCE_LOAD_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.Excel.ExcelModule),None:nint)->void";
  pub const ON_RESOURCE_LOAD_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
