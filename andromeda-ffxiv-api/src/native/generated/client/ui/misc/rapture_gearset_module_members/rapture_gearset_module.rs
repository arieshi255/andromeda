// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct GearsetEntry {
  pub __storage: [u8; 452]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetEntry {
  #[doc = "source-name: BannerIndex"]
  pub const BANNER_INDEX_OFFSET: usize = 54;
  #[doc = "source-name: BannerIndex"]
  pub unsafe fn banner_index(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BANNER_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: BannerIndex"]
  pub unsafe fn set_banner_index(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BANNER_INDEX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetEntry {
  #[doc = "source-name: ClassJob"]
  pub const CLASS_JOB_OFFSET: usize = 49;
  #[doc = "source-name: ClassJob"]
  pub unsafe fn class_job(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CLASS_JOB_OFFSET).cast())
  }
  #[doc = "source-name: ClassJob"]
  pub unsafe fn set_class_job(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CLASS_JOB_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetEntry {
  #[doc = "source-name: Flags"]
  pub const FLAGS_OFFSET: usize = 55;
  #[doc = "source-name: Flags"]
  pub unsafe fn flags(&self) -> crate::native::client::ui::misc::rapture_gearset_module_members::GearsetFlag {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: Flags"]
  pub unsafe fn set_flags(
    &mut self,
    value: crate::native::client::ui::misc::rapture_gearset_module_members::GearsetFlag
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetEntry {
  #[doc = "source-name: GlamourSetLink"]
  pub const GLAMOUR_SET_LINK_OFFSET: usize = 50;
  #[doc = "source-name: GlamourSetLink"]
  pub unsafe fn glamour_set_link(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GLAMOUR_SET_LINK_OFFSET).cast())
  }
  #[doc = "source-name: GlamourSetLink"]
  pub unsafe fn set_glamour_set_link(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GLAMOUR_SET_LINK_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetEntry {
  #[doc = "source-name: Id"]
  pub const ID_OFFSET: usize = 0;
  #[doc = "source-name: Id"]
  pub unsafe fn id(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ID_OFFSET).cast())
  }
  #[doc = "source-name: Id"]
  pub unsafe fn set_id(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetEntry {
  #[doc = "source-name: ItemLevel"]
  pub const ITEM_LEVEL_OFFSET: usize = 52;
  #[doc = "source-name: ItemLevel"]
  pub unsafe fn item_level(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_LEVEL_OFFSET).cast())
  }
  #[doc = "source-name: ItemLevel"]
  pub unsafe fn set_item_level(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEM_LEVEL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetEntry {
  #[doc = "source-name: _glassesIds"]
  pub const _GLASSES_IDS_OFFSET: usize = 448;
  #[doc = "source-name: _glassesIds"]
  pub unsafe fn _glasses_ids(&self) -> [u16; 2] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_GLASSES_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _glassesIds"]
  pub unsafe fn set__glasses_ids(&mut self, value: [u16; 2]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_GLASSES_IDS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetEntry {
  #[doc = "source-name: _items"]
  pub const _ITEMS_OFFSET: usize = 56;
  #[doc = "source-name: _items"]
  pub unsafe fn _items(&self) -> [crate::native::client::ui::misc::rapture_gearset_module_members::GearsetItem; 14] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: _items"]
  pub unsafe fn set__items(
    &mut self,
    value: [crate::native::client::ui::misc::rapture_gearset_module_members::GearsetItem; 14]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ITEMS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetEntry {
  #[doc = "source-name: _name"]
  pub const _NAME_OFFSET: usize = 1;
  #[doc = "source-name: _name"]
  pub unsafe fn _name(&self) -> [u8; 48] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_NAME_OFFSET).cast())
  }
  #[doc = "source-name: _name"]
  pub unsafe fn set__name(&mut self, value: [u8; 48]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_NAME_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct GearsetFlag(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetFlag {
  #[doc = "source-name: Exists"]
  pub const EXISTS: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetFlag {
  #[doc = "source-name: HeadgearVisible"]
  pub const HEADGEAR_VISIBLE: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetFlag {
  #[doc = "source-name: MainHandMissing"]
  pub const MAIN_HAND_MISSING: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetFlag {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetFlag {
  #[doc = "source-name: Unknown02"]
  pub const UNKNOWN02: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetFlag {
  #[doc = "source-name: Unknown40"]
  pub const UNKNOWN40: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetFlag {
  #[doc = "source-name: Unknown80"]
  pub const UNKNOWN80: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetFlag {
  #[doc = "source-name: VisorEnabled"]
  pub const VISOR_ENABLED: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetFlag {
  #[doc = "source-name: WeaponsVisible"]
  pub const WEAPONS_VISIBLE: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetFlag {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct GearsetItem {
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: GlamourId"]
  pub glamour_id: u32,
  #[doc = "source-name: Stain0Id"]
  pub stain0_id: u8,
  #[doc = "source-name: Stain1Id"]
  pub stain1_id: u8,
  #[doc = "source-name: _materia"]
  pub _materia: [u16; 5],
  #[doc = "source-name: _materiaGrades"]
  pub _materia_grades: [u8; 5],
  #[doc = "source-name: Flags"]
  pub flags: crate::native::client::ui::misc::rapture_gearset_module_members::GearsetItemFlag,
  pub __tail: [u8; 2]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct GearsetItemFlag(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetItemFlag {
  #[doc = "source-name: AppearanceDiffers"]
  pub const APPEARANCE_DIFFERS: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetItemFlag {
  #[doc = "source-name: ColorDiffers"]
  pub const COLOR_DIFFERS: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetItemFlag {
  #[doc = "source-name: ItemMissing"]
  pub const ITEM_MISSING: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetItemFlag {
  #[doc = "source-name: MateriaDiffers"]
  pub const MATERIA_DIFFERS: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetItemFlag {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetItemFlag {
  #[doc = "source-name: Unknown02"]
  pub const UNKNOWN02: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetItemFlag {
  #[doc = "source-name: Unknown20"]
  pub const UNKNOWN20: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetItemFlag {
  #[doc = "source-name: Unknown40"]
  pub const UNKNOWN40: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetItemFlag {
  #[doc = "source-name: Unknown80"]
  pub const UNKNOWN80: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetItemFlag {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct GearsetItemIndex(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetItemIndex {
  #[doc = "source-name: Belt"]
  pub const BELT: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetItemIndex {
  #[doc = "source-name: Body"]
  pub const BODY: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetItemIndex {
  #[doc = "source-name: Ears"]
  pub const EARS: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetItemIndex {
  #[doc = "source-name: Feet"]
  pub const FEET: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetItemIndex {
  #[doc = "source-name: Hands"]
  pub const HANDS: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetItemIndex {
  #[doc = "source-name: Head"]
  pub const HEAD: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetItemIndex {
  #[doc = "source-name: Legs"]
  pub const LEGS: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetItemIndex {
  #[doc = "source-name: MainHand"]
  pub const MAIN_HAND: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetItemIndex {
  #[doc = "source-name: Neck"]
  pub const NECK: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetItemIndex {
  #[doc = "source-name: OffHand"]
  pub const OFF_HAND: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetItemIndex {
  #[doc = "source-name: RingLeft"]
  pub const RING_LEFT: Self = Self(12);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetItemIndex {
  #[doc = "source-name: RingRight"]
  pub const RING_RIGHT: Self = Self(11);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetItemIndex {
  #[doc = "source-name: SoulStone"]
  pub const SOUL_STONE: Self = Self(13);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetItemIndex {
  #[doc = "source-name: Wrists"]
  pub const WRISTS: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetItemIndex {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
