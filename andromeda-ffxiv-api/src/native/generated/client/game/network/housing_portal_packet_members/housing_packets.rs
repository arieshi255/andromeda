// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct HouseInfoEntry {
  #[doc = "source-name: HousePrice"]
  pub house_price: u32,
  #[doc = "source-name: InfoFlags"]
  pub info_flags: crate::native::client::game::network::housing_portal_packet_members::HouseInfoFlags,
  #[doc = "source-name: _houseAppeals"]
  pub _house_appeals: [u8; 3],
  #[doc = "source-name: _ownerName"]
  pub _owner_name: [u8; 32]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct HouseInfoFlags(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HouseInfoFlags {
  #[doc = "source-name: HasSearchComment"]
  pub const HAS_SEARCH_COMMENT: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HouseInfoFlags {
  #[doc = "source-name: HouseBuilt"]
  pub const HOUSE_BUILT: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HouseInfoFlags {
  #[doc = "source-name: OwnedByFC"]
  pub const OWNED_BY_FC: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HouseInfoFlags {
  #[doc = "source-name: PlotOwned"]
  pub const PLOT_OWNED: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HouseInfoFlags {
  #[doc = "source-name: VisitorsAllowed"]
  pub const VISITORS_ALLOWED: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HouseInfoFlags {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
