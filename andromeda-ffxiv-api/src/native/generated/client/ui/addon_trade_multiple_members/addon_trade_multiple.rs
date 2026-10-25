// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TradeMultipleAtkValues {
  #[doc = "source-name: StatusText"]
  pub status_text: crate::native::component::gui::AtkValue,
  #[doc = "source-name: ConfirmEnabled"]
  pub confirm_enabled: crate::native::component::gui::AtkValue,
  #[doc = "source-name: SlotCount"]
  pub slot_count: crate::native::component::gui::AtkValue,
  #[doc = "source-name: _slots"]
  pub _slots: [crate::native::client::ui::addon_trade_multiple_members::TradeMultipleSlotAtkValues; 5]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TradeMultipleSlotAtkValues {
  #[doc = "source-name: ItemName"]
  pub item_name: crate::native::component::gui::AtkValue,
  #[doc = "source-name: Quantity"]
  pub quantity: crate::native::component::gui::AtkValue,
  #[doc = "source-name: InventorySlot"]
  pub inventory_slot: crate::native::component::gui::AtkValue
}
