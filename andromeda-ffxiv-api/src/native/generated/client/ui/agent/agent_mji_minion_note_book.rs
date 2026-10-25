// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentMJIMinionNoteBook {
  pub __storage: [u8; 520]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIMinionNoteBook {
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
impl AgentMJIMinionNoteBook {
  #[doc = "source-name: CurrentView"]
  pub const CURRENT_VIEW_OFFSET: usize = 496;
  #[doc = "source-name: CurrentView"]
  pub unsafe fn current_view(&self) -> crate::native::client::ui::agent::agent_mji_minion_note_book_members::ViewType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_VIEW_OFFSET).cast())
  }
  #[doc = "source-name: CurrentView"]
  pub unsafe fn set_current_view(
    &mut self,
    value: crate::native::client::ui::agent::agent_mji_minion_note_book_members::ViewType
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CURRENT_VIEW_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIMinionNoteBook {
  #[doc = "source-name: SelectedFavoriteMinion"]
  pub const SELECTED_FAVORITE_MINION_OFFSET: usize = 476;
  #[doc = "source-name: SelectedFavoriteMinion"]
  pub unsafe fn selected_favorite_minion(
    &self
  ) -> crate::native::client::ui::agent::agent_mji_minion_note_book_members::SelectedMinionInfo {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SELECTED_FAVORITE_MINION_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SelectedFavoriteMinion"]
  pub unsafe fn set_selected_favorite_minion(
    &mut self,
    value: crate::native::client::ui::agent::agent_mji_minion_note_book_members::SelectedMinionInfo
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECTED_FAVORITE_MINION_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIMinionNoteBook {
  #[doc = "source-name: SelectedMinion"]
  pub const SELECTED_MINION_OFFSET: usize = 488;
  #[doc = "source-name: SelectedMinion"]
  pub unsafe fn selected_minion(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_mji_minion_note_book_members::SelectedMinionInfo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_MINION_OFFSET).cast())
  }
  #[doc = "source-name: SelectedMinion"]
  pub unsafe fn set_selected_minion(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_mji_minion_note_book_members::SelectedMinionInfo
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_MINION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIMinionNoteBook {
  #[doc = "source-name: SelectedNormalMinion"]
  pub const SELECTED_NORMAL_MINION_OFFSET: usize = 480;
  #[doc = "source-name: SelectedNormalMinion"]
  pub unsafe fn selected_normal_minion(
    &self
  ) -> crate::native::client::ui::agent::agent_mji_minion_note_book_members::SelectedMinionInfo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_NORMAL_MINION_OFFSET).cast())
  }
  #[doc = "source-name: SelectedNormalMinion"]
  pub unsafe fn set_selected_normal_minion(
    &mut self,
    value: crate::native::client::ui::agent::agent_mji_minion_note_book_members::SelectedMinionInfo
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECTED_NORMAL_MINION_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIMinionNoteBook {
  #[doc = "source-name: SelectedSearchMinion"]
  pub const SELECTED_SEARCH_MINION_OFFSET: usize = 484;
  #[doc = "source-name: SelectedSearchMinion"]
  pub unsafe fn selected_search_minion(
    &self
  ) -> crate::native::client::ui::agent::agent_mji_minion_note_book_members::SelectedMinionInfo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_SEARCH_MINION_OFFSET).cast())
  }
  #[doc = "source-name: SelectedSearchMinion"]
  pub unsafe fn set_selected_search_minion(
    &mut self,
    value: crate::native::client::ui::agent::agent_mji_minion_note_book_members::SelectedMinionInfo
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECTED_SEARCH_MINION_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIMinionNoteBook {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_mji_minion_note_book_members::AgentMJIMinionNoteBookVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_mji_minion_note_book_members::AgentMJIMinionNoteBookVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIMinionNoteBook {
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
impl AgentMJIMinionNoteBook {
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
impl AgentMJIMinionNoteBook {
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
impl AgentMJIMinionNoteBook {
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
impl AgentMJIMinionNoteBook {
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
impl crate::native::client::ui::agent::AgentMJIMinionNoteBook {
  /// source-name: GetSelectedMinionId
  /// Generated native callable for GetSelectedMinionId.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_selected_minion_id_36a9059876<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    view_type: *mut u8,
    current_tab_index: *mut u8,
    current_slot_index: *mut u8
  ) -> Result<u16, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_36a9059876d5>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut u8, *mut u8, *mut u8) -> u16 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(__andromeda_receiver, view_type, current_tab_index, current_slot_index)
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentMJIMinionNoteBook {
  /// source-name: HandleCommand
  /// Generated native callable for HandleCommand.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn handle_command_399f075a76<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    flags: *mut i32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_399f075a7647>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut i32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, flags) });
    }
  }
}