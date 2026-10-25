// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct InventoryCrystalNumberArray {
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  #[doc = "source-name: _stackCount"]
  pub _stack_count: u32,
  #[doc = "source-name: CrystalIndex"]
  pub crystal_index: u32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct InventoryItemNumberArray {
  pub __storage: [u8; 24]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryItemNumberArray {
  #[doc = "source-name: DyeSlot0"]
  pub const DYE_SLOT0_OFFSET: usize = 16;
  #[doc = "source-name: DyeSlot0"]
  pub unsafe fn dye_slot0(
    &self
  ) -> crate::native::client::ui::arrays::inventory_number_array_members::inventory_item_number_array_members::ItemDye
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DYE_SLOT0_OFFSET).cast())
  }
  #[doc = "source-name: DyeSlot0"]
  pub unsafe fn set_dye_slot0(
    &mut self,
    value: crate::native::client::ui::arrays::inventory_number_array_members::inventory_item_number_array_members::ItemDye
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DYE_SLOT0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryItemNumberArray {
  #[doc = "source-name: DyeSlot1"]
  pub const DYE_SLOT1_OFFSET: usize = 20;
  #[doc = "source-name: DyeSlot1"]
  pub unsafe fn dye_slot1(
    &self
  ) -> crate::native::client::ui::arrays::inventory_number_array_members::inventory_item_number_array_members::ItemDye
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DYE_SLOT1_OFFSET).cast())
  }
  #[doc = "source-name: DyeSlot1"]
  pub unsafe fn set_dye_slot1(
    &mut self,
    value: crate::native::client::ui::arrays::inventory_number_array_members::inventory_item_number_array_members::ItemDye
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DYE_SLOT1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryItemNumberArray {
  #[doc = "source-name: IconId"]
  pub const ICON_ID_OFFSET: usize = 0;
  #[doc = "source-name: IconId"]
  pub unsafe fn icon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ICON_ID_OFFSET).cast())
  }
  #[doc = "source-name: IconId"]
  pub unsafe fn set_icon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ICON_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryItemNumberArray {
  #[doc = "source-name: ItemFlags"]
  pub const ITEM_FLAGS_OFFSET: usize = 12;
  #[doc = "source-name: ItemFlags"]
  pub unsafe fn item_flags(
    &self
  ) -> crate::native::client::ui::arrays::inventory_number_array_members::inventory_item_number_array_members::ItemFlag
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: ItemFlags"]
  pub unsafe fn set_item_flags(
    &mut self,
    value: crate::native::client::ui::arrays::inventory_number_array_members::inventory_item_number_array_members::ItemFlag
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEM_FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryItemNumberArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [i32; 6] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [i32; 6]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryItemNumberArray {
  #[doc = "source-name: _stackCount"]
  pub const _STACK_COUNT_OFFSET: usize = 8;
  #[doc = "source-name: _stackCount"]
  pub unsafe fn _stack_count(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_STACK_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: _stackCount"]
  pub unsafe fn set__stack_count(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_STACK_COUNT_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct InventoryKeyItemNumberArray {
    #[doc = "source-name: IconId"]
    pub icon_id: u32,
    #[doc = "source-name: KeyItemFlags"]
    pub key_item_flags: crate::native::client::ui::arrays::inventory_number_array_members::inventory_key_item_number_array_members::InventoryKeyItemFlagsNumberArray,
    #[doc = "source-name: UnkFlags"]
    pub unk_flags: u32,
}
