// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentRetainerTask {
  pub __storage: [u8; 144]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRetainerTask {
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
impl AgentRetainerTask {
  #[doc = "source-name: DisplayType"]
  pub const DISPLAY_TYPE_OFFSET: usize = 40;
  #[doc = "source-name: DisplayType"]
  pub unsafe fn display_type(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DISPLAY_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: DisplayType"]
  pub unsafe fn set_display_type(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DISPLAY_TYPE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRetainerTask {
  #[doc = "source-name: EntityId"]
  pub const ENTITY_ID_OFFSET: usize = 124;
  #[doc = "source-name: EntityId"]
  pub unsafe fn entity_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENTITY_ID_OFFSET).cast())
  }
  #[doc = "source-name: EntityId"]
  pub unsafe fn set_entity_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ENTITY_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRetainerTask {
  #[doc = "source-name: EventInterface"]
  pub const EVENT_INTERFACE_OFFSET: usize = 48;
  #[doc = "source-name: EventInterface"]
  pub unsafe fn event_interface(
    &self
  ) -> *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVENT_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: EventInterface"]
  pub unsafe fn set_event_interface(
    &mut self,
    value: *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EVENT_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRetainerTask {
  #[doc = "source-name: IsLoading"]
  pub const IS_LOADING_OFFSET: usize = 128;
  #[doc = "source-name: IsLoading"]
  pub unsafe fn is_loading(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_LOADING_OFFSET).cast())
  }
  #[doc = "source-name: IsLoading"]
  pub unsafe fn set_is_loading(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IS_LOADING_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRetainerTask {
  #[doc = "source-name: OpenerAddonId"]
  pub const OPENER_ADDON_ID_OFFSET: usize = 56;
  #[doc = "source-name: OpenerAddonId"]
  pub unsafe fn opener_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OPENER_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: OpenerAddonId"]
  pub unsafe fn set_opener_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::OPENER_ADDON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRetainerTask {
  #[doc = "source-name: RetainerData"]
  pub const RETAINER_DATA_OFFSET: usize = 64;
  #[doc = "source-name: RetainerData"]
  pub unsafe fn retainer_data(&self) -> crate::native::client::ui::agent::agent_retainer_task_members::Data {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RETAINER_DATA_OFFSET).cast())
  }
  #[doc = "source-name: RetainerData"]
  pub unsafe fn set_retainer_data(
    &mut self,
    value: crate::native::client::ui::agent::agent_retainer_task_members::Data
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RETAINER_DATA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRetainerTask {
  #[doc = "source-name: RetainerTaskId"]
  pub const RETAINER_TASK_ID_OFFSET: usize = 116;
  #[doc = "source-name: RetainerTaskId"]
  pub unsafe fn retainer_task_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RETAINER_TASK_ID_OFFSET).cast())
  }
  #[doc = "source-name: RetainerTaskId"]
  pub unsafe fn set_retainer_task_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RETAINER_TASK_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRetainerTask {
  #[doc = "source-name: RetainerTaskLvRange"]
  pub const RETAINER_TASK_LV_RANGE_OFFSET: usize = 108;
  #[doc = "source-name: RetainerTaskLvRange"]
  pub unsafe fn retainer_task_lv_range(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RETAINER_TASK_LV_RANGE_OFFSET).cast())
  }
  #[doc = "source-name: RetainerTaskLvRange"]
  pub unsafe fn set_retainer_task_lv_range(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RETAINER_TASK_LV_RANGE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRetainerTask {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_retainer_task_members::AgentRetainerTaskVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_retainer_task_members::AgentRetainerTaskVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRetainerTask {
  #[doc = "source-name: XPToReward"]
  pub const XP_TO_REWARD_OFFSET: usize = 132;
  #[doc = "source-name: XPToReward"]
  pub unsafe fn xp_to_reward(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::XP_TO_REWARD_OFFSET).cast())
  }
  #[doc = "source-name: XPToReward"]
  pub unsafe fn set_xp_to_reward(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::XP_TO_REWARD_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRetainerTask {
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
impl AgentRetainerTask {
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
impl AgentRetainerTask {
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
impl AgentRetainerTask {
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
impl AgentRetainerTask {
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
impl crate::native::client::ui::agent::AgentRetainerTask {
  /// source-name: OpenRetainerTaskResult
  /// Generated native callable for OpenRetainerTaskResult.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn open_retainer_task_result_4af68388c2<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    event_interface: *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface,
    result_data: *mut crate::native::client::ui::agent::agent_retainer_task_members::Data
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4af68388c269>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface,
        *mut crate::native::client::ui::agent::agent_retainer_task_members::Data
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, event_interface, result_data) });
    }
  }
}