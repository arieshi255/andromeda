// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct EquipmentSlot(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EquipmentSlot {
  #[doc = "source-name: Body"]
  pub const BODY: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EquipmentSlot {
  #[doc = "source-name: Ears"]
  pub const EARS: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EquipmentSlot {
  #[doc = "source-name: Feet"]
  pub const FEET: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EquipmentSlot {
  #[doc = "source-name: Hands"]
  pub const HANDS: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EquipmentSlot {
  #[doc = "source-name: Head"]
  pub const HEAD: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EquipmentSlot {
  #[doc = "source-name: LFinger"]
  pub const L_FINGER: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EquipmentSlot {
  #[doc = "source-name: Legs"]
  pub const LEGS: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EquipmentSlot {
  #[doc = "source-name: Neck"]
  pub const NECK: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EquipmentSlot {
  #[doc = "source-name: RFinger"]
  pub const R_FINGER: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EquipmentSlot {
  #[doc = "source-name: Wrists"]
  pub const WRISTS: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EquipmentSlot {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct WeaponSlot(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WeaponSlot {
  #[doc = "source-name: MainHand"]
  pub const MAIN_HAND: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WeaponSlot {
  #[doc = "source-name: OffHand"]
  pub const OFF_HAND: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WeaponSlot {
  #[doc = "source-name: System"]
  pub const SYSTEM: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WeaponSlot {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}
