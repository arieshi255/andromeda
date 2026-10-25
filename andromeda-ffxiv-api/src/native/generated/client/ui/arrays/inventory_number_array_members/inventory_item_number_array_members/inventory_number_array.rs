// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct ItemDye {
  pub __storage: [u8; 4]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemDye {
  #[doc = "source-name: B"]
  pub const B_OFFSET: usize = 1;
  #[doc = "source-name: B"]
  pub unsafe fn b(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::B_OFFSET).cast())
  }
  #[doc = "source-name: B"]
  pub unsafe fn set_b(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::B_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemDye {
  #[doc = "source-name: DyeFlags"]
  pub const DYE_FLAGS_OFFSET: usize = 0;
  #[doc = "source-name: DyeFlags"]
  pub unsafe fn dye_flags(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DYE_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: DyeFlags"]
  pub unsafe fn set_dye_flags(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DYE_FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemDye {
  #[doc = "source-name: G"]
  pub const G_OFFSET: usize = 2;
  #[doc = "source-name: G"]
  pub unsafe fn g(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::G_OFFSET).cast())
  }
  #[doc = "source-name: G"]
  pub unsafe fn set_g(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::G_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemDye {
  #[doc = "source-name: R"]
  pub const R_OFFSET: usize = 3;
  #[doc = "source-name: R"]
  pub unsafe fn r(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::R_OFFSET).cast())
  }
  #[doc = "source-name: R"]
  pub unsafe fn set_r(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::R_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemDye {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [i32; 1] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [i32; 1]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct ItemFlag {
  pub __storage: [u8; 4]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFlag {
  #[doc = "source-name: ItemType"]
  pub const ITEM_TYPE_OFFSET: usize = 0;
  #[doc = "source-name: ItemType"]
  pub unsafe fn item_type(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: ItemType"]
  pub unsafe fn set_item_type(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEM_TYPE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFlag {
  #[doc = "source-name: MirageFlag"]
  pub const MIRAGE_FLAG_OFFSET: usize = 3;
  #[doc = "source-name: MirageFlag"]
  pub unsafe fn mirage_flag(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MIRAGE_FLAG_OFFSET).cast())
  }
  #[doc = "source-name: MirageFlag"]
  pub unsafe fn set_mirage_flag(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MIRAGE_FLAG_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFlag {
  #[doc = "source-name: Wearable"]
  pub const WEARABLE_OFFSET: usize = 2;
  #[doc = "source-name: Wearable"]
  pub unsafe fn wearable(&self) -> crate::native::client::ui::arrays::inventory_number_array_members::inventory_item_number_array_members::item_flag_members::ItemWearableIcon{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WEARABLE_OFFSET).cast())
  }
  #[doc = "source-name: Wearable"]
  pub unsafe fn set_wearable(
    &mut self,
    value: crate::native::client::ui::arrays::inventory_number_array_members::inventory_item_number_array_members::item_flag_members::ItemWearableIcon
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::WEARABLE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFlag {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [i32; 1] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [i32; 1]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
