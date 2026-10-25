// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SteamGamepadSoftKeyboard {
  pub __storage: [u8; 24]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SteamGamepadSoftKeyboard {
  #[doc = "source-name: Enabled"]
  pub const ENABLED_OFFSET: usize = 8;
  #[doc = "source-name: Enabled"]
  pub unsafe fn enabled(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENABLED_OFFSET).cast())
  }
  #[doc = "source-name: Enabled"]
  pub unsafe fn set_enabled(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ENABLED_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SteamGamepadSoftKeyboard {
  #[doc = "source-name: SoftKeyboardDeviceInterface"]
  pub const SOFT_KEYBOARD_DEVICE_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: SoftKeyboardDeviceInterface"]
  pub unsafe fn soft_keyboard_device_interface(
    &self
  ) -> crate::native::client::system::input::SoftKeyboardDeviceInterface {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SOFT_KEYBOARD_DEVICE_INTERFACE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SoftKeyboardDeviceInterface"]
  pub unsafe fn set_soft_keyboard_device_interface(
    &mut self,
    value: crate::native::client::system::input::SoftKeyboardDeviceInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SOFT_KEYBOARD_DEVICE_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SteamGamepadSoftKeyboard {
  #[doc = "source-name: TargetInputInterface"]
  pub const TARGET_INPUT_INTERFACE_OFFSET: usize = 16;
  #[doc = "source-name: TargetInputInterface"]
  pub unsafe fn target_input_interface(
    &self
  ) -> *mut crate::native::client::system::input::soft_keyboard_device_interface_members::SoftKeyboardInputInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_INPUT_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: TargetInputInterface"]
  pub unsafe fn set_target_input_interface(
    &mut self,
    value: *mut crate::native::client::system::input::soft_keyboard_device_interface_members::SoftKeyboardInputInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TARGET_INPUT_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SteamGamepadSoftKeyboard {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::system::input::soft_keyboards::steam_gamepad_soft_keyboard_members::SteamGamepadSoftKeyboardVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::system::input::soft_keyboards::steam_gamepad_soft_keyboard_members::SteamGamepadSoftKeyboardVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SteamGamepadSoftKeyboard {
  #[doc = "source-name: SoftKeyboardDeviceInterface.VirtualTable"]
  pub const BASE_SOFT_KEYBOARD_DEVICE_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: SoftKeyboardDeviceInterface.VirtualTable"]  pub unsafe fn base_soft_keyboard_device_interface_virtual_table_ptr(&self) -> *const *mut crate::native::client::system::input::soft_keyboard_device_interface_members::SoftKeyboardDeviceInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_SOFT_KEYBOARD_DEVICE_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
