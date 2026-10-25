// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ConfigEventInterface {
    #[doc = "source-name: VirtualTable"]
    pub virtual_table: *mut crate::native::client::ui::misc::config_module_members::config_event_interface_members::ConfigEventInterfaceVirtualTable,
    #[doc = "source-name: NextInterface"]
    pub next_interface: *mut crate::native::client::ui::misc::config_module_members::ConfigEventInterface,
    #[doc = "source-name: Owner"]
    pub owner: *mut crate::native::client::ui::misc::ConfigModule,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Option {
  #[doc = "source-name: OptionId"]
  pub option_id: crate::native::client::ui::misc::ConfigOption,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: CategoryMask"]
  pub category_mask: u32,
  #[doc = "source-name: MaxValueIndex"]
  pub max_value_index: u32,
  #[doc = "source-name: BitIndex"]
  pub bit_index: u8,
  #[doc = "source-name: InvertValue"]
  pub invert_value: u8,
  pub __pad_1: [u8; 2],
  #[doc = "source-name: Handler"]
  pub handler: crate::native::client::ui::misc::config_module_members::option_members::OptionHandler
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct OptionValue {
  pub __tail: [u8; 16]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct ValueSet {
  pub __storage: [u8; 11936]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ValueSet {
  #[doc = "source-name: _values"]
  pub const _VALUES_OFFSET: usize = 0;
  #[doc = "source-name: _values"]
  pub unsafe fn _values(&self) -> [crate::native::component::gui::AtkValue; 746] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_VALUES_OFFSET).cast())
  }
  #[doc = "source-name: _values"]
  pub unsafe fn set__values(&mut self, value: [crate::native::component::gui::AtkValue; 746]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_VALUES_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::config_module_members::ConfigEventInterface {
  /// source-name: OnConfigChange
  /// Generated native callable for OnConfigChange.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn on_config_change_b3d5112d06<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    value_set_index: i32,
    has_client_select_data_config_flags: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b3d5112d06c7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_adjusted_receiver as *mut Self,
          value_set_index,
          has_client_select_data_config_flags
        )
      });
    }
  }
}