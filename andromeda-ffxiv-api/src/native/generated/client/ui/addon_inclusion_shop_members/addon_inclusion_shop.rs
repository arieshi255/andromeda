// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct InclusionShopAtkValues {
  pub __pad_0: [u8; 4736],
  #[doc = "source-name: PinnedCurrencyIconId"]
  pub pinned_currency_icon_id: crate::native::component::gui::AtkValue,
  #[doc = "source-name: PinnedCurrencyCount"]
  pub pinned_currency_count: crate::native::component::gui::AtkValue,
  #[doc = "source-name: ItemCount"]
  pub item_count: crate::native::component::gui::AtkValue,
  #[doc = "source-name: _items"]
  pub _items:
    [crate::native::client::ui::addon_inclusion_shop_members::inclusion_shop_atk_values_members::InclusionShopItem; 60],
  pub __tail: [u8; 24960]
}
