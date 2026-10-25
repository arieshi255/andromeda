// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentAlarm {
  pub __storage: [u8; 3904]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAlarm {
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
impl AgentAlarm {
  #[doc = "source-name: AlarmSettingsAddonId"]
  pub const ALARM_SETTINGS_ADDON_ID_OFFSET: usize = 3884;
  #[doc = "source-name: AlarmSettingsAddonId"]
  pub unsafe fn alarm_settings_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ALARM_SETTINGS_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: AlarmSettingsAddonId"]
  pub unsafe fn set_alarm_settings_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ALARM_SETTINGS_ADDON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAlarm {
  #[doc = "source-name: ContextMenuIndex"]
  pub const CONTEXT_MENU_INDEX_OFFSET: usize = 3881;
  #[doc = "source-name: ContextMenuIndex"]
  pub unsafe fn context_menu_index(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTEXT_MENU_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: ContextMenuIndex"]
  pub unsafe fn set_context_menu_index(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTEXT_MENU_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAlarm {
  #[doc = "source-name: DeleteAllDialogAddonId"]
  pub const DELETE_ALL_DIALOG_ADDON_ID_OFFSET: usize = 3888;
  #[doc = "source-name: DeleteAllDialogAddonId"]
  pub unsafe fn delete_all_dialog_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::DELETE_ALL_DIALOG_ADDON_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: DeleteAllDialogAddonId"]
  pub unsafe fn set_delete_all_dialog_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DELETE_ALL_DIALOG_ADDON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAlarm {
  #[doc = "source-name: DiscardDialogAddonId"]
  pub const DISCARD_DIALOG_ADDON_ID_OFFSET: usize = 3892;
  #[doc = "source-name: DiscardDialogAddonId"]
  pub unsafe fn discard_dialog_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DISCARD_DIALOG_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: DiscardDialogAddonId"]
  pub unsafe fn set_discard_dialog_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DISCARD_DIALOG_ADDON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAlarm {
  #[doc = "source-name: FirstAlarmPtr"]
  pub const FIRST_ALARM_PTR_OFFSET: usize = 3896;
  #[doc = "source-name: FirstAlarmPtr"]
  pub unsafe fn first_alarm_ptr(&self) -> *mut crate::native::client::ui::agent::agent_alarm_members::Alarm {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FIRST_ALARM_PTR_OFFSET).cast())
  }
  #[doc = "source-name: FirstAlarmPtr"]
  pub unsafe fn set_first_alarm_ptr(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_alarm_members::Alarm
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FIRST_ALARM_PTR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAlarm {
  #[doc = "source-name: NumActiveAlarms"]
  pub const NUM_ACTIVE_ALARMS_OFFSET: usize = 3880;
  #[doc = "source-name: NumActiveAlarms"]
  pub unsafe fn num_active_alarms(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUM_ACTIVE_ALARMS_OFFSET).cast())
  }
  #[doc = "source-name: NumActiveAlarms"]
  pub unsafe fn set_num_active_alarms(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NUM_ACTIVE_ALARMS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAlarm {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_alarm_members::AgentAlarmVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_alarm_members::AgentAlarmVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAlarm {
  #[doc = "source-name: _alarms"]
  pub const _ALARMS_OFFSET: usize = 40;
  #[doc = "source-name: _alarms"]
  pub unsafe fn _alarms(&self) -> [crate::native::client::ui::agent::agent_alarm_members::Alarm; 30] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ALARMS_OFFSET).cast())
  }
  #[doc = "source-name: _alarms"]
  pub unsafe fn set__alarms(&mut self, value: [crate::native::client::ui::agent::agent_alarm_members::Alarm; 30]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ALARMS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAlarm {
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
impl AgentAlarm {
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
impl AgentAlarm {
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
impl AgentAlarm {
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
impl AgentAlarm {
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

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct AlarmClockTime(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AlarmClockTime {
  #[doc = "source-name: EorzeaTime"]
  pub const EORZEA_TIME: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AlarmClockTime {
  #[doc = "source-name: LocalTime"]
  pub const LOCAL_TIME: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AlarmClockTime {
  #[doc = "source-name: ServerTime"]
  pub const SERVER_TIME: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AlarmClockTime {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct AlarmFlag(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AlarmFlag {
  #[doc = "source-name: MuteInDuties"]
  pub const MUTE_IN_DUTIES: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AlarmFlag {
  #[doc = "source-name: Repeat"]
  pub const REPEAT: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AlarmFlag {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct AlarmSoundEffect(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AlarmSoundEffect {
  #[doc = "source-name: Bell"]
  pub const BELL: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AlarmSoundEffect {
  #[doc = "source-name: Chocobo"]
  pub const CHOCOBO: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AlarmSoundEffect {
  #[doc = "source-name: Festival"]
  pub const FESTIVAL: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AlarmSoundEffect {
  #[doc = "source-name: LaNoscea"]
  pub const LA_NOSCEA: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AlarmSoundEffect {
  #[doc = "source-name: MusicBox"]
  pub const MUSIC_BOX: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AlarmSoundEffect {
  #[doc = "source-name: Prelude"]
  pub const PRELUDE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AlarmSoundEffect {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentAlarm {
  /// source-name: DeleteAlarm
  /// Generated native callable for DeleteAlarm.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn delete_alarm_ee58040b03<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: u8,
    show_log_message: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ee58040b0322>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index, show_log_message) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentAlarm {
  /// source-name: DeleteAllAlarms
  /// Generated native callable for DeleteAllAlarms.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn delete_all_alarms_c52bf449e1<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c52bf449e186>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}