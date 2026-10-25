// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SalvageItemCategory(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SalvageItemCategory {
  #[doc = "source-name: ArmouryHeadBodyHands"]
  pub const ARMOURY_HEAD_BODY_HANDS: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SalvageItemCategory {
  #[doc = "source-name: ArmouryLegsFeet"]
  pub const ARMOURY_LEGS_FEET: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SalvageItemCategory {
  #[doc = "source-name: ArmouryMainOff"]
  pub const ARMOURY_MAIN_OFF: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SalvageItemCategory {
  #[doc = "source-name: ArmouryNeckEars"]
  pub const ARMOURY_NECK_EARS: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SalvageItemCategory {
  #[doc = "source-name: ArmouryWristsRings"]
  pub const ARMOURY_WRISTS_RINGS: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SalvageItemCategory {
  #[doc = "source-name: Equipped"]
  pub const EQUIPPED: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SalvageItemCategory {
  #[doc = "source-name: InventoryEquipment"]
  pub const INVENTORY_EQUIPMENT: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SalvageItemCategory {
  #[doc = "source-name: InventoryHousing"]
  pub const INVENTORY_HOUSING: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SalvageItemCategory {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SalvageListItem {
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: InventoryType"]
  pub inventory_type: crate::native::client::game::InventoryType,
  #[doc = "source-name: InventorySlot"]
  pub inventory_slot: u32,
  #[doc = "source-name: Quantity"]
  pub quantity: u32,
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: ClassJob"]
  pub class_job: u32,
  #[doc = "source-name: Flags"]
  pub flags: u8,
  pub __tail: [u8; 11]
}
