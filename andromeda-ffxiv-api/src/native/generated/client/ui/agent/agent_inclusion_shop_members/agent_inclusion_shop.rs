// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentData {
  pub __storage: [u8; 4752]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: Agent"]
  pub const AGENT_OFFSET: usize = 144;
  #[doc = "source-name: Agent"]
  pub unsafe fn agent(&self) -> *mut crate::native::client::ui::agent::AgentInclusionShop {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AGENT_OFFSET).cast())
  }
  #[doc = "source-name: Agent"]
  pub unsafe fn set_agent(&mut self, value: *mut crate::native::client::ui::agent::AgentInclusionShop) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::AGENT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: CategoryCount"]
  pub const CATEGORY_COUNT_OFFSET: usize = 4511;
  #[doc = "source-name: CategoryCount"]
  pub unsafe fn category_count(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CATEGORY_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: CategoryCount"]
  pub unsafe fn set_category_count(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CATEGORY_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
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
impl AgentData {
  #[doc = "source-name: Flags"]
  pub const FLAGS_OFFSET: usize = 4750;
  #[doc = "source-name: Flags"]
  pub unsafe fn flags(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: Flags"]
  pub unsafe fn set_flags(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: InclusionShopId"]
  pub const INCLUSION_SHOP_ID_OFFSET: usize = 392;
  #[doc = "source-name: InclusionShopId"]
  pub unsafe fn inclusion_shop_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INCLUSION_SHOP_ID_OFFSET).cast())
  }
  #[doc = "source-name: InclusionShopId"]
  pub unsafe fn set_inclusion_shop_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::INCLUSION_SHOP_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: InclusionShopSeriesSheet"]
  pub const INCLUSION_SHOP_SERIES_SHEET_OFFSET: usize = 176;
  #[doc = "source-name: InclusionShopSeriesSheet"]
  pub unsafe fn inclusion_shop_series_sheet(&self) -> *mut crate::native::common::component::excel::ExcelSheet {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::INCLUSION_SHOP_SERIES_SHEET_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: InclusionShopSeriesSheet"]
  pub unsafe fn set_inclusion_shop_series_sheet(
    &mut self,
    value: *mut crate::native::common::component::excel::ExcelSheet
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INCLUSION_SHOP_SERIES_SHEET_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: PurchaseQuantity"]
  pub const PURCHASE_QUANTITY_OFFSET: usize = 4552;
  #[doc = "source-name: PurchaseQuantity"]
  pub unsafe fn purchase_quantity(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PURCHASE_QUANTITY_OFFSET).cast())
  }
  #[doc = "source-name: PurchaseQuantity"]
  pub unsafe fn set_purchase_quantity(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PURCHASE_QUANTITY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: SelectedCategoryIndex"]
  pub const SELECTED_CATEGORY_INDEX_OFFSET: usize = 4560;
  #[doc = "source-name: SelectedCategoryIndex"]
  pub unsafe fn selected_category_index(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_CATEGORY_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: SelectedCategoryIndex"]
  pub unsafe fn set_selected_category_index(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECTED_CATEGORY_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: SelectedCurrencyCount"]
  pub const SELECTED_CURRENCY_COUNT_OFFSET: usize = 4514;
  #[doc = "source-name: SelectedCurrencyCount"]
  pub unsafe fn selected_currency_count(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_CURRENCY_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: SelectedCurrencyCount"]
  pub unsafe fn set_selected_currency_count(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECTED_CURRENCY_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: SelectedItemIndex"]
  pub const SELECTED_ITEM_INDEX_OFFSET: usize = 4513;
  #[doc = "source-name: SelectedItemIndex"]
  pub unsafe fn selected_item_index(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_ITEM_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: SelectedItemIndex"]
  pub unsafe fn set_selected_item_index(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_ITEM_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: SelectedSpecialCurrencyCount"]
  pub const SELECTED_SPECIAL_CURRENCY_COUNT_OFFSET: usize = 4515;
  #[doc = "source-name: SelectedSpecialCurrencyCount"]
  pub unsafe fn selected_special_currency_count(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SELECTED_SPECIAL_CURRENCY_COUNT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SelectedSpecialCurrencyCount"]
  pub unsafe fn set_selected_special_currency_count(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECTED_SPECIAL_CURRENCY_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: SelectedSubCategoryIndex"]
  pub const SELECTED_SUB_CATEGORY_INDEX_OFFSET: usize = 4561;
  #[doc = "source-name: SelectedSubCategoryIndex"]
  pub unsafe fn selected_sub_category_index(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SELECTED_SUB_CATEGORY_INDEX_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SelectedSubCategoryIndex"]
  pub unsafe fn set_selected_sub_category_index(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECTED_SUB_CATEGORY_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: SelectedSubCategoryTab"]
  pub const SELECTED_SUB_CATEGORY_TAB_OFFSET: usize = 4684;
  #[doc = "source-name: SelectedSubCategoryTab"]
  pub unsafe fn selected_sub_category_tab(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SELECTED_SUB_CATEGORY_TAB_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SelectedSubCategoryTab"]
  pub unsafe fn set_selected_sub_category_tab(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECTED_SUB_CATEGORY_TAB_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: SheetId"]
  pub const SHEET_ID_OFFSET: usize = 152;
  #[doc = "source-name: SheetId"]
  pub unsafe fn sheet_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHEET_ID_OFFSET).cast())
  }
  #[doc = "source-name: SheetId"]
  pub unsafe fn set_sheet_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SHEET_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: SheetLoadState"]
  pub const SHEET_LOAD_STATE_OFFSET: usize = 164;
  #[doc = "source-name: SheetLoadState"]
  pub unsafe fn sheet_load_state(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHEET_LOAD_STATE_OFFSET).cast())
  }
  #[doc = "source-name: SheetLoadState"]
  pub unsafe fn set_sheet_load_state(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SHEET_LOAD_STATE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: Unk11D2"]
  pub const UNK11D2_OFFSET: usize = 4562;
  #[doc = "source-name: Unk11D2"]
  pub unsafe fn unk11d2(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK11D2_OFFSET).cast())
  }
  #[doc = "source-name: Unk11D2"]
  pub unsafe fn set_unk11d2(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK11D2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_inclusion_shop_members::agent_data_members::AgentDataVirtualTable
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_inclusion_shop_members::agent_data_members::AgentDataVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: VisibleSubCategoryCount"]
  pub const VISIBLE_SUB_CATEGORY_COUNT_OFFSET: usize = 4683;
  #[doc = "source-name: VisibleSubCategoryCount"]
  pub unsafe fn visible_sub_category_count(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::VISIBLE_SUB_CATEGORY_COUNT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: VisibleSubCategoryCount"]
  pub unsafe fn set_visible_sub_category_count(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::VISIBLE_SUB_CATEGORY_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: _categories"]
  pub const _CATEGORIES_OFFSET: usize = 400;
  #[doc = "source-name: _categories"]
  pub unsafe fn _categories(&self) -> [crate::native::client::ui::agent::agent_inclusion_shop_members::Category; 30] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_CATEGORIES_OFFSET).cast())
  }
  #[doc = "source-name: _categories"]
  pub unsafe fn set__categories(
    &mut self,
    value: [crate::native::client::ui::agent::agent_inclusion_shop_members::Category; 30]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_CATEGORIES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: _categoryIndexMap"]
  pub const _CATEGORY_INDEX_MAP_OFFSET: usize = 4480;
  #[doc = "source-name: _categoryIndexMap"]
  pub unsafe fn _category_index_map(&self) -> [u8; 30] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_CATEGORY_INDEX_MAP_OFFSET).cast())
  }
  #[doc = "source-name: _categoryIndexMap"]
  pub unsafe fn set__category_index_map(&mut self, value: [u8; 30]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_CATEGORY_INDEX_MAP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: _itemIndexMap"]
  pub const _ITEM_INDEX_MAP_OFFSET: usize = 4563;
  #[doc = "source-name: _itemIndexMap"]
  pub unsafe fn _item_index_map(&self) -> [u8; 60] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ITEM_INDEX_MAP_OFFSET).cast())
  }
  #[doc = "source-name: _itemIndexMap"]
  pub unsafe fn set__item_index_map(&mut self, value: [u8; 60]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_ITEM_INDEX_MAP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: _selectedCurrencies"]
  pub const _SELECTED_CURRENCIES_OFFSET: usize = 4516;
  #[doc = "source-name: _selectedCurrencies"]
  pub unsafe fn _selected_currencies(
    &self
  ) -> [crate::native::client::ui::agent::agent_inclusion_shop_members::SelectedCurrency; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_SELECTED_CURRENCIES_OFFSET).cast())
  }
  #[doc = "source-name: _selectedCurrencies"]
  pub unsafe fn set__selected_currencies(
    &mut self,
    value: [crate::native::client::ui::agent::agent_inclusion_shop_members::SelectedCurrency; 3]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_SELECTED_CURRENCIES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: _subCategoryIndexMap"]
  pub const _SUB_CATEGORY_INDEX_MAP_OFFSET: usize = 4685;
  #[doc = "source-name: _subCategoryIndexMap"]
  pub unsafe fn _sub_category_index_map(&self) -> [u8; 60] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_SUB_CATEGORY_INDEX_MAP_OFFSET).cast())
  }
  #[doc = "source-name: _subCategoryIndexMap"]
  pub unsafe fn set__sub_category_index_map(&mut self, value: [u8; 60]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_SUB_CATEGORY_INDEX_MAP_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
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
impl AgentData {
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
impl AgentData {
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
impl AgentData {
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
impl AgentData {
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
impl AgentData {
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

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Category {
  #[doc = "source-name: Unk00"]
  pub unk00: u64,
  #[doc = "source-name: InclusionShopRowId"]
  pub inclusion_shop_row_id: u16,
  #[doc = "source-name: InclusionShopSeriesId"]
  pub inclusion_shop_series_id: u16,
  #[doc = "source-name: Unk0C"]
  pub unk0c: u8,
  #[doc = "source-name: SubCategoryCount"]
  pub sub_category_count: u8,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: SubCategories"]
  pub sub_categories: *mut crate::native::client::ui::agent::agent_inclusion_shop_members::SubCategory,
  #[doc = "source-name: SeriesSheetWaiter"]
  pub series_sheet_waiter: *mut crate::native::common::component::excel::ExcelSheetWaiter
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct Item {
  pub __pad_0: [u8; 4],
  #[doc = "source-name: _giveItemOwnedCount"]
  pub _give_item_owned_count: [u32; 2],
  #[doc = "source-name: _costOwnedCount"]
  pub _cost_owned_count: [u32; 3],
  #[doc = "source-name: _giveAmount"]
  pub _give_amount: [u32; 2],
  #[doc = "source-name: _costAmount"]
  pub _cost_amount: [u32; 3],
  #[doc = "source-name: _giveItemId"]
  pub _give_item_id: [u32; 2],
  pub __pad_1: [u8; 8],
  #[doc = "source-name: _costItemId"]
  pub _cost_item_id: [u32; 3],
  pub __pad_2: [u8; 36],
  #[doc = "source-name: _costType"]
  pub _cost_type: [u8; 3],
  pub __pad_3: [u8; 6],
  #[doc = "source-name: _giveItemHq"]
  pub _give_item_hq: [u8; 2],
  pub __tail: [u8; 9]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct SelectedCurrency {
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: InventorySlot"]
  pub inventory_slot: u32,
  #[doc = "source-name: Unk08"]
  pub unk08: u32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SubCategory {
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: _items"]
  pub _items: [crate::native::client::ui::agent::agent_inclusion_shop_members::Item; 60],
  pub __pad_1: [u8; 8],
  #[doc = "source-name: ItemCount"]
  pub item_count: u8,
  pub __tail: [u8; 7]
}
