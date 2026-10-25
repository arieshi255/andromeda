// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ContentRoulette {
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentRoulette {
  #[doc = "source-name: ContentInterface"]
  pub const CONTENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: ContentInterface"]
  pub unsafe fn content_interface(&self) -> crate::native::client::game::ui::ContentInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTENT_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: ContentInterface"]
  pub unsafe fn set_content_interface(&mut self, value: crate::native::client::game::ui::ContentInterface) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTENT_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentRoulette {
  #[doc = "source-name: ContentRouletteOpenRuleType"]
  pub const CONTENT_ROULETTE_OPEN_RULE_TYPE_OFFSET: usize = 9;
  #[doc = "source-name: ContentRouletteOpenRuleType"]
  pub unsafe fn content_roulette_open_rule_type(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONTENT_ROULETTE_OPEN_RULE_TYPE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ContentRouletteOpenRuleType"]
  pub unsafe fn set_content_roulette_open_rule_type(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONTENT_ROULETTE_OPEN_RULE_TYPE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentRoulette {
  #[doc = "source-name: ContentRouletteRowId"]
  pub const CONTENT_ROULETTE_ROW_ID_OFFSET: usize = 8;
  #[doc = "source-name: ContentRouletteRowId"]
  pub unsafe fn content_roulette_row_id(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTENT_ROULETTE_ROW_ID_OFFSET).cast())
  }
  #[doc = "source-name: ContentRouletteRowId"]
  pub unsafe fn set_content_roulette_row_id(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONTENT_ROULETTE_ROW_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentRoulette {
  #[doc = "source-name: Unlocked"]
  pub const UNLOCKED_OFFSET: usize = 10;
  #[doc = "source-name: Unlocked"]
  pub unsafe fn unlocked(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNLOCKED_OFFSET).cast())
  }
  #[doc = "source-name: Unlocked"]
  pub unsafe fn set_unlocked(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNLOCKED_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentRoulette {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::ui::content_roulette_members::ContentRouletteVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::ui::content_roulette_members::ContentRouletteVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentRoulette {
  #[doc = "source-name: ContentInterface.VirtualTable"]
  pub const BASE_CONTENT_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ContentInterface.VirtualTable"]
  pub unsafe fn base_content_interface_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::ui::content_interface_members::ContentInterfaceVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
