// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MouseDevice {
  pub __storage: [u8; 72]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MouseDevice {
  #[doc = "source-name: DirectInputDevice"]
  pub const DIRECT_INPUT_DEVICE_OFFSET: usize = 48;
  #[doc = "source-name: DirectInputDevice"]
  pub unsafe fn direct_input_device(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DIRECT_INPUT_DEVICE_OFFSET).cast())
  }
  #[doc = "source-name: DirectInputDevice"]
  pub unsafe fn set_direct_input_device(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DIRECT_INPUT_DEVICE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MouseDevice {
  #[doc = "source-name: GameWindow"]
  pub const GAME_WINDOW_OFFSET: usize = 64;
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
impl MouseDevice {
  #[doc = "source-name: IsAcquired"]
  pub const IS_ACQUIRED_OFFSET: usize = 56;
  #[doc = "source-name: IsAcquired"]
  pub unsafe fn is_acquired(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_ACQUIRED_OFFSET).cast())
  }
  #[doc = "source-name: IsAcquired"]
  pub unsafe fn set_is_acquired(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IS_ACQUIRED_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MouseDevice {
  #[doc = "source-name: MouseDeviceInterface"]
  pub const MOUSE_DEVICE_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: MouseDeviceInterface"]
  pub unsafe fn mouse_device_interface(&self) -> crate::native::client::system::input::MouseDeviceInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MOUSE_DEVICE_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: MouseDeviceInterface"]
  pub unsafe fn set_mouse_device_interface(
    &mut self,
    value: crate::native::client::system::input::MouseDeviceInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MOUSE_DEVICE_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MouseDevice {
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
impl MouseDevice {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::system::input::mouse_device_members::MouseDeviceVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::system::input::mouse_device_members::MouseDeviceVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MouseDevice {
  #[doc = "source-name: MouseDeviceInterface.VirtualTable"]
  pub const BASE_MOUSE_DEVICE_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: MouseDeviceInterface.VirtualTable"]
  pub unsafe fn base_mouse_device_interface_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::system::input::mouse_device_interface_members::MouseDeviceInterfaceVirtualTable
  {
    (self as *const Self as *const u8)
      .add(Self::BASE_MOUSE_DEVICE_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MouseDevice {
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
impl crate::native::client::system::input::MouseDevice {
  /// source-name: ProcessMouseInputMessage
  /// Generated native callable for ProcessMouseInputMessage.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn process_mouse_input_message_047581e928<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    h_wnd: isize,
    u_msg: u32,
    w_param: isize
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_047581e92825>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(isize, u32, isize) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(h_wnd, u_msg, w_param) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::input::MouseDevice {
  /// source-name: ScheduleCursorMove
  /// Generated native callable for ScheduleCursorMove.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn schedule_cursor_move_fcfe49a33b<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    x: i32,
    y: i32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_fcfe49a33ba5>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(i32, i32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(x, y) });
    }
  }
}