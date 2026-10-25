// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct MycItemData {
  #[doc = "source-name: NumItems"]
  pub num_items: u8,
  #[doc = "source-name: _itemIds"]
  pub _item_ids: [u8; 100],
  #[doc = "source-name: _itemCounts"]
  pub _item_counts: [u8; 100]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct MycItemModuleData {
  #[doc = "source-name: _sets"]
  pub _sets: [crate::native::client::ui::misc::myc_item_module_members::MycItemSet; 10],
  #[doc = "source-name: _bitflags"]
  pub _bitflags: [u8; 13]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct MycItemSet {
  #[doc = "source-name: _name"]
  pub _name: [u8; 61],
  #[doc = "source-name: ItemData"]
  pub item_data: crate::native::client::ui::misc::myc_item_module_members::MycItemData
}
