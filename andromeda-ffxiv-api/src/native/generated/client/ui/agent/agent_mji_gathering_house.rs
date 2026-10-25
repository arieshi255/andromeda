// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentMJIGatheringHouse {
  pub __storage: [u8; 520]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIGatheringHouse {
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
impl AgentMJIGatheringHouse {
  #[doc = "source-name: ConfirmAddonHandle"]
  pub const CONFIRM_ADDON_HANDLE_OFFSET: usize = 376;
  #[doc = "source-name: ConfirmAddonHandle"]
  pub unsafe fn confirm_addon_handle(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONFIRM_ADDON_HANDLE_OFFSET).cast())
  }
  #[doc = "source-name: ConfirmAddonHandle"]
  pub unsafe fn set_confirm_addon_handle(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONFIRM_ADDON_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIGatheringHouse {
  #[doc = "source-name: ConfirmType"]
  pub const CONFIRM_TYPE_OFFSET: usize = 508;
  #[doc = "source-name: ConfirmType"]
  pub unsafe fn confirm_type(
    &self
  ) -> crate::native::client::ui::agent::agent_mji_gathering_house_members::Confirmation {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONFIRM_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: ConfirmType"]
  pub unsafe fn set_confirm_type(
    &mut self,
    value: crate::native::client::ui::agent::agent_mji_gathering_house_members::Confirmation
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CONFIRM_TYPE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIGatheringHouse {
  #[doc = "source-name: CurActiveDays"]
  pub const CUR_ACTIVE_DAYS_OFFSET: usize = 499;
  #[doc = "source-name: CurActiveDays"]
  pub unsafe fn cur_active_days(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CUR_ACTIVE_DAYS_OFFSET).cast())
  }
  #[doc = "source-name: CurActiveDays"]
  pub unsafe fn set_cur_active_days(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CUR_ACTIVE_DAYS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIGatheringHouse {
  #[doc = "source-name: CurActiveExpeditionId"]
  pub const CUR_ACTIVE_EXPEDITION_ID_OFFSET: usize = 496;
  #[doc = "source-name: CurActiveExpeditionId"]
  pub unsafe fn cur_active_expedition_id(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CUR_ACTIVE_EXPEDITION_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CurActiveExpeditionId"]
  pub unsafe fn set_cur_active_expedition_id(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CUR_ACTIVE_EXPEDITION_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIGatheringHouse {
  #[doc = "source-name: CurExpeditionName"]
  pub const CUR_EXPEDITION_NAME_OFFSET: usize = 392;
  #[doc = "source-name: CurExpeditionName"]
  pub unsafe fn cur_expedition_name(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CUR_EXPEDITION_NAME_OFFSET).cast())
  }
  #[doc = "source-name: CurExpeditionName"]
  pub unsafe fn set_cur_expedition_name(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CUR_EXPEDITION_NAME_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIGatheringHouse {
  #[doc = "source-name: CurGranaryIndex"]
  pub const CUR_GRANARY_INDEX_OFFSET: usize = 380;
  #[doc = "source-name: CurGranaryIndex"]
  pub unsafe fn cur_granary_index(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CUR_GRANARY_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: CurGranaryIndex"]
  pub unsafe fn set_cur_granary_index(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CUR_GRANARY_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIGatheringHouse {
  #[doc = "source-name: CurHoveredExpeditionId"]
  pub const CUR_HOVERED_EXPEDITION_ID_OFFSET: usize = 498;
  #[doc = "source-name: CurHoveredExpeditionId"]
  pub unsafe fn cur_hovered_expedition_id(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CUR_HOVERED_EXPEDITION_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CurHoveredExpeditionId"]
  pub unsafe fn set_cur_hovered_expedition_id(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CUR_HOVERED_EXPEDITION_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIGatheringHouse {
  #[doc = "source-name: CurSelectedDays"]
  pub const CUR_SELECTED_DAYS_OFFSET: usize = 500;
  #[doc = "source-name: CurSelectedDays"]
  pub unsafe fn cur_selected_days(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CUR_SELECTED_DAYS_OFFSET).cast())
  }
  #[doc = "source-name: CurSelectedDays"]
  pub unsafe fn set_cur_selected_days(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CUR_SELECTED_DAYS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIGatheringHouse {
  #[doc = "source-name: CurSelectedExpeditionId"]
  pub const CUR_SELECTED_EXPEDITION_ID_OFFSET: usize = 497;
  #[doc = "source-name: CurSelectedExpeditionId"]
  pub unsafe fn cur_selected_expedition_id(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CUR_SELECTED_EXPEDITION_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CurSelectedExpeditionId"]
  pub unsafe fn set_cur_selected_expedition_id(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CUR_SELECTED_EXPEDITION_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIGatheringHouse {
  #[doc = "source-name: Data"]
  pub const DATA_OFFSET: usize = 56;
  #[doc = "source-name: Data"]
  pub unsafe fn data(&self) -> *mut crate::native::client::ui::agent::agent_mji_gathering_house_members::AgentData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DATA_OFFSET).cast())
  }
  #[doc = "source-name: Data"]
  pub unsafe fn set_data(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_mji_gathering_house_members::AgentData
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIGatheringHouse {
  #[doc = "source-name: GranariesState"]
  pub const GRANARIES_STATE_OFFSET: usize = 48;
  #[doc = "source-name: GranariesState"]
  pub unsafe fn granaries_state(&self) -> *mut crate::native::client::game::mji::MJIGranariesState {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GRANARIES_STATE_OFFSET).cast())
  }
  #[doc = "source-name: GranariesState"]
  pub unsafe fn set_granaries_state(&mut self, value: *mut crate::native::client::game::mji::MJIGranariesState) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GRANARIES_STATE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIGatheringHouse {
  #[doc = "source-name: Manager"]
  pub const MANAGER_OFFSET: usize = 40;
  #[doc = "source-name: Manager"]
  pub unsafe fn manager(&self) -> *mut crate::native::client::game::mji::MJIManager {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MANAGER_OFFSET).cast())
  }
  #[doc = "source-name: Manager"]
  pub unsafe fn set_manager(&mut self, value: *mut crate::native::client::game::mji::MJIManager) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MANAGER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIGatheringHouse {
  #[doc = "source-name: SelectExpeditionAddonHandle"]
  pub const SELECT_EXPEDITION_ADDON_HANDLE_OFFSET: usize = 504;
  #[doc = "source-name: SelectExpeditionAddonHandle"]
  pub unsafe fn select_expedition_addon_handle(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SELECT_EXPEDITION_ADDON_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SelectExpeditionAddonHandle"]
  pub unsafe fn set_select_expedition_addon_handle(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECT_EXPEDITION_ADDON_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIGatheringHouse {
  #[doc = "source-name: Strings"]
  pub const STRINGS_OFFSET: usize = 64;
  #[doc = "source-name: Strings"]
  pub unsafe fn strings(&self) -> crate::native::client::ui::agent::agent_mji_gathering_house_members::StringsData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STRINGS_OFFSET).cast())
  }
  #[doc = "source-name: Strings"]
  pub unsafe fn set_strings(
    &mut self,
    value: crate::native::client::ui::agent::agent_mji_gathering_house_members::StringsData
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STRINGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIGatheringHouse {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_mji_gathering_house_members::AgentMJIGatheringHouseVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_mji_gathering_house_members::AgentMJIGatheringHouseVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIGatheringHouse {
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
impl AgentMJIGatheringHouse {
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
impl AgentMJIGatheringHouse {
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
impl AgentMJIGatheringHouse {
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
impl AgentMJIGatheringHouse {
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
impl crate::native::client::ui::agent::AgentMJIGatheringHouse {
  /// source-name: IsExpeditionUnlocked
  /// Generated native callable for IsExpeditionUnlocked.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_expedition_unlocked_7dcf3347aa<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    expedition: *mut crate::native::client::ui::agent::agent_mji_gathering_house_members::ExpeditionData
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7dcf3347aaba>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::ui::agent::agent_mji_gathering_house_members::ExpeditionData
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, expedition) });
    }
  }
}