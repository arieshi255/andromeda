// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ShopEventHandler {
  pub __storage: [u8; 12952]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: BuyItemIndex"]
  pub const BUY_ITEM_INDEX_OFFSET: usize = 12908;
  #[doc = "source-name: BuyItemIndex"]
  pub unsafe fn buy_item_index(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BUY_ITEM_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: BuyItemIndex"]
  pub unsafe fn set_buy_item_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BUY_ITEM_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: BuybackCount"]
  pub const BUYBACK_COUNT_OFFSET: usize = 12888;
  #[doc = "source-name: BuybackCount"]
  pub unsafe fn buyback_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BUYBACK_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: BuybackCount"]
  pub unsafe fn set_buyback_count(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BUYBACK_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: BuybackTabActive"]
  pub const BUYBACK_TAB_ACTIVE_OFFSET: usize = 12895;
  #[doc = "source-name: BuybackTabActive"]
  pub unsafe fn buyback_tab_active(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BUYBACK_TAB_ACTIVE_OFFSET).cast())
  }
  #[doc = "source-name: BuybackTabActive"]
  pub unsafe fn set_buyback_tab_active(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BUYBACK_TAB_ACTIVE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: CurrentMode"]
  pub const CURRENT_MODE_OFFSET: usize = 12900;
  #[doc = "source-name: CurrentMode"]
  pub unsafe fn current_mode(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_MODE_OFFSET).cast())
  }
  #[doc = "source-name: CurrentMode"]
  pub unsafe fn set_current_mode(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CURRENT_MODE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: CurrentSheet"]
  pub const CURRENT_SHEET_OFFSET: usize = 12944;
  #[doc = "source-name: CurrentSheet"]
  pub unsafe fn current_sheet(&self) -> *mut crate::native::common::component::excel::ExcelSheet {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_SHEET_OFFSET).cast())
  }
  #[doc = "source-name: CurrentSheet"]
  pub unsafe fn set_current_sheet(&mut self, value: *mut crate::native::common::component::excel::ExcelSheet) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_SHEET_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: EventHandler"]
  pub const EVENT_HANDLER_OFFSET: usize = 0;
  #[doc = "source-name: EventHandler"]
  pub unsafe fn event_handler(&self) -> crate::native::client::game::event::EventHandler {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVENT_HANDLER_OFFSET).cast())
  }
  #[doc = "source-name: EventHandler"]
  pub unsafe fn set_event_handler(&mut self, value: crate::native::client::game::event::EventHandler) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EVENT_HANDLER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: Festival"]
  pub const FESTIVAL_OFFSET: usize = 564;
  #[doc = "source-name: Festival"]
  pub unsafe fn festival(&self) -> crate::native::client::game::game_main_members::Festival {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FESTIVAL_OFFSET).cast())
  }
  #[doc = "source-name: Festival"]
  pub unsafe fn set_festival(&mut self, value: crate::native::client::game::game_main_members::Festival) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FESTIVAL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: InventoryContextEvent"]
  pub const INVENTORY_CONTEXT_EVENT_OFFSET: usize = 440;
  #[doc = "source-name: InventoryContextEvent"]
  pub unsafe fn inventory_context_event(
    &self
  ) -> crate::native::client::ui::agent::agent_inventory_context_members::InventoryContextEvent {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INVENTORY_CONTEXT_EVENT_OFFSET).cast())
  }
  #[doc = "source-name: InventoryContextEvent"]
  pub unsafe fn set_inventory_context_event(
    &mut self,
    value: crate::native::client::ui::agent::agent_inventory_context_members::InventoryContextEvent
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INVENTORY_CONTEXT_EVENT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: IsTradingWithRetainer"]
  pub const IS_TRADING_WITH_RETAINER_OFFSET: usize = 12898;
  #[doc = "source-name: IsTradingWithRetainer"]
  pub unsafe fn is_trading_with_retainer(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::IS_TRADING_WITH_RETAINER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IsTradingWithRetainer"]
  pub unsafe fn set_is_trading_with_retainer(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_TRADING_WITH_RETAINER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: ItemsCount"]
  pub const ITEMS_COUNT_OFFSET: usize = 10656;
  #[doc = "source-name: ItemsCount"]
  pub unsafe fn items_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEMS_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: ItemsCount"]
  pub unsafe fn set_items_count(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEMS_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: NeedSorting"]
  pub const NEED_SORTING_OFFSET: usize = 10904;
  #[doc = "source-name: NeedSorting"]
  pub unsafe fn need_sorting(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NEED_SORTING_OFFSET).cast())
  }
  #[doc = "source-name: NeedSorting"]
  pub unsafe fn set_need_sorting(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NEED_SORTING_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: SellInventorySlot"]
  pub const SELL_INVENTORY_SLOT_OFFSET: usize = 12916;
  #[doc = "source-name: SellInventorySlot"]
  pub unsafe fn sell_inventory_slot(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELL_INVENTORY_SLOT_OFFSET).cast())
  }
  #[doc = "source-name: SellInventorySlot"]
  pub unsafe fn set_sell_inventory_slot(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELL_INVENTORY_SLOT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: SellInventoryType"]
  pub const SELL_INVENTORY_TYPE_OFFSET: usize = 12924;
  #[doc = "source-name: SellInventoryType"]
  pub unsafe fn sell_inventory_type(&self) -> crate::native::client::game::InventoryType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELL_INVENTORY_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: SellInventoryType"]
  pub unsafe fn set_sell_inventory_type(&mut self, value: crate::native::client::game::InventoryType) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELL_INVENTORY_TYPE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: SellIsCollectible"]
  pub const SELL_IS_COLLECTIBLE_OFFSET: usize = 10932;
  #[doc = "source-name: SellIsCollectible"]
  pub unsafe fn sell_is_collectible(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELL_IS_COLLECTIBLE_OFFSET).cast())
  }
  #[doc = "source-name: SellIsCollectible"]
  pub unsafe fn set_sell_is_collectible(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELL_IS_COLLECTIBLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: SellIsFullySpiritbound"]
  pub const SELL_IS_FULLY_SPIRITBOUND_OFFSET: usize = 10931;
  #[doc = "source-name: SellIsFullySpiritbound"]
  pub unsafe fn sell_is_fully_spiritbound(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SELL_IS_FULLY_SPIRITBOUND_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SellIsFullySpiritbound"]
  pub unsafe fn set_sell_is_fully_spiritbound(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELL_IS_FULLY_SPIRITBOUND_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: SellIsUnique"]
  pub const SELL_IS_UNIQUE_OFFSET: usize = 10928;
  #[doc = "source-name: SellIsUnique"]
  pub unsafe fn sell_is_unique(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELL_IS_UNIQUE_OFFSET).cast())
  }
  #[doc = "source-name: SellIsUnique"]
  pub unsafe fn set_sell_is_unique(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELL_IS_UNIQUE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: SellIsUntradeable"]
  pub const SELL_IS_UNTRADEABLE_OFFSET: usize = 10929;
  #[doc = "source-name: SellIsUntradeable"]
  pub unsafe fn sell_is_untradeable(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELL_IS_UNTRADEABLE_OFFSET).cast())
  }
  #[doc = "source-name: SellIsUntradeable"]
  pub unsafe fn set_sell_is_untradeable(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELL_IS_UNTRADEABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: SellIsWithMateria"]
  pub const SELL_IS_WITH_MATERIA_OFFSET: usize = 10930;
  #[doc = "source-name: SellIsWithMateria"]
  pub unsafe fn sell_is_with_materia(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELL_IS_WITH_MATERIA_OFFSET).cast())
  }
  #[doc = "source-name: SellIsWithMateria"]
  pub unsafe fn set_sell_is_with_materia(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELL_IS_WITH_MATERIA_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: SellItemName"]
  pub const SELL_ITEM_NAME_OFFSET: usize = 10936;
  #[doc = "source-name: SellItemName"]
  pub unsafe fn sell_item_name(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELL_ITEM_NAME_OFFSET).cast())
  }
  #[doc = "source-name: SellItemName"]
  pub unsafe fn set_sell_item_name(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELL_ITEM_NAME_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: SellPrice"]
  pub const SELL_PRICE_OFFSET: usize = 10920;
  #[doc = "source-name: SellPrice"]
  pub unsafe fn sell_price(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELL_PRICE_OFFSET).cast())
  }
  #[doc = "source-name: SellPrice"]
  pub unsafe fn set_sell_price(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SELL_PRICE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: SellPriceBuy"]
  pub const SELL_PRICE_BUY_OFFSET: usize = 10916;
  #[doc = "source-name: SellPriceBuy"]
  pub unsafe fn sell_price_buy(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELL_PRICE_BUY_OFFSET).cast())
  }
  #[doc = "source-name: SellPriceBuy"]
  pub unsafe fn set_sell_price_buy(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELL_PRICE_BUY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: SellRarity"]
  pub const SELL_RARITY_OFFSET: usize = 11040;
  #[doc = "source-name: SellRarity"]
  pub unsafe fn sell_rarity(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELL_RARITY_OFFSET).cast())
  }
  #[doc = "source-name: SellRarity"]
  pub unsafe fn set_sell_rarity(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SELL_RARITY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: SellStackMax"]
  pub const SELL_STACK_MAX_OFFSET: usize = 10924;
  #[doc = "source-name: SellStackMax"]
  pub unsafe fn sell_stack_max(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELL_STACK_MAX_OFFSET).cast())
  }
  #[doc = "source-name: SellStackMax"]
  pub unsafe fn set_sell_stack_max(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELL_STACK_MAX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: SheetReader"]
  pub const SHEET_READER_OFFSET: usize = 12936;
  #[doc = "source-name: SheetReader"]
  pub unsafe fn sheet_reader(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHEET_READER_OFFSET).cast())
  }
  #[doc = "source-name: SheetReader"]
  pub unsafe fn set_sheet_reader(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SHEET_READER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: ShopIcon"]
  pub const SHOP_ICON_OFFSET: usize = 560;
  #[doc = "source-name: ShopIcon"]
  pub unsafe fn shop_icon(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHOP_ICON_OFFSET).cast())
  }
  #[doc = "source-name: ShopIcon"]
  pub unsafe fn set_shop_icon(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SHOP_ICON_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: ShopName"]
  pub const SHOP_NAME_OFFSET: usize = 456;
  #[doc = "source-name: ShopName"]
  pub unsafe fn shop_name(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHOP_NAME_OFFSET).cast())
  }
  #[doc = "source-name: ShopName"]
  pub unsafe fn set_shop_name(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SHOP_NAME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: StartingBuy"]
  pub const STARTING_BUY_OFFSET: usize = 12893;
  #[doc = "source-name: StartingBuy"]
  pub unsafe fn starting_buy(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STARTING_BUY_OFFSET).cast())
  }
  #[doc = "source-name: StartingBuy"]
  pub unsafe fn set_starting_buy(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STARTING_BUY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: StartingSell"]
  pub const STARTING_SELL_OFFSET: usize = 12892;
  #[doc = "source-name: StartingSell"]
  pub unsafe fn starting_sell(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STARTING_SELL_OFFSET).cast())
  }
  #[doc = "source-name: StartingSell"]
  pub unsafe fn set_starting_sell(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::STARTING_SELL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: TransactionItemCount"]
  pub const TRANSACTION_ITEM_COUNT_OFFSET: usize = 12920;
  #[doc = "source-name: TransactionItemCount"]
  pub unsafe fn transaction_item_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TRANSACTION_ITEM_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: TransactionItemCount"]
  pub unsafe fn set_transaction_item_count(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TRANSACTION_ITEM_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: TransactionItemId"]
  pub const TRANSACTION_ITEM_ID_OFFSET: usize = 12912;
  #[doc = "source-name: TransactionItemId"]
  pub unsafe fn transaction_item_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TRANSACTION_ITEM_ID_OFFSET).cast())
  }
  #[doc = "source-name: TransactionItemId"]
  pub unsafe fn set_transaction_item_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TRANSACTION_ITEM_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: TransactionType"]
  pub const TRANSACTION_TYPE_OFFSET: usize = 12904;
  #[doc = "source-name: TransactionType"]
  pub unsafe fn transaction_type(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TRANSACTION_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: TransactionType"]
  pub unsafe fn set_transaction_type(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TRANSACTION_TYPE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: UnlockQuestId"]
  pub const UNLOCK_QUEST_ID_OFFSET: usize = 572;
  #[doc = "source-name: UnlockQuestId"]
  pub unsafe fn unlock_quest_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNLOCK_QUEST_ID_OFFSET).cast())
  }
  #[doc = "source-name: UnlockQuestId"]
  pub unsafe fn set_unlock_quest_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UNLOCK_QUEST_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: UpdatingBuybackItems"]
  pub const UPDATING_BUYBACK_ITEMS_OFFSET: usize = 12894;
  #[doc = "source-name: UpdatingBuybackItems"]
  pub unsafe fn updating_buyback_items(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UPDATING_BUYBACK_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: UpdatingBuybackItems"]
  pub unsafe fn set_updating_buyback_items(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::UPDATING_BUYBACK_ITEMS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::event::shop_event_handler_members::ShopEventHandlerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::event::shop_event_handler_members::ShopEventHandlerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: VisibleItemsCount"]
  pub const VISIBLE_ITEMS_COUNT_OFFSET: usize = 10900;
  #[doc = "source-name: VisibleItemsCount"]
  pub unsafe fn visible_items_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VISIBLE_ITEMS_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: VisibleItemsCount"]
  pub unsafe fn set_visible_items_count(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VISIBLE_ITEMS_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: WaitingForSellConfirm"]
  pub const WAITING_FOR_SELL_CONFIRM_OFFSET: usize = 12896;
  #[doc = "source-name: WaitingForSellConfirm"]
  pub unsafe fn waiting_for_sell_confirm(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::WAITING_FOR_SELL_CONFIRM_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: WaitingForSellConfirm"]
  pub unsafe fn set_waiting_for_sell_confirm(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::WAITING_FOR_SELL_CONFIRM_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: WaitingForTransactionToFinish"]
  pub const WAITING_FOR_TRANSACTION_TO_FINISH_OFFSET: usize = 12897;
  #[doc = "source-name: WaitingForTransactionToFinish"]
  pub unsafe fn waiting_for_transaction_to_finish(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::WAITING_FOR_TRANSACTION_TO_FINISH_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: WaitingForTransactionToFinish"]
  pub unsafe fn set_waiting_for_transaction_to_finish(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::WAITING_FOR_TRANSACTION_TO_FINISH_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: _buyback"]
  pub const _BUYBACK_OFFSET: usize = 11048;
  #[doc = "source-name: _buyback"]
  pub unsafe fn _buyback(&self) -> [crate::native::client::game::event::shop_event_handler_members::BuybackItem; 10] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_BUYBACK_OFFSET).cast())
  }
  #[doc = "source-name: _buyback"]
  pub unsafe fn set__buyback(
    &mut self,
    value: [crate::native::client::game::event::shop_event_handler_members::BuybackItem; 10]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_BUYBACK_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: _items"]
  pub const _ITEMS_OFFSET: usize = 576;
  #[doc = "source-name: _items"]
  pub unsafe fn _items(&self) -> [crate::native::client::game::event::shop_event_handler_members::ShopItem; 60] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: _items"]
  pub unsafe fn set__items(
    &mut self,
    value: [crate::native::client::game::event::shop_event_handler_members::ShopItem; 60]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ITEMS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: _visibleItems"]
  pub const _VISIBLE_ITEMS_OFFSET: usize = 10660;
  #[doc = "source-name: _visibleItems"]
  pub unsafe fn _visible_items(&self) -> [i32; 60] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_VISIBLE_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: _visibleItems"]
  pub unsafe fn set__visible_items(&mut self, value: [i32; 60]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_VISIBLE_ITEMS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: EventHandler.CustomDefineSheet"]
  pub const BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_OFFSET: usize = 192;
  #[doc = "source-name: EventHandler.CustomDefineSheet"]
  pub unsafe fn base_event_handler_custom_define_sheet_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: EventHandler.CustomDefineSheetName"]
  pub const BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_NAME_OFFSET: usize = 200;
  #[doc = "source-name: EventHandler.CustomDefineSheetName"]
  pub unsafe fn base_event_handler_custom_define_sheet_name_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_NAME_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: EventHandler.CustomDefineSheetRowCount"]
  pub const BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_ROW_COUNT_OFFSET: usize = 328;
  #[doc = "source-name: EventHandler.CustomDefineSheetRowCount"]
  pub unsafe fn base_event_handler_custom_define_sheet_row_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_ROW_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: EventHandler.CustomDefineSheetWaiter"]
  pub const BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_WAITER_OFFSET: usize = 184;
  #[doc = "source-name: EventHandler.CustomDefineSheetWaiter"]
  pub unsafe fn base_event_handler_custom_define_sheet_waiter_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheetWaiter {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_WAITER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: EventHandler.EventGameObject"]
  pub const BASE_EVENT_HANDLER_EVENT_GAME_OBJECT_OFFSET: usize = 112;
  #[doc = "source-name: EventHandler.EventGameObject"]
  pub unsafe fn base_event_handler_event_game_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_EVENT_GAME_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: EventHandler.EventObjects"]
  pub const BASE_EVENT_HANDLER_EVENT_OBJECTS_OFFSET: usize = 8;
  #[doc = "source-name: EventHandler.EventObjects"]  pub unsafe fn base_event_handler_event_objects_ptr(&self) -> *const crate::native::std::StdSet__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_object_gameobject{
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_EVENT_OBJECTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: EventHandler.EventParam"]
  pub const BASE_EVENT_HANDLER_EVENT_PARAM_OFFSET: usize = 104;
  #[doc = "source-name: EventHandler.EventParam"]
  pub unsafe fn base_event_handler_event_param_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_EVENT_PARAM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: EventHandler.EventSceneModule"]
  pub const BASE_EVENT_HANDLER_EVENT_SCENE_MODULE_OFFSET: usize = 24;
  #[doc = "source-name: EventHandler.EventSceneModule"]
  pub unsafe fn base_event_handler_event_scene_module_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::EventSceneModule {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_EVENT_SCENE_MODULE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: EventHandler.EventType"]
  pub const BASE_EVENT_HANDLER_EVENT_TYPE_OFFSET: usize = 100;
  #[doc = "source-name: EventHandler.EventType"]
  pub unsafe fn base_event_handler_event_type_ptr(&self) -> *const crate::native::client::game::event::EventType {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_EVENT_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: EventHandler.EventUnk20"]
  pub const BASE_EVENT_HANDLER_EVENT_UNK20_OFFSET: usize = 108;
  #[doc = "source-name: EventHandler.EventUnk20"]
  pub unsafe fn base_event_handler_event_unk20_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_EVENT_UNK20_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: EventHandler.IconId"]
  pub const BASE_EVENT_HANDLER_ICON_ID_OFFSET: usize = 92;
  #[doc = "source-name: EventHandler.IconId"]
  pub unsafe fn base_event_handler_icon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_ICON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: EventHandler.Info"]
  pub const BASE_EVENT_HANDLER_INFO_OFFSET: usize = 32;
  #[doc = "source-name: EventHandler.Info"]
  pub unsafe fn base_event_handler_info_ptr(&self) -> *const crate::native::client::game::event::EventHandlerInfo {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_INFO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: EventHandler.LuaStatus"]
  pub const BASE_EVENT_HANDLER_LUA_STATUS_OFFSET: usize = 148;
  #[doc = "source-name: EventHandler.LuaStatus"]
  pub unsafe fn base_event_handler_lua_status_ptr(&self) -> *const crate::native::common::lua::LuaStatus {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_LUA_STATUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: EventHandler.Scene"]
  pub const BASE_EVENT_HANDLER_SCENE_OFFSET: usize = 120;
  #[doc = "source-name: EventHandler.Scene"]
  pub unsafe fn base_event_handler_scene_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_SCENE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: EventHandler.SceneFlags"]
  pub const BASE_EVENT_HANDLER_SCENE_FLAGS_OFFSET: usize = 136;
  #[doc = "source-name: EventHandler.SceneFlags"]
  pub unsafe fn base_event_handler_scene_flags_ptr(&self) -> *const crate::native::client::game::event::SceneFlag {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_SCENE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: EventHandler.SceneGameObject"]
  pub const BASE_EVENT_HANDLER_SCENE_GAME_OBJECT_OFFSET: usize = 128;
  #[doc = "source-name: EventHandler.SceneGameObject"]
  pub unsafe fn base_event_handler_scene_game_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_SCENE_GAME_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: EventHandler.UnkExcelSheet1"]
  pub const BASE_EVENT_HANDLER_UNK_EXCEL_SHEET1_OFFSET: usize = 160;
  #[doc = "source-name: EventHandler.UnkExcelSheet1"]
  pub unsafe fn base_event_handler_unk_excel_sheet1_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_UNK_EXCEL_SHEET1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: EventHandler.UnkExcelSheet2"]
  pub const BASE_EVENT_HANDLER_UNK_EXCEL_SHEET2_OFFSET: usize = 176;
  #[doc = "source-name: EventHandler.UnkExcelSheet2"]
  pub unsafe fn base_event_handler_unk_excel_sheet2_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_UNK_EXCEL_SHEET2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: EventHandler.UnkExcelSheet4"]
  pub const BASE_EVENT_HANDLER_UNK_EXCEL_SHEET4_OFFSET: usize = 352;
  #[doc = "source-name: EventHandler.UnkExcelSheet4"]
  pub unsafe fn base_event_handler_unk_excel_sheet4_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_UNK_EXCEL_SHEET4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: EventHandler.UnkExcelSheetWaiter1"]
  pub const BASE_EVENT_HANDLER_UNK_EXCEL_SHEET_WAITER1_OFFSET: usize = 152;
  #[doc = "source-name: EventHandler.UnkExcelSheetWaiter1"]
  pub unsafe fn base_event_handler_unk_excel_sheet_waiter1_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheetWaiter {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_UNK_EXCEL_SHEET_WAITER1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: EventHandler.UnkExcelSheetWaiter2"]
  pub const BASE_EVENT_HANDLER_UNK_EXCEL_SHEET_WAITER2_OFFSET: usize = 168;
  #[doc = "source-name: EventHandler.UnkExcelSheetWaiter2"]
  pub unsafe fn base_event_handler_unk_excel_sheet_waiter2_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheetWaiter {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_UNK_EXCEL_SHEET_WAITER2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: EventHandler.UnkExcelSheetWaiter4"]
  pub const BASE_EVENT_HANDLER_UNK_EXCEL_SHEET_WAITER4_OFFSET: usize = 344;
  #[doc = "source-name: EventHandler.UnkExcelSheetWaiter4"]
  pub unsafe fn base_event_handler_unk_excel_sheet_waiter4_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheetWaiter {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_UNK_EXCEL_SHEET_WAITER4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: EventHandler.VirtualTable"]
  pub const BASE_EVENT_HANDLER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: EventHandler.VirtualTable"]
  pub unsafe fn base_event_handler_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::event_handler_members::EventHandlerVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShopEventHandler {
  #[doc = "source-name: InventoryContextEvent.VirtualTable"]
  pub const BASE_INVENTORY_CONTEXT_EVENT_VIRTUAL_TABLE_OFFSET: usize = 440;
  #[doc = "source-name: InventoryContextEvent.VirtualTable"]  pub unsafe fn base_inventory_context_event_virtual_table_ptr(&self) -> *const *mut crate::native::client::ui::agent::agent_inventory_context_members::inventory_context_event_members::InventoryContextEventVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_INVENTORY_CONTEXT_EVENT_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::ShopEventHandler {
  /// source-name: ExecuteBuy
  /// Generated native callable for ExecuteBuy.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn execute_buy_a96201ed8b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    count: i32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a96201ed8b0e>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, count) });
    }
  }
}