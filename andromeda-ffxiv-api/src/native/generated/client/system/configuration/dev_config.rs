// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DevConfig {
  #[doc = "source-name: DevConfigBase"]
  pub dev_config_base: crate::native::common::configuration::DevConfig
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DevConfig {
  #[doc = "source-name: DevConfig.ConfigBase"]
  pub const BASE_DEV_CONFIG_CONFIG_BASE_OFFSET: usize = 0;
  #[doc = "source-name: DevConfig.ConfigBase"]
  pub unsafe fn base_dev_config_config_base_ptr(&self) -> *const crate::native::common::configuration::ConfigBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_DEV_CONFIG_CONFIG_BASE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DevConfig {
  #[doc = "source-name: DevConfig.ConfigCount"]
  pub const BASE_DEV_CONFIG_CONFIG_COUNT_OFFSET: usize = 20;
  #[doc = "source-name: DevConfig.ConfigCount"]
  pub unsafe fn base_dev_config_config_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DEV_CONFIG_CONFIG_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DevConfig {
  #[doc = "source-name: DevConfig.ConfigEntry"]
  pub const BASE_DEV_CONFIG_CONFIG_ENTRY_OFFSET: usize = 24;
  #[doc = "source-name: DevConfig.ConfigEntry"]
  pub unsafe fn base_dev_config_config_entry_ptr(
    &self
  ) -> *const *mut crate::native::common::configuration::ConfigEntry {
    (self as *const Self as *const u8)
      .add(Self::BASE_DEV_CONFIG_CONFIG_ENTRY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DevConfig {
  #[doc = "source-name: DevConfig.Listener"]
  pub const BASE_DEV_CONFIG_LISTENER_OFFSET: usize = 8;
  #[doc = "source-name: DevConfig.Listener"]
  pub unsafe fn base_dev_config_listener_ptr(
    &self
  ) -> *const *mut crate::native::common::configuration::config_base_members::ChangeEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_DEV_CONFIG_LISTENER_OFFSET)
      .cast()
  }
}
