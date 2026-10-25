// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RowWrapperVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: DecRef"]
  pub dec_ref: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RowWrapperVirtualTable {
  pub const DEC_REF_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.Excel.RingBufferExcelPageRowResolver.RowWrapper))->void";
  pub const DEC_REF_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.Excel.RingBufferExcelPageRowResolver.RowWrapper),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Component.Excel.IExcelRowWrapper)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
