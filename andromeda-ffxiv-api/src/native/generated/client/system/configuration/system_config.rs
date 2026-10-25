// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SystemConfig {
  #[doc = "source-name: SystemConfigBase"]
  pub system_config_base: crate::native::common::configuration::SystemConfig
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SystemConfig {
  #[doc = "source-name: SystemConfig.ConfigBase"]
  pub const BASE_SYSTEM_CONFIG_CONFIG_BASE_OFFSET: usize = 0;
  #[doc = "source-name: SystemConfig.ConfigBase"]
  pub unsafe fn base_system_config_config_base_ptr(&self) -> *const crate::native::common::configuration::ConfigBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_SYSTEM_CONFIG_CONFIG_BASE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SystemConfig {
  #[doc = "source-name: SystemConfig.ConfigCount"]
  pub const BASE_SYSTEM_CONFIG_CONFIG_COUNT_OFFSET: usize = 20;
  #[doc = "source-name: SystemConfig.ConfigCount"]
  pub unsafe fn base_system_config_config_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_SYSTEM_CONFIG_CONFIG_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SystemConfig {
  #[doc = "source-name: SystemConfig.ConfigEntry"]
  pub const BASE_SYSTEM_CONFIG_CONFIG_ENTRY_OFFSET: usize = 24;
  #[doc = "source-name: SystemConfig.ConfigEntry"]
  pub unsafe fn base_system_config_config_entry_ptr(
    &self
  ) -> *const *mut crate::native::common::configuration::ConfigEntry {
    (self as *const Self as *const u8)
      .add(Self::BASE_SYSTEM_CONFIG_CONFIG_ENTRY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SystemConfig {
  #[doc = "source-name: SystemConfig.Listener"]
  pub const BASE_SYSTEM_CONFIG_LISTENER_OFFSET: usize = 8;
  #[doc = "source-name: SystemConfig.Listener"]
  pub unsafe fn base_system_config_listener_ptr(
    &self
  ) -> *const *mut crate::native::common::configuration::config_base_members::ChangeEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_SYSTEM_CONFIG_LISTENER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SystemConfig {
  #[doc = "source-name: SystemConfig.UiConfig"]
  pub const BASE_SYSTEM_CONFIG_UI_CONFIG_OFFSET: usize = 280;
  #[doc = "source-name: SystemConfig.UiConfig"]
  pub unsafe fn base_system_config_ui_config_ptr(&self) -> *const crate::native::common::configuration::ConfigBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_SYSTEM_CONFIG_UI_CONFIG_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SystemConfig {
  #[doc = "source-name: SystemConfig.UiControlConfig"]
  pub const BASE_SYSTEM_CONFIG_UI_CONTROL_CONFIG_OFFSET: usize = 552;
  #[doc = "source-name: SystemConfig.UiControlConfig"]
  pub unsafe fn base_system_config_ui_control_config_ptr(
    &self
  ) -> *const crate::native::common::configuration::ConfigBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_SYSTEM_CONFIG_UI_CONTROL_CONFIG_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SystemConfig {
  #[doc = "source-name: SystemConfig.UiControlGamepadConfig"]
  pub const BASE_SYSTEM_CONFIG_UI_CONTROL_GAMEPAD_CONFIG_OFFSET: usize = 824;
  #[doc = "source-name: SystemConfig.UiControlGamepadConfig"]
  pub unsafe fn base_system_config_ui_control_gamepad_config_ptr(
    &self
  ) -> *const crate::native::common::configuration::ConfigBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_SYSTEM_CONFIG_UI_CONTROL_GAMEPAD_CONFIG_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::configuration::SystemConfig {
  /// source-name: GetLastWorldId
  /// Generated native callable for GetLastWorldId.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_last_world_id_d552553989<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d55255398991>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}