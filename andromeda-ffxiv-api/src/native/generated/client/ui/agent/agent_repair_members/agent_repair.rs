// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct ItemEntry {
  #[doc = "source-name: InventoryType"]
  pub inventory_type: crate::native::client::game::InventoryType,
  #[doc = "source-name: Slot"]
  pub slot: i32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ItemFilter(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFilter {
  #[doc = "source-name: ArmouryHeadBodyHands"]
  pub const ARMOURY_HEAD_BODY_HANDS: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFilter {
  #[doc = "source-name: ArmouryLegsFeet"]
  pub const ARMOURY_LEGS_FEET: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFilter {
  #[doc = "source-name: ArmouryMainHandOffHand"]
  pub const ARMOURY_MAIN_HAND_OFF_HAND: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFilter {
  #[doc = "source-name: ArmouryNeckEars"]
  pub const ARMOURY_NECK_EARS: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFilter {
  #[doc = "source-name: ArmouryWristsRing"]
  pub const ARMOURY_WRISTS_RING: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFilter {
  #[doc = "source-name: Equipped"]
  pub const EQUIPPED: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFilter {
  #[doc = "source-name: Inventory"]
  pub const INVENTORY: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFilter {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(-1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFilter {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct RepairEntry {
  #[doc = "source-name: InventoryType"]
  pub inventory_type: u32,
  #[doc = "source-name: Slot"]
  pub slot: u32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct RepairItemInfo {
  #[doc = "source-name: InventoryType"]
  pub inventory_type: i32,
  #[doc = "source-name: Slot"]
  pub slot: u16,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: ItemId"]
  pub item_id: i32,
  pub __tail: [u8; 4]
}
