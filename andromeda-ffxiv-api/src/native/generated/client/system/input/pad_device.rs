// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PadDevice {
  pub __storage: [u8; 20360]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PadDevice {
  #[doc = "source-name: ActiveGamepadDeviceIndex"]
  pub const ACTIVE_GAMEPAD_DEVICE_INDEX_OFFSET: usize = 1088;
  #[doc = "source-name: ActiveGamepadDeviceIndex"]
  pub unsafe fn active_gamepad_device_index(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::ACTIVE_GAMEPAD_DEVICE_INDEX_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ActiveGamepadDeviceIndex"]
  pub unsafe fn set_active_gamepad_device_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ACTIVE_GAMEPAD_DEVICE_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PadDevice {
  #[doc = "source-name: GamepadDevices"]
  pub const GAMEPAD_DEVICES_OFFSET: usize = 72;
  #[doc = "source-name: GamepadDevices"]
  pub unsafe fn gamepad_devices(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_system_input_paddevice_gamepaddevice {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GAMEPAD_DEVICES_OFFSET).cast())
  }
  #[doc = "source-name: GamepadDevices"]
  pub unsafe fn set_gamepad_devices(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_system_input_paddevice_gamepaddevice
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GAMEPAD_DEVICES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PadDevice {
  #[doc = "source-name: GamepadDevices2"]
  pub const GAMEPAD_DEVICES2_OFFSET: usize = 96;
  #[doc = "source-name: GamepadDevices2"]
  pub unsafe fn gamepad_devices2(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_system_input_paddevice_gamepaddevice {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GAMEPAD_DEVICES2_OFFSET).cast())
  }
  #[doc = "source-name: GamepadDevices2"]
  pub unsafe fn set_gamepad_devices2(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_system_input_paddevice_gamepaddevice
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GAMEPAD_DEVICES2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PadDevice {
  #[doc = "source-name: GamepadInputData"]
  pub const GAMEPAD_INPUT_DATA_OFFSET: usize = 120;
  #[doc = "source-name: GamepadInputData"]
  pub unsafe fn gamepad_input_data(&self) -> crate::native::client::system::input::GamepadInputData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GAMEPAD_INPUT_DATA_OFFSET).cast())
  }
  #[doc = "source-name: GamepadInputData"]
  pub unsafe fn set_gamepad_input_data(&mut self, value: crate::native::client::system::input::GamepadInputData) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GAMEPAD_INPUT_DATA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PadDevice {
  #[doc = "source-name: InputDevice"]
  pub const INPUT_DEVICE_OFFSET: usize = 24;
  #[doc = "source-name: InputDevice"]
  pub unsafe fn input_device(&self) -> crate::native::client::system::input::InputDevice {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INPUT_DEVICE_OFFSET).cast())
  }
  #[doc = "source-name: InputDevice"]
  pub unsafe fn set_input_device(&mut self, value: crate::native::client::system::input::InputDevice) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::INPUT_DEVICE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PadDevice {
  #[doc = "source-name: PadDeviceInterface"]
  pub const PAD_DEVICE_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: PadDeviceInterface"]
  pub unsafe fn pad_device_interface(&self) -> crate::native::client::system::input::PadDeviceInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PAD_DEVICE_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: PadDeviceInterface"]
  pub unsafe fn set_pad_device_interface(&mut self, value: crate::native::client::system::input::PadDeviceInterface) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PAD_DEVICE_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PadDevice {
  #[doc = "source-name: RepeatCounter"]
  pub const REPEAT_COUNTER_OFFSET: usize = 32;
  #[doc = "source-name: RepeatCounter"]
  pub unsafe fn repeat_counter(&self) -> crate::native::client::system::input::RepeatCounter {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REPEAT_COUNTER_OFFSET).cast())
  }
  #[doc = "source-name: RepeatCounter"]
  pub unsafe fn set_repeat_counter(&mut self, value: crate::native::client::system::input::RepeatCounter) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::REPEAT_COUNTER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PadDevice {
  #[doc = "source-name: Settings"]
  pub const SETTINGS_OFFSET: usize = 708;
  #[doc = "source-name: Settings"]
  pub unsafe fn settings(&self) -> crate::native::client::system::input::pad_device_members::PadSettings {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SETTINGS_OFFSET).cast())
  }
  #[doc = "source-name: Settings"]
  pub unsafe fn set_settings(&mut self, value: crate::native::client::system::input::pad_device_members::PadSettings) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SETTINGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PadDevice {
  #[doc = "source-name: SystemConfig"]
  pub const SYSTEM_CONFIG_OFFSET: usize = 1080;
  #[doc = "source-name: SystemConfig"]
  pub unsafe fn system_config(&self) -> *mut crate::native::client::system::configuration::SystemConfig {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SYSTEM_CONFIG_OFFSET).cast())
  }
  #[doc = "source-name: SystemConfig"]
  pub unsafe fn set_system_config(&mut self, value: *mut crate::native::client::system::configuration::SystemConfig) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SYSTEM_CONFIG_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PadDevice {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::system::input::pad_device_members::PadDeviceVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::system::input::pad_device_members::PadDeviceVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PadDevice {
  #[doc = "source-name: PadDeviceInterface.VirtualTable"]
  pub const BASE_PAD_DEVICE_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: PadDeviceInterface.VirtualTable"]
  pub unsafe fn base_pad_device_interface_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::system::input::pad_device_interface_members::PadDeviceInterfaceVirtualTable
  {
    (self as *const Self as *const u8)
      .add(Self::BASE_PAD_DEVICE_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PadDevice {
  #[doc = "source-name: RepeatCounter.InputDevice"]
  pub const BASE_REPEAT_COUNTER_INPUT_DEVICE_OFFSET: usize = 32;
  #[doc = "source-name: RepeatCounter.InputDevice"]
  pub unsafe fn base_repeat_counter_input_device_ptr(
    &self
  ) -> *const crate::native::client::system::input::InputDevice {
    (self as *const Self as *const u8)
      .add(Self::BASE_REPEAT_COUNTER_INPUT_DEVICE_OFFSET)
      .cast()
  }
}
