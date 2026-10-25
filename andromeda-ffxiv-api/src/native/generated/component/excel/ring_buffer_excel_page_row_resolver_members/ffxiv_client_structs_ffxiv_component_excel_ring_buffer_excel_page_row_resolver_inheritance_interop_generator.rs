// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RingBufferExcelPageRowResolverVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: SetDesiredCapacity"]
  pub set_desired_capacity: u64,
  #[doc = "source-name: GetAllocatedRowCount"]
  pub get_allocated_row_count: u64,
  #[doc = "source-name: StoreRow"]
  pub store_row: u64,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: Clear"]
  pub clear: u64,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: GetRowByDescriptor"]
  pub get_row_by_descriptor: u64,
  #[doc = "source-name: GetRowByIndex"]
  pub get_row_by_index: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RingBufferExcelPageRowResolverVirtualTable {
  pub const CLEAR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.Excel.RingBufferExcelPageRowResolver))->void";
  pub const CLEAR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.Excel.RingBufferExcelPageRowResolver),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Component.Excel.IExcelPageRowResolver)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_ALLOCATED_ROW_COUNT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.Excel.RingBufferExcelPageRowResolver))->uint";
  pub const GET_ALLOCATED_ROW_COUNT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_ROW_BY_DESCRIPTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.Excel.RingBufferExcelPageRowResolver),None:pointer(global::FFXIVClientStructs.FFXIV.Component.Excel.ExcelRowDescriptor))->pointer(global::FFXIVClientStructs.FFXIV.Component.Excel.IExcelRowWrapper)";
  pub const GET_ROW_BY_DESCRIPTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_ROW_BY_INDEX_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.Excel.RingBufferExcelPageRowResolver),None:uint,None:pointer(global::FFXIVClientStructs.FFXIV.Component.Excel.ExcelRowDescriptor))->pointer(global::FFXIVClientStructs.FFXIV.Component.Excel.IExcelRowWrapper)";
  pub const GET_ROW_BY_INDEX_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_DESIRED_CAPACITY_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.Excel.RingBufferExcelPageRowResolver),None:uint)->void";
  pub const SET_DESIRED_CAPACITY_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const STORE_ROW_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.Excel.RingBufferExcelPageRowResolver),None:pointer(global::FFXIVClientStructs.FFXIV.Component.Excel.ExcelRowDescriptor),None:pointer(global::FFXIVClientStructs.FFXIV.Component.Excel.ExcelRow))->bool";
  pub const STORE_ROW_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
