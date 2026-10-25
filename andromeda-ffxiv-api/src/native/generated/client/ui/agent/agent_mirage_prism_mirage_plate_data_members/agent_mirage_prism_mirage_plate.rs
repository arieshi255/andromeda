// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct DispellItem {
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct GlamourPlate {
  pub __storage: [u8; 720]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GlamourPlate {
  #[doc = "source-name: _items"]
  pub const _ITEMS_OFFSET: usize = 0;
  #[doc = "source-name: _items"]
  pub unsafe fn _items(
    &self
  ) -> [crate::native::client::ui::agent::agent_mirage_prism_mirage_plate_data_members::MiragePlateItem; 12] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: _items"]
  pub unsafe fn set__items(
    &mut self,
    value: [crate::native::client::ui::agent::agent_mirage_prism_mirage_plate_data_members::MiragePlateItem; 12]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ITEMS_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ItemFlag(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFlag {
  #[doc = "source-name: CanNotGlamour"]
  pub const CAN_NOT_GLAMOUR: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFlag {
  #[doc = "source-name: CanNotTryOn"]
  pub const CAN_NOT_TRY_ON: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFlag {
  #[doc = "source-name: HasStain0"]
  pub const HAS_STAIN0: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFlag {
  #[doc = "source-name: HasStain1"]
  pub const HAS_STAIN1: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFlag {
  #[doc = "source-name: IsStainLocked"]
  pub const IS_STAIN_LOCKED: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFlag {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFlag {
  #[doc = "source-name: Restricted"]
  pub const RESTRICTED: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFlag {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ItemSource(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemSource {
  #[doc = "source-name: Cabinet"]
  pub const CABINET: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemSource {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemSource {
  #[doc = "source-name: PrismBox"]
  pub const PRISM_BOX: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemSource {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct MiragePlateItem {
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: SourceId"]
  pub source_id: u32,
  #[doc = "source-name: Source"]
  pub source: crate::native::client::ui::agent::agent_mirage_prism_mirage_plate_data_members::ItemSource,
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  #[doc = "source-name: Flags"]
  pub flags: crate::native::client::ui::agent::agent_mirage_prism_mirage_plate_data_members::ItemFlag,
  #[doc = "source-name: EquipSlotCategory"]
  pub equip_slot_category: u32,
  #[doc = "source-name: _stainIds"]
  pub _stain_ids: [u8; 2],
  #[doc = "source-name: _pendingStainIds"]
  pub _pending_stain_ids: [u8; 2],
  #[doc = "source-name: StainState"]
  pub stain_state: u8,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: _pendingStainItemIds"]
  pub _pending_stain_item_ids: [u32; 2],
  #[doc = "source-name: _pendingStainInventoryTypes"]
  pub _pending_stain_inventory_types: [crate::native::client::game::InventoryType; 2],
  #[doc = "source-name: _pendingStainInventorySlots"]
  pub _pending_stain_inventory_slots: [u16; 2],
  #[doc = "source-name: _isPendingStainFromInventoryItem"]
  pub _is_pending_stain_from_inventory_item: [u8; 2],
  #[doc = "source-name: _isPendingStainFromItemId"]
  pub _is_pending_stain_from_item_id: [u8; 2],
  pub __tail: [u8; 4]
}
