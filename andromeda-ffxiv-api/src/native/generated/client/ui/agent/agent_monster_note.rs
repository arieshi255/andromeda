// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentMonsterNote {
  pub __storage: [u8; 96]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMonsterNote {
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
impl AgentMonsterNote {
  #[doc = "source-name: BaseId"]
  pub const BASE_ID_OFFSET: usize = 64;
  #[doc = "source-name: BaseId"]
  pub unsafe fn base_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BASE_ID_OFFSET).cast())
  }
  #[doc = "source-name: BaseId"]
  pub unsafe fn set_base_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BASE_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMonsterNote {
  #[doc = "source-name: ClassId"]
  pub const CLASS_ID_OFFSET: usize = 68;
  #[doc = "source-name: ClassId"]
  pub unsafe fn class_id(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CLASS_ID_OFFSET).cast())
  }
  #[doc = "source-name: ClassId"]
  pub unsafe fn set_class_id(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CLASS_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMonsterNote {
  #[doc = "source-name: ClassIndex"]
  pub const CLASS_INDEX_OFFSET: usize = 69;
  #[doc = "source-name: ClassIndex"]
  pub unsafe fn class_index(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CLASS_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: ClassIndex"]
  pub unsafe fn set_class_index(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CLASS_INDEX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMonsterNote {
  #[doc = "source-name: Filter"]
  pub const FILTER_OFFSET: usize = 72;
  #[doc = "source-name: Filter"]
  pub unsafe fn filter(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FILTER_OFFSET).cast())
  }
  #[doc = "source-name: Filter"]
  pub unsafe fn set_filter(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FILTER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMonsterNote {
  #[doc = "source-name: IsLocked"]
  pub const IS_LOCKED_OFFSET: usize = 92;
  #[doc = "source-name: IsLocked"]
  pub unsafe fn is_locked(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_LOCKED_OFFSET).cast())
  }
  #[doc = "source-name: IsLocked"]
  pub unsafe fn set_is_locked(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IS_LOCKED_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMonsterNote {
  #[doc = "source-name: MonsterNote"]
  pub const MONSTER_NOTE_OFFSET: usize = 70;
  #[doc = "source-name: MonsterNote"]
  pub unsafe fn monster_note(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MONSTER_NOTE_OFFSET).cast())
  }
  #[doc = "source-name: MonsterNote"]
  pub unsafe fn set_monster_note(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MONSTER_NOTE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMonsterNote {
  #[doc = "source-name: Rank"]
  pub const RANK_OFFSET: usize = 71;
  #[doc = "source-name: Rank"]
  pub unsafe fn rank(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RANK_OFFSET).cast())
  }
  #[doc = "source-name: Rank"]
  pub unsafe fn set_rank(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::RANK_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMonsterNote {
  #[doc = "source-name: StringVector"]
  pub const STRING_VECTOR_OFFSET: usize = 40;
  #[doc = "source-name: StringVector"]
  pub unsafe fn string_vector(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_system_string_utf8string {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STRING_VECTOR_OFFSET).cast())
  }
  #[doc = "source-name: StringVector"]
  pub unsafe fn set_string_vector(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_system_string_utf8string
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::STRING_VECTOR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMonsterNote {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_monster_note_members::AgentMonsterNoteVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_monster_note_members::AgentMonsterNoteVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMonsterNote {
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
impl AgentMonsterNote {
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
impl AgentMonsterNote {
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
impl AgentMonsterNote {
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
impl AgentMonsterNote {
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
impl crate::native::client::ui::agent::AgentMonsterNote {
  /// source-name: OpenWithData
  /// Generated native callable for OpenWithData.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn open_with_data_59db0bf2d5<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    class_index: u8,
    rank: u8,
    a4: u8,
    a5: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_59db0bf2d52f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8, u8, u8, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, class_index, rank, a4, a5) });
    }
  }
}