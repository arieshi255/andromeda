// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct KeyboardDevice {
  pub __storage: [u8; 64]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl KeyboardDevice {
  #[doc = "source-name: GameWindow"]
  pub const GAME_WINDOW_OFFSET: usize = 40;
  #[doc = "source-name: GameWindow"]
  pub unsafe fn game_window(&self) -> *mut crate::native::client::system::framework::GameWindow {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GAME_WINDOW_OFFSET).cast())
  }
  #[doc = "source-name: GameWindow"]
  pub unsafe fn set_game_window(&mut self, value: *mut crate::native::client::system::framework::GameWindow) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::GAME_WINDOW_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl KeyboardDevice {
  #[doc = "source-name: IsKeyboardConnected"]
  pub const IS_KEYBOARD_CONNECTED_OFFSET: usize = 48;
  #[doc = "source-name: IsKeyboardConnected"]
  pub unsafe fn is_keyboard_connected(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_KEYBOARD_CONNECTED_OFFSET).cast())
  }
  #[doc = "source-name: IsKeyboardConnected"]
  pub unsafe fn set_is_keyboard_connected(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_KEYBOARD_CONNECTED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl KeyboardDevice {
  #[doc = "source-name: KeyboardDeviceInterface"]
  pub const KEYBOARD_DEVICE_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: KeyboardDeviceInterface"]
  pub unsafe fn keyboard_device_interface(&self) -> crate::native::client::system::input::KeyboardDeviceInterface {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::KEYBOARD_DEVICE_INTERFACE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: KeyboardDeviceInterface"]
  pub unsafe fn set_keyboard_device_interface(
    &mut self,
    value: crate::native::client::system::input::KeyboardDeviceInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::KEYBOARD_DEVICE_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl KeyboardDevice {
  #[doc = "source-name: RepeatCounter"]
  pub const REPEAT_COUNTER_OFFSET: usize = 8;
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
impl KeyboardDevice {
  #[doc = "source-name: UnkThread"]
  pub const UNK_THREAD_OFFSET: usize = 56;
  #[doc = "source-name: UnkThread"]
  pub unsafe fn unk_thread(&self) -> *mut crate::native::client::system::threading::Thread {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_THREAD_OFFSET).cast())
  }
  #[doc = "source-name: UnkThread"]
  pub unsafe fn set_unk_thread(&mut self, value: *mut crate::native::client::system::threading::Thread) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_THREAD_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl KeyboardDevice {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::system::input::keyboard_device_members::KeyboardDeviceVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::system::input::keyboard_device_members::KeyboardDeviceVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl KeyboardDevice {
  #[doc = "source-name: KeyboardDeviceInterface.VirtualTable"]
  pub const BASE_KEYBOARD_DEVICE_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: KeyboardDeviceInterface.VirtualTable"]  pub unsafe fn base_keyboard_device_interface_virtual_table_ptr(&self) -> *const *mut crate::native::client::system::input::keyboard_device_interface_members::KeyboardDeviceInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_KEYBOARD_DEVICE_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl KeyboardDevice {
  #[doc = "source-name: RepeatCounter.InputDevice"]
  pub const BASE_REPEAT_COUNTER_INPUT_DEVICE_OFFSET: usize = 8;
  #[doc = "source-name: RepeatCounter.InputDevice"]
  pub unsafe fn base_repeat_counter_input_device_ptr(
    &self
  ) -> *const crate::native::client::system::input::InputDevice {
    (self as *const Self as *const u8)
      .add(Self::BASE_REPEAT_COUNTER_INPUT_DEVICE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::input::KeyboardDevice {
  /// source-name: ProcessKeyboardInputMessage
  /// Generated native callable for ProcessKeyboardInputMessage.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn process_keyboard_input_message_d171493adb<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    h_wnd: isize,
    u_msg: u32,
    w_param: isize,
    l_param: isize
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d171493adbe0>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(isize, u32, isize, isize) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(h_wnd, u_msg, w_param, l_param) });
    }
  }
}