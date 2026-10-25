// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct FilterCategory(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FilterCategory {
  #[doc = "source-name: ArmouryHeadBodyHands"]
  pub const ARMOURY_HEAD_BODY_HANDS: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FilterCategory {
  #[doc = "source-name: ArmouryLegsFeet"]
  pub const ARMOURY_LEGS_FEET: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FilterCategory {
  #[doc = "source-name: ArmouryNeckEars"]
  pub const ARMOURY_NECK_EARS: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FilterCategory {
  #[doc = "source-name: ArmouryWeapon"]
  pub const ARMOURY_WEAPON: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FilterCategory {
  #[doc = "source-name: ArmouryWristRing"]
  pub const ARMOURY_WRIST_RING: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FilterCategory {
  #[doc = "source-name: Equipped"]
  pub const EQUIPPED: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FilterCategory {
  #[doc = "source-name: Inventory"]
  pub const INVENTORY: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FilterCategory {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(-1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FilterCategory {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MateriaAttachData {
  pub __pad_0: [u8; 48],
  #[doc = "source-name: ConfirmationText"]
  pub confirmation_text: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: ItemArraySorted"]
  pub item_array_sorted: *mut *mut crate::native::client::ui::agent::agent_materia_attach_members::MateriaAttachEntry,
  #[doc = "source-name: MateriaArraySorted"]
  pub materia_array_sorted:
    *mut *mut crate::native::client::ui::agent::agent_materia_attach_members::MateriaAttachEntry,
  #[doc = "source-name: ItemArray"]
  pub item_array: *mut crate::native::client::ui::agent::agent_materia_attach_members::MateriaAttachEntry,
  #[doc = "source-name: MateriaArray"]
  pub materia_array: *mut crate::native::client::ui::agent::agent_materia_attach_members::MateriaAttachEntry
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MateriaAttachEntry {
  #[doc = "source-name: Item"]
  pub item: *mut crate::native::client::game::InventoryItem,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Index"]
  pub index: i16,
  #[doc = "source-name: ItemLevel"]
  pub item_level: i16
}
