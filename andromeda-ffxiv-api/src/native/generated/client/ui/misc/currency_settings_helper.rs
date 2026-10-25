// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CurrencySettingsHelper {
  pub __storage: [u8; 24]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CurrencySettingsHelper {
  #[doc = "source-name: HasEntries"]
  pub const HAS_ENTRIES_OFFSET: usize = 22;
  #[doc = "source-name: HasEntries"]
  pub unsafe fn has_entries(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HAS_ENTRIES_OFFSET).cast())
  }
  #[doc = "source-name: HasEntries"]
  pub unsafe fn set_has_entries(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HAS_ENTRIES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CurrencySettingsHelper {
  #[doc = "source-name: HelperInterface"]
  pub const HELPER_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: HelperInterface"]
  pub unsafe fn helper_interface(&self) -> crate::native::client::ui::misc::HelperInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HELPER_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: HelperInterface"]
  pub unsafe fn set_helper_interface(&mut self, value: crate::native::client::ui::misc::HelperInterface) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HELPER_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CurrencySettingsHelper {
  #[doc = "source-name: NumEntries"]
  pub const NUM_ENTRIES_OFFSET: usize = 21;
  #[doc = "source-name: NumEntries"]
  pub unsafe fn num_entries(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUM_ENTRIES_OFFSET).cast())
  }
  #[doc = "source-name: NumEntries"]
  pub unsafe fn set_num_entries(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NUM_ENTRIES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CurrencySettingsHelper {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::misc::currency_settings_helper_members::CurrencySettingsHelperVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::misc::currency_settings_helper_members::CurrencySettingsHelperVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CurrencySettingsHelper {
  #[doc = "source-name: _rotation"]
  pub const _ROTATION_OFFSET: usize = 16;
  #[doc = "source-name: _rotation"]
  pub unsafe fn _rotation(&self) -> [u8; 5] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ROTATION_OFFSET).cast())
  }
  #[doc = "source-name: _rotation"]
  pub unsafe fn set__rotation(&mut self, value: [u8; 5]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ROTATION_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CurrencySettingsHelper {
  #[doc = "source-name: HelperInterface.UIModule"]
  pub const BASE_HELPER_INTERFACE_UI_MODULE_OFFSET: usize = 8;
  #[doc = "source-name: HelperInterface.UIModule"]
  pub unsafe fn base_helper_interface_ui_module_ptr(&self) -> *const *mut crate::native::client::ui::UIModule {
    (self as *const Self as *const u8)
      .add(Self::BASE_HELPER_INTERFACE_UI_MODULE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CurrencySettingsHelper {
  #[doc = "source-name: HelperInterface.VirtualTable"]
  pub const BASE_HELPER_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: HelperInterface.VirtualTable"]
  pub unsafe fn base_helper_interface_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::misc::helper_interface_members::HelperInterfaceVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_HELPER_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
