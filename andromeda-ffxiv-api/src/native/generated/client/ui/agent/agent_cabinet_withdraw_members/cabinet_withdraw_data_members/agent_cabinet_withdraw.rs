// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AvailableItemDetail {
  #[doc = "source-name: RowFromCabinetSheet"]
  pub row_from_cabinet_sheet: *mut core::ffi::c_void,
  #[doc = "source-name: CabinetRowId"]
  pub cabinet_row_id: u32,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CabinetCategoryDetail {
  #[doc = "source-name: RowFromCategorySheet"]
  pub row_from_category_sheet: *mut core::ffi::c_void,
  #[doc = "source-name: CabinetCategoryRowId"]
  pub cabinet_category_row_id: u32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CurrentCategoryItemDetail {
  #[doc = "source-name: ItemCache"]
  pub item_cache: *mut core::ffi::c_void,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: CabinetRowId"]
  pub cabinet_row_id: u32
}
