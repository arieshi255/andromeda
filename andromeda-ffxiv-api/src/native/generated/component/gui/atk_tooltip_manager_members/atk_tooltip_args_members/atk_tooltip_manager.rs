// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct AtkTooltipActionArgs {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: Id"]
  pub id: i32,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: Flags"]
  pub flags: i16,
  #[doc = "source-name: Kind"]
  pub kind: crate::native::client::enums::DetailKind,
  pub __tail: [u8; 1]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct AtkTooltipItemArgs {
  pub __storage: [u8; 24]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTooltipItemArgs {
  #[doc = "source-name: BuyQuantity"]
  pub const BUY_QUANTITY_OFFSET: usize = 16;
  #[doc = "source-name: BuyQuantity"]
  pub unsafe fn buy_quantity(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BUY_QUANTITY_OFFSET).cast())
  }
  #[doc = "source-name: BuyQuantity"]
  pub unsafe fn set_buy_quantity(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BUY_QUANTITY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTooltipItemArgs {
  #[doc = "source-name: Flag1"]
  pub const FLAG1_OFFSET: usize = 12;
  #[doc = "source-name: Flag1"]
  pub unsafe fn flag1(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAG1_OFFSET).cast())
  }
  #[doc = "source-name: Flag1"]
  pub unsafe fn set_flag1(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAG1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTooltipItemArgs {
  #[doc = "source-name: InventoryType"]
  pub const INVENTORY_TYPE_OFFSET: usize = 8;
  #[doc = "source-name: InventoryType"]
  pub unsafe fn inventory_type(&self) -> crate::native::client::game::InventoryType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INVENTORY_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: InventoryType"]
  pub unsafe fn set_inventory_type(&mut self, value: crate::native::client::game::InventoryType) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::INVENTORY_TYPE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTooltipItemArgs {
  #[doc = "source-name: ItemId"]
  pub const ITEM_ID_OFFSET: usize = 8;
  #[doc = "source-name: ItemId"]
  pub unsafe fn item_id(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_ID_OFFSET).cast())
  }
  #[doc = "source-name: ItemId"]
  pub unsafe fn set_item_id(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEM_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTooltipItemArgs {
  #[doc = "source-name: Kind"]
  pub const KIND_OFFSET: usize = 22;
  #[doc = "source-name: Kind"]
  pub unsafe fn kind(&self) -> crate::native::client::enums::DetailKind {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::KIND_OFFSET).cast())
  }
  #[doc = "source-name: Kind"]
  pub unsafe fn set_kind(&mut self, value: crate::native::client::enums::DetailKind) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::KIND_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTooltipItemArgs {
  #[doc = "source-name: Slot"]
  pub const SLOT_OFFSET: usize = 20;
  #[doc = "source-name: Slot"]
  pub unsafe fn slot(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SLOT_OFFSET).cast())
  }
  #[doc = "source-name: Slot"]
  pub unsafe fn set_slot(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SLOT_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct AtkTooltipLovmActionArgs {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: Id"]
  pub id: i32,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: Flags"]
  pub flags: i16,
  #[doc = "source-name: Kind"]
  pub kind: crate::native::client::enums::DetailKind,
  pub __tail: [u8; 1]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct AtkTooltipMiragePrismPrismItemArgs {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: Id"]
  pub id: i32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: SetItemSlot"]
  pub set_item_slot: i32,
  #[doc = "source-name: Index"]
  pub index: i16,
  #[doc = "source-name: Kind"]
  pub kind: crate::native::client::enums::DetailKind,
  pub __tail: [u8; 1]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkTooltipTextArgs {
  #[doc = "source-name: Text"]
  pub text: *const core::ffi::c_char,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: AtkArrayType"]
  pub atk_array_type: u32,
  pub __tail: [u8; 8]
}
