// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ComparedInventoryItem {
  #[doc = "source-name: Item"]
  pub item: crate::native::client::game::InventoryItem,
  #[doc = "source-name: CurrentSyncedJobLevel"]
  pub current_synced_job_level: u8,
  #[doc = "source-name: CurrentJobLevel"]
  pub current_job_level: u8,
  #[doc = "source-name: CurrentClassJobId"]
  pub current_class_job_id: u8,
  pub __tail: [u8; 5]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ComparedInventoryItemData {
  pub __storage: [u8; 1344]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComparedInventoryItemData {
  #[doc = "source-name: CrafterName"]
  pub const CRAFTER_NAME_OFFSET: usize = 104;
  #[doc = "source-name: CrafterName"]
  pub unsafe fn crafter_name(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CRAFTER_NAME_OFFSET).cast())
  }
  #[doc = "source-name: CrafterName"]
  pub unsafe fn set_crafter_name(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CRAFTER_NAME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComparedInventoryItemData {
  #[doc = "source-name: DyeCount"]
  pub const DYE_COUNT_OFFSET: usize = 1343;
  #[doc = "source-name: DyeCount"]
  pub unsafe fn dye_count(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DYE_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: DyeCount"]
  pub unsafe fn set_dye_count(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DYE_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComparedInventoryItemData {
  #[doc = "source-name: DyeNames"]
  pub const DYE_NAMES_OFFSET: usize = 208;
  #[doc = "source-name: DyeNames"]
  pub unsafe fn dye_names(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DYE_NAMES_OFFSET).cast())
  }
  #[doc = "source-name: DyeNames"]
  pub unsafe fn set_dye_names(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DYE_NAMES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComparedInventoryItemData {
  #[doc = "source-name: EquippableState"]
  pub const EQUIPPABLE_STATE_OFFSET: usize = 1342;
  #[doc = "source-name: EquippableState"]
  pub unsafe fn equippable_state(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EQUIPPABLE_STATE_OFFSET).cast())
  }
  #[doc = "source-name: EquippableState"]
  pub unsafe fn set_equippable_state(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EQUIPPABLE_STATE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComparedInventoryItemData {
  #[doc = "source-name: Gear"]
  pub const GEAR_OFFSET: usize = 1308;
  #[doc = "source-name: Gear"]
  pub unsafe fn gear(
    &self
  ) -> crate::native::client::ui::agent::agent_item_comp_members::compared_item_data_members::GearDataDelta {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GEAR_OFFSET).cast())
  }
  #[doc = "source-name: Gear"]
  pub unsafe fn set_gear(
    &mut self,
    value: crate::native::client::ui::agent::agent_item_comp_members::compared_item_data_members::GearDataDelta
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::GEAR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComparedInventoryItemData {
  #[doc = "source-name: GlamouredItemName"]
  pub const GLAMOURED_ITEM_NAME_OFFSET: usize = 0;
  #[doc = "source-name: GlamouredItemName"]
  pub unsafe fn glamoured_item_name(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GLAMOURED_ITEM_NAME_OFFSET).cast())
  }
  #[doc = "source-name: GlamouredItemName"]
  pub unsafe fn set_glamoured_item_name(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GLAMOURED_ITEM_NAME_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComparedInventoryItemData {
  #[doc = "source-name: ItemLevelRowId"]
  pub const ITEM_LEVEL_ROW_ID_OFFSET: usize = 1340;
  #[doc = "source-name: ItemLevelRowId"]
  pub unsafe fn item_level_row_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_LEVEL_ROW_ID_OFFSET).cast())
  }
  #[doc = "source-name: ItemLevelRowId"]
  pub unsafe fn set_item_level_row_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ITEM_LEVEL_ROW_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComparedInventoryItemData {
  #[doc = "source-name: Marketability"]
  pub const MARKETABILITY_OFFSET: usize = 936;
  #[doc = "source-name: Marketability"]
  pub unsafe fn marketability(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MARKETABILITY_OFFSET).cast())
  }
  #[doc = "source-name: Marketability"]
  pub unsafe fn set_marketability(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MARKETABILITY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComparedInventoryItemData {
  #[doc = "source-name: RepairItemName"]
  pub const REPAIR_ITEM_NAME_OFFSET: usize = 832;
  #[doc = "source-name: RepairItemName"]
  pub unsafe fn repair_item_name(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REPAIR_ITEM_NAME_OFFSET).cast())
  }
  #[doc = "source-name: RepairItemName"]
  pub unsafe fn set_repair_item_name(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::REPAIR_ITEM_NAME_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComparedInventoryItemData {
  #[doc = "source-name: Shield"]
  pub const SHIELD_OFFSET: usize = 1308;
  #[doc = "source-name: Shield"]
  pub unsafe fn shield(
    &self
  ) -> crate::native::client::ui::agent::agent_item_comp_members::compared_item_data_members::ShieldDataDelta {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHIELD_OFFSET).cast())
  }
  #[doc = "source-name: Shield"]
  pub unsafe fn set_shield(
    &mut self,
    value: crate::native::client::ui::agent::agent_item_comp_members::compared_item_data_members::ShieldDataDelta
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SHIELD_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComparedInventoryItemData {
  #[doc = "source-name: Unk410"]
  pub const UNK410_OFFSET: usize = 1040;
  #[doc = "source-name: Unk410"]
  pub unsafe fn unk410(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK410_OFFSET).cast())
  }
  #[doc = "source-name: Unk410"]
  pub unsafe fn set_unk410(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK410_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComparedInventoryItemData {
  #[doc = "source-name: Weapon"]
  pub const WEAPON_OFFSET: usize = 1308;
  #[doc = "source-name: Weapon"]
  pub unsafe fn weapon(
    &self
  ) -> crate::native::client::ui::agent::agent_item_comp_members::compared_item_data_members::WeaponDataDelta {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WEAPON_OFFSET).cast())
  }
  #[doc = "source-name: Weapon"]
  pub unsafe fn set_weapon(
    &mut self,
    value: crate::native::client::ui::agent::agent_item_comp_members::compared_item_data_members::WeaponDataDelta
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::WEAPON_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComparedInventoryItemData {
  #[doc = "source-name: _materiaNames"]
  pub const _MATERIA_NAMES_OFFSET: usize = 312;
  #[doc = "source-name: _materiaNames"]
  pub unsafe fn _materia_names(&self) -> [crate::native::client::system::string::Utf8String; 5] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_MATERIA_NAMES_OFFSET).cast())
  }
  #[doc = "source-name: _materiaNames"]
  pub unsafe fn set__materia_names(&mut self, value: [crate::native::client::system::string::Utf8String; 5]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_MATERIA_NAMES_OFFSET).cast(),
      value
    );
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct GearDataDelta {
  #[doc = "source-name: PhysicalDefense"]
  pub physical_defense: i32,
  #[doc = "source-name: MagicDefense"]
  pub magic_defense: i32,
  #[doc = "source-name: PhysicalDefenseDelta"]
  pub physical_defense_delta: i32,
  #[doc = "source-name: MagicDefenseDelta"]
  pub magic_defense_delta: i32,
  #[doc = "source-name: LeftRingSlotPhysicalDefense"]
  pub left_ring_slot_physical_defense: i32,
  #[doc = "source-name: LeftRingSlotMagicDefense"]
  pub left_ring_slot_magic_defense: i32,
  #[doc = "source-name: LeftRingSlotPhysicalDefenseDelta"]
  pub left_ring_slot_physical_defense_delta: i32,
  #[doc = "source-name: LeftRingSlotMagicDefenseDelta"]
  pub left_ring_slot_magic_defense_delta: i32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct ShieldDataDelta {
  #[doc = "source-name: Block"]
  pub block: i32,
  #[doc = "source-name: BlockDelta"]
  pub block_delta: i32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct WeaponDataDelta {
  #[doc = "source-name: PhysicalDamage"]
  pub physical_damage: i32,
  #[doc = "source-name: MagicDamage"]
  pub magic_damage: i32,
  #[doc = "source-name: Delay"]
  pub delay: i32,
  #[doc = "source-name: PhysicalDamageDelta"]
  pub physical_damage_delta: i32,
  #[doc = "source-name: MagicDamageDelta"]
  pub magic_damage_delta: i32
}
