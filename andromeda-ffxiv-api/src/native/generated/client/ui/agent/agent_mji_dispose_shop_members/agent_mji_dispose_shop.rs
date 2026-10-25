// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentData {
    #[doc = "source-name: SelectCountAddonHandle"]
    pub select_count_addon_handle: i32,
    #[doc = "source-name: ConfirmAddonHandle"]
    pub confirm_addon_handle: i32,
    #[doc = "source-name: _currencyIconIds"]
    pub _currency_icon_ids: [u32; 2],
    #[doc = "source-name: _currencyCounts"]
    pub _currency_counts: [i32; 2],
    #[doc = "source-name: _currencyStackSizes"]
    pub _currency_stack_sizes: [i32; 2],
    #[doc = "source-name: _currencyItemIds"]
    pub _currency_item_ids: [u32; 2],
    #[doc = "source-name: InitializationState"]
    pub initialization_state: u8,
    #[doc = "source-name: CurSelectedCategory"]
    pub cur_selected_category: u8,
    #[doc = "source-name: CurShipItemIndex"]
    pub cur_ship_item_index: u8,
    #[doc = "source-name: CurBulkShipCheckStage"]
    pub cur_bulk_ship_check_stage: u8,
    #[doc = "source-name: u2C"]
    pub u2c: u8,
    pub __pad_0: [u8; 3],
    #[doc = "source-name: CurBulkShiptLimit"]
    pub cur_bulk_shipt_limit: i32,
    #[doc = "source-name: CurShipQuantity"]
    pub cur_ship_quantity: i32,
    pub __pad_1: [u8; 160],
    #[doc = "source-name: CategoryNames"]
    pub category_names: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_system_string_utf8string,
    #[doc = "source-name: Items"]
    pub items: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentmjidisposeshop_itemdata,
    #[doc = "source-name: _perCategoryItems"]
    pub _per_category_items: [crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_agentmjidisposeshop_itemdata; 4],
    #[doc = "source-name: DataInitialized"]
    pub data_initialized: u8,
    #[doc = "source-name: AddonDirty"]
    pub addon_dirty: u8,
    pub __tail: [u8; 6],
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ItemData {
  #[doc = "source-name: ShopItemRowId"]
  pub shop_item_row_id: u8,
  #[doc = "source-name: ItemIndex"]
  pub item_index: u8,
  #[doc = "source-name: UseIslanderCowries"]
  pub use_islander_cowries: u8,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: CowriesPerItem"]
  pub cowries_per_item: u16,
  #[doc = "source-name: PouchItemRowId"]
  pub pouch_item_row_id: u8,
  #[doc = "source-name: Currency"]
  pub currency: u8,
  #[doc = "source-name: UICategory"]
  pub ui_category: u8,
  #[doc = "source-name: SortOrder"]
  pub sort_order: u8,
  pub __pad_1: [u8; 2],
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  #[doc = "source-name: CountInInventory"]
  pub count_in_inventory: u32,
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String
}
