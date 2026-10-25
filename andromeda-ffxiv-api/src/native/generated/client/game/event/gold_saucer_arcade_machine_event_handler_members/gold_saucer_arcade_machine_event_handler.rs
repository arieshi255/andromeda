// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct ResultPresentation {
  #[doc = "source-name: ActionTimelineId"]
  pub action_timeline_id: u32,
  #[doc = "source-name: TimelineIndex"]
  pub timeline_index: u32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SheetWaiter {
  pub __storage: [u8; 96]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SheetWaiter {
  #[doc = "source-name: Callback"]
  pub const CALLBACK_OFFSET: usize = 64;
  #[doc = "source-name: Callback"]
  pub unsafe fn callback(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CALLBACK_OFFSET).cast())
  }
  #[doc = "source-name: Callback"]
  pub unsafe fn set_callback(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CALLBACK_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SheetWaiter {
  #[doc = "source-name: CallbackThisOffset"]
  pub const CALLBACK_THIS_OFFSET_OFFSET: usize = 72;
  #[doc = "source-name: CallbackThisOffset"]
  pub unsafe fn callback_this_offset(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CALLBACK_THIS_OFFSET_OFFSET).cast())
  }
  #[doc = "source-name: CallbackThisOffset"]
  pub unsafe fn set_callback_this_offset(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CALLBACK_THIS_OFFSET_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SheetWaiter {
  #[doc = "source-name: EventHandler"]
  pub const EVENT_HANDLER_OFFSET: usize = 56;
  #[doc = "source-name: EventHandler"]
  pub unsafe fn event_handler(&self) -> *mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVENT_HANDLER_OFFSET).cast())
  }
  #[doc = "source-name: EventHandler"]
  pub unsafe fn set_event_handler(
    &mut self,
    value: *mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EVENT_HANDLER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SheetWaiter {
  #[doc = "source-name: ExcelSheet"]
  pub const EXCEL_SHEET_OFFSET: usize = 80;
  #[doc = "source-name: ExcelSheet"]
  pub unsafe fn excel_sheet(&self) -> *mut crate::native::common::component::excel::ExcelSheet {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXCEL_SHEET_OFFSET).cast())
  }
  #[doc = "source-name: ExcelSheet"]
  pub unsafe fn set_excel_sheet(&mut self, value: *mut crate::native::common::component::excel::ExcelSheet) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EXCEL_SHEET_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SheetWaiter {
  #[doc = "source-name: ExcelSheetWaiter"]
  pub const EXCEL_SHEET_WAITER_OFFSET: usize = 0;
  #[doc = "source-name: ExcelSheetWaiter"]
  pub unsafe fn excel_sheet_waiter(&self) -> crate::native::common::component::excel::ExcelSheetWaiter {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXCEL_SHEET_WAITER_OFFSET).cast())
  }
  #[doc = "source-name: ExcelSheetWaiter"]
  pub unsafe fn set_excel_sheet_waiter(&mut self, value: crate::native::common::component::excel::ExcelSheetWaiter) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EXCEL_SHEET_WAITER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SheetWaiter {
  #[doc = "source-name: IsLoaded"]
  pub const IS_LOADED_OFFSET: usize = 88;
  #[doc = "source-name: IsLoaded"]
  pub unsafe fn is_loaded(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_LOADED_OFFSET).cast())
  }
  #[doc = "source-name: IsLoaded"]
  pub unsafe fn set_is_loaded(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IS_LOADED_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SheetWaiter {
  #[doc = "source-name: RefCount"]
  pub const REF_COUNT_OFFSET: usize = 48;
  #[doc = "source-name: RefCount"]
  pub unsafe fn ref_count(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REF_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: RefCount"]
  pub unsafe fn set_ref_count(&mut self, value: u64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::REF_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SheetWaiter {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::game::event::gold_saucer_arcade_machine_event_handler_members::sheet_waiter_members::SheetWaiterVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::event::gold_saucer_arcade_machine_event_handler_members::sheet_waiter_members::SheetWaiterVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SheetWaiter {
  #[doc = "source-name: ExcelSheetWaiter.RowDescriptorCount"]
  pub const BASE_EXCEL_SHEET_WAITER_ROW_DESCRIPTOR_COUNT_OFFSET: usize = 8;
  #[doc = "source-name: ExcelSheetWaiter.RowDescriptorCount"]
  pub unsafe fn base_excel_sheet_waiter_row_descriptor_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXCEL_SHEET_WAITER_ROW_DESCRIPTOR_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SheetWaiter {
  #[doc = "source-name: ExcelSheetWaiter.RowDescriptors"]
  pub const BASE_EXCEL_SHEET_WAITER_ROW_DESCRIPTORS_OFFSET: usize = 32;
  #[doc = "source-name: ExcelSheetWaiter.RowDescriptors"]
  pub unsafe fn base_excel_sheet_waiter_row_descriptors_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::excel_sheet_waiter_members::DescriptorRowWrapperEntry {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXCEL_SHEET_WAITER_ROW_DESCRIPTORS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SheetWaiter {
  #[doc = "source-name: ExcelSheetWaiter.Rows"]
  pub const BASE_EXCEL_SHEET_WAITER_ROWS_OFFSET: usize = 40;
  #[doc = "source-name: ExcelSheetWaiter.Rows"]
  pub unsafe fn base_excel_sheet_waiter_rows_ptr(&self) -> *const *mut *mut crate::native::component::excel::ExcelRow {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXCEL_SHEET_WAITER_ROWS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SheetWaiter {
  #[doc = "source-name: ExcelSheetWaiter.SheetIndex"]
  pub const BASE_EXCEL_SHEET_WAITER_SHEET_INDEX_OFFSET: usize = 24;
  #[doc = "source-name: ExcelSheetWaiter.SheetIndex"]
  pub unsafe fn base_excel_sheet_waiter_sheet_index_ptr(&self) -> *const i64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXCEL_SHEET_WAITER_SHEET_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SheetWaiter {
  #[doc = "source-name: ExcelSheetWaiter.UnkC"]
  pub const BASE_EXCEL_SHEET_WAITER_UNK_C_OFFSET: usize = 12;
  #[doc = "source-name: ExcelSheetWaiter.UnkC"]
  pub unsafe fn base_excel_sheet_waiter_unk_c_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXCEL_SHEET_WAITER_UNK_C_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SheetWaiter {
  #[doc = "source-name: ExcelSheetWaiter.VirtualTable"]
  pub const BASE_EXCEL_SHEET_WAITER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ExcelSheetWaiter.VirtualTable"]
  pub unsafe fn base_excel_sheet_waiter_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::excel_sheet_waiter_members::ExcelSheetWaiterVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXCEL_SHEET_WAITER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
