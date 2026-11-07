// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::system::input::PadDeviceInterface {
  /// Readable binding for `clear_pad_data_80710d2432`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn clear_pad_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::clear_pad_data_80710d2432::<P>(receiver, context) }
  }
}
impl crate::native::client::system::input::PadDeviceInterface {
  /// Readable binding for `deinitialize_81457e5f14`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn deinitialize<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::deinitialize_81457e5f14::<P>(receiver, context) }
  }
}
impl crate::native::client::system::input::PadDeviceInterface {
  /// Readable binding for `dtor_893b4d44e7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<
    *mut crate::native::client::system::input::PadDeviceInterface,
    crate::native::support::CallError
  > {
    unsafe { Self::dtor_893b4d44e7::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::input::PadDeviceInterface {
  /// Readable binding for `get_active_device_index_72dbc5015c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_active_device_index<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_active_device_index_72dbc5015c::<P>(receiver, context) }
  }
}
impl crate::native::client::system::input::PadDeviceInterface {
  /// Readable binding for `get_data_497be07584`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::client::system::input::GamepadInputData,
    crate::native::support::CallError
  > {
    unsafe { Self::get_data_497be07584::<P>(receiver, context) }
  }
}
impl crate::native::client::system::input::PadDeviceInterface {
  /// Readable binding for `get_number_of_devices_ef5547dee4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_number_of_devices<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_number_of_devices_ef5547dee4::<P>(receiver, context) }
  }
}
impl crate::native::client::system::input::PadDeviceInterface {
  /// Readable binding for `get_pov_input_disabled_1f99adc957`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_pov_input_disabled<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_pov_input_disabled_1f99adc957::<P>(receiver, context) }
  }
}
impl crate::native::client::system::input::PadDeviceInterface {
  /// Readable binding for `initialize_af6b8c2a4f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn initialize<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::configuration::SystemConfig,
    arg1: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::initialize_af6b8c2a4f::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::system::input::PadDeviceInterface {
  /// Readable binding for `is_dual_sense_39fe0ac76d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_dual_sense<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_dual_sense_39fe0ac76d::<P>(receiver, context) }
  }
}
impl crate::native::client::system::input::PadDeviceInterface {
  /// Readable binding for `is_dual_shock4_3504156251`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_dual_shock4<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_dual_shock4_3504156251::<P>(receiver, context) }
  }
}
impl crate::native::client::system::input::PadDeviceInterface {
  /// Readable binding for `load_input_mapping_861aa7d941`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn load_input_mapping<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::load_input_mapping_861aa7d941::<P>(receiver, context) }
  }
}
impl crate::native::client::system::input::PadDeviceInterface {
  /// Readable binding for `poll_9a1e3529cf`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn poll<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<isize, crate::native::support::CallError> {
    unsafe { Self::poll_9a1e3529cf::<P>(receiver, context) }
  }
}
impl crate::native::client::system::input::PadDeviceInterface {
  /// Readable binding for `reset_input_mapping_86c1f84486`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn reset_input_mapping<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::reset_input_mapping_86c1f84486::<P>(receiver, context) }
  }
}
impl crate::native::client::system::input::PadDeviceInterface {
  /// Readable binding for `set_active_device_b783cdc166`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_active_device<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_active_device_b783cdc166::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::input::PadDeviceInterface {
  /// Readable binding for `set_pov_input_disabled_8022079d38`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_pov_input_disabled<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_pov_input_disabled_8022079d38::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::input::PadDeviceInterface {
  /// Readable binding for `set_vibration_ca1a12a559`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_vibration<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_vibration_ca1a12a559::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::system::input::PadDeviceInterface {
  /// Readable binding for `update_ea2f719ab1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_ea2f719ab1::<P>(receiver, context) }
  }
}
impl crate::native::client::system::input::SoftKeyboardDeviceInterface {
  /// Readable binding for `close_soft_keyboard_0e74841ae2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn close_soft_keyboard<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::close_soft_keyboard_0e74841ae2::<P>(receiver, context) }
  }
}
impl crate::native::client::system::input::SoftKeyboardDeviceInterface {
  /// Readable binding for `disable_ab7e6efdd7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn disable<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::disable_ab7e6efdd7::<P>(receiver, context) }
  }
}
impl crate::native::client::system::input::SoftKeyboardDeviceInterface {
  /// Readable binding for `dtor_d211903afa`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<
    *mut crate::native::client::system::input::SoftKeyboardDeviceInterface,
    crate::native::support::CallError
  > {
    unsafe { Self::dtor_d211903afa::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::input::SoftKeyboardDeviceInterface {
  /// Readable binding for `dump_input_735ac2723f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dump_input<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::dump_input_735ac2723f::<P>(receiver, context) }
  }
}
impl crate::native::client::system::input::SoftKeyboardDeviceInterface {
  /// Readable binding for `enable_685cf16a65`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn enable<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::enable_685cf16a65::<P>(receiver, context) }
  }
}
impl crate::native::client::system::input::SoftKeyboardDeviceInterface {
  /// Readable binding for `is_enabled_ed47399a22`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_enabled<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_enabled_ed47399a22::<P>(receiver, context) }
  }
}
impl crate::native::client::system::input::SoftKeyboardDeviceInterface {
  /// Readable binding for `is_soft_keyboard_open_78fa635721`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_soft_keyboard_open<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_soft_keyboard_open_78fa635721::<P>(receiver, context) }
  }
}
impl crate::native::client::system::input::SoftKeyboardDeviceInterface {
  /// Readable binding for `open_soft_keyboard_885d4cff63`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn open_soft_keyboard<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::input::soft_keyboard_device_interface_members::SoftKeyboardInputInterface
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::open_soft_keyboard_885d4cff63::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::input::soft_keyboard_device_interface_members::SoftKeyboardInputInterface {
  /// Readable binding for `dtor_7297a43f3e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<
    *mut crate::native::client::system::input::soft_keyboard_device_interface_members::SoftKeyboardInputInterface,
    crate::native::support::CallError
  > {
    unsafe { Self::dtor_7297a43f3e::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::input::soft_keyboard_device_interface_members::SoftKeyboardInputInterface {
  /// Readable binding for `get_input_max_length_caee2ac16b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_input_max_length<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_input_max_length_caee2ac16b::<P>(receiver, context) }
  }
}
impl crate::native::client::system::input::soft_keyboard_device_interface_members::SoftKeyboardInputInterface {
  /// Readable binding for `write_string_2af2d2ec78`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn write_string<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::string::Utf8String
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::write_string_2af2d2ec78::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::memory::IMemoryModule {
  /// Readable binding for `aligned_malloc_a366c3f13b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn aligned_malloc<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::memory::IMemorySpace,
    arg1: u64,
    arg2: u64
  ) -> core::result::Result<*mut core::ffi::c_void, crate::native::support::CallError> {
    unsafe { Self::aligned_malloc_a366c3f13b::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::system::memory::IMemoryModule {
  /// Readable binding for `aligned_malloc2_2895880c35`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn aligned_malloc2<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::memory::IMemorySpace,
    arg1: u64,
    arg2: u64,
    arg3: u8
  ) -> core::result::Result<*mut core::ffi::c_void, crate::native::support::CallError> {
    unsafe { Self::aligned_malloc2_2895880c35::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::client::system::memory::IMemoryModule {
  /// Readable binding for `aligned_realloc_38491c00e5`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn aligned_realloc<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void,
    arg1: u64,
    arg2: u64
  ) -> core::result::Result<*mut core::ffi::c_void, crate::native::support::CallError> {
    unsafe { Self::aligned_realloc_38491c00e5::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::system::memory::IMemoryModule {
  /// Readable binding for `dtor_952dab9eeb`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<*mut crate::native::client::system::memory::IMemoryModule, crate::native::support::CallError>
  {
    unsafe { Self::dtor_952dab9eeb::<P>(receiver, context, arg0) }
  }
}
