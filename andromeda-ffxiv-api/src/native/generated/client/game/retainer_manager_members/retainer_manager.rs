// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Retainer {
  #[doc = "source-name: RetainerId"]
  pub retainer_id: u64,
  #[doc = "source-name: _name"]
  pub _name: [u8; 32],
  #[doc = "source-name: Available"]
  pub available: u8,
  #[doc = "source-name: ClassJob"]
  pub class_job: u8,
  #[doc = "source-name: Level"]
  pub level: u8,
  #[doc = "source-name: ItemCount"]
  pub item_count: u8,
  #[doc = "source-name: Gil"]
  pub gil: u32,
  #[doc = "source-name: Town"]
  pub town: crate::native::client::game::retainer_manager_members::RetainerTown,
  #[doc = "source-name: MarketItemCount"]
  pub market_item_count: u8,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: MarketExpire"]
  pub market_expire: u32,
  #[doc = "source-name: VentureId"]
  pub venture_id: u16,
  pub __pad_1: [u8; 2],
  #[doc = "source-name: VentureComplete"]
  pub venture_complete: u32,
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct RetainerTown(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RetainerTown {
  #[doc = "source-name: Crystarium"]
  pub const CRYSTARIUM: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RetainerTown {
  #[doc = "source-name: Gridania"]
  pub const GRIDANIA: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RetainerTown {
  #[doc = "source-name: Ishgard"]
  pub const ISHGARD: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RetainerTown {
  #[doc = "source-name: Kugane"]
  pub const KUGANE: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RetainerTown {
  #[doc = "source-name: LimsaLominsa"]
  pub const LIMSA_LOMINSA: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RetainerTown {
  #[doc = "source-name: OldSharlayan"]
  pub const OLD_SHARLAYAN: Self = Self(12);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RetainerTown {
  #[doc = "source-name: Uldah"]
  pub const ULDAH: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RetainerTown {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
