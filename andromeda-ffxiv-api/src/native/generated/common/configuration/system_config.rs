// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SystemConfig {
  #[doc = "source-name: ConfigBase"]
  pub config_base: crate::native::common::configuration::ConfigBase,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: UiConfig"]
  pub ui_config: crate::native::common::configuration::ConfigBase,
  #[doc = "source-name: UiControlConfig"]
  pub ui_control_config: crate::native::common::configuration::ConfigBase,
  #[doc = "source-name: UiControlGamepadConfig"]
  pub ui_control_gamepad_config: crate::native::common::configuration::ConfigBase,
  pub __tail: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SystemConfig {
  #[doc = "source-name: ConfigBase.ConfigCount"]
  pub const BASE_CONFIG_BASE_CONFIG_COUNT_OFFSET: usize = 20;
  #[doc = "source-name: ConfigBase.ConfigCount"]
  pub unsafe fn base_config_base_config_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONFIG_BASE_CONFIG_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SystemConfig {
  #[doc = "source-name: ConfigBase.ConfigEntry"]
  pub const BASE_CONFIG_BASE_CONFIG_ENTRY_OFFSET: usize = 24;
  #[doc = "source-name: ConfigBase.ConfigEntry"]
  pub unsafe fn base_config_base_config_entry_ptr(
    &self
  ) -> *const *mut crate::native::common::configuration::ConfigEntry {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONFIG_BASE_CONFIG_ENTRY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SystemConfig {
  #[doc = "source-name: ConfigBase.Listener"]
  pub const BASE_CONFIG_BASE_LISTENER_OFFSET: usize = 8;
  #[doc = "source-name: ConfigBase.Listener"]
  pub unsafe fn base_config_base_listener_ptr(
    &self
  ) -> *const *mut crate::native::common::configuration::config_base_members::ChangeEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONFIG_BASE_LISTENER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SystemConfig {
  #[doc = "source-name: ConfigBase.UnkString"]
  pub const BASE_CONFIG_BASE_UNK_STRING_OFFSET: usize = 80;
  #[doc = "source-name: ConfigBase.UnkString"]
  pub unsafe fn base_config_base_unk_string_ptr(&self) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONFIG_BASE_UNK_STRING_OFFSET)
      .cast()
  }
}
