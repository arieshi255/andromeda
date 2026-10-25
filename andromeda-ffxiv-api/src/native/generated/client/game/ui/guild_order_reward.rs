// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GuildOrderReward {
  pub __pad_0: [u8; 80],
  #[doc = "source-name: GuildOrderSheet"]
  pub guild_order_sheet: *mut crate::native::common::component::excel::ExcelSheet,
  #[doc = "source-name: GuildOrderSheetWaiter"]
  pub guild_order_sheet_waiter: *mut crate::native::common::component::excel::ExcelSheetWaiter
}
