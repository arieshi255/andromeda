// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentCountDownSettingDialog {
  pub __storage: [u8; 72]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCountDownSettingDialog {
  #[doc = "source-name: Active"]
  pub const ACTIVE_OFFSET: usize = 56;
  #[doc = "source-name: Active"]
  pub unsafe fn active(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTIVE_OFFSET).cast())
  }
  #[doc = "source-name: Active"]
  pub unsafe fn set_active(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ACTIVE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCountDownSettingDialog {
  #[doc = "source-name: AgentInterface"]
  pub const AGENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AgentInterface"]
  pub unsafe fn agent_interface(&self) -> crate::native::client::ui::agent::AgentInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AGENT_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: AgentInterface"]
  pub unsafe fn set_agent_interface(&mut self, value: crate::native::client::ui::agent::AgentInterface) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::AGENT_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCountDownSettingDialog {
  #[doc = "source-name: ConfirmAddonId"]
  pub const CONFIRM_ADDON_ID_OFFSET: usize = 48;
  #[doc = "source-name: ConfirmAddonId"]
  pub unsafe fn confirm_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONFIRM_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: ConfirmAddonId"]
  pub unsafe fn set_confirm_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONFIRM_ADDON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCountDownSettingDialog {
  #[doc = "source-name: CountdownAddonId"]
  pub const COUNTDOWN_ADDON_ID_OFFSET: usize = 52;
  #[doc = "source-name: CountdownAddonId"]
  pub unsafe fn countdown_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COUNTDOWN_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: CountdownAddonId"]
  pub unsafe fn set_countdown_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COUNTDOWN_ADDON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCountDownSettingDialog {
  #[doc = "source-name: InitiatorId"]
  pub const INITIATOR_ID_OFFSET: usize = 60;
  #[doc = "source-name: InitiatorId"]
  pub unsafe fn initiator_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INITIATOR_ID_OFFSET).cast())
  }
  #[doc = "source-name: InitiatorId"]
  pub unsafe fn set_initiator_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::INITIATOR_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCountDownSettingDialog {
  #[doc = "source-name: PrevTimeRemaining"]
  pub const PREV_TIME_REMAINING_OFFSET: usize = 44;
  #[doc = "source-name: PrevTimeRemaining"]
  pub unsafe fn prev_time_remaining(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PREV_TIME_REMAINING_OFFSET).cast())
  }
  #[doc = "source-name: PrevTimeRemaining"]
  pub unsafe fn set_prev_time_remaining(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PREV_TIME_REMAINING_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCountDownSettingDialog {
  #[doc = "source-name: ShowingCountdown"]
  pub const SHOWING_COUNTDOWN_OFFSET: usize = 64;
  #[doc = "source-name: ShowingCountdown"]
  pub unsafe fn showing_countdown(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHOWING_COUNTDOWN_OFFSET).cast())
  }
  #[doc = "source-name: ShowingCountdown"]
  pub unsafe fn set_showing_countdown(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SHOWING_COUNTDOWN_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCountDownSettingDialog {
  #[doc = "source-name: TimeRemaining"]
  pub const TIME_REMAINING_OFFSET: usize = 40;
  #[doc = "source-name: TimeRemaining"]
  pub unsafe fn time_remaining(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TIME_REMAINING_OFFSET).cast())
  }
  #[doc = "source-name: TimeRemaining"]
  pub unsafe fn set_time_remaining(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TIME_REMAINING_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCountDownSettingDialog {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::ui::agent::agent_count_down_setting_dialog_members::AgentCountDownSettingDialogVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_count_down_setting_dialog_members::AgentCountDownSettingDialogVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCountDownSettingDialog {
  #[doc = "source-name: AgentInterface.AddonId"]
  pub const BASE_AGENT_INTERFACE_ADDON_ID_OFFSET: usize = 32;
  #[doc = "source-name: AgentInterface.AddonId"]
  pub unsafe fn base_agent_interface_addon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_ADDON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCountDownSettingDialog {
  #[doc = "source-name: AgentInterface.AtkEventInterface"]
  pub const BASE_AGENT_INTERFACE_ATK_EVENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AgentInterface.AtkEventInterface"]
  pub unsafe fn base_agent_interface_atk_event_interface_ptr(
    &self
  ) -> *const crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_ATK_EVENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCountDownSettingDialog {
  #[doc = "source-name: AgentInterface.OpenerEventInterface"]
  pub const BASE_AGENT_INTERFACE_OPENER_EVENT_INTERFACE_OFFSET: usize = 24;
  #[doc = "source-name: AgentInterface.OpenerEventInterface"]
  pub unsafe fn base_agent_interface_opener_event_interface_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_OPENER_EVENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCountDownSettingDialog {
  #[doc = "source-name: AgentInterface.UIModuleInterface"]
  pub const BASE_AGENT_INTERFACE_UI_MODULE_INTERFACE_OFFSET: usize = 16;
  #[doc = "source-name: AgentInterface.UIModuleInterface"]
  pub unsafe fn base_agent_interface_ui_module_interface_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::UIModuleInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_UI_MODULE_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCountDownSettingDialog {
  #[doc = "source-name: AgentInterface.VirtualTable"]
  pub const BASE_AGENT_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AgentInterface.VirtualTable"]
  pub unsafe fn base_agent_interface_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::agent::agent_interface_members::AgentInterfaceVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
