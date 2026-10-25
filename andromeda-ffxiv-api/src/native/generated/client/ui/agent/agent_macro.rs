// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentMacro {
  pub __storage: [u8; 60184]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMacro {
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
impl AgentMacro {
  #[doc = "source-name: ClipboardMacro"]
  pub const CLIPBOARD_MACRO_OFFSET: usize = 40;
  #[doc = "source-name: ClipboardMacro"]
  pub unsafe fn clipboard_macro(&self) -> crate::native::client::ui::misc::rapture_macro_module_members::Macro {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CLIPBOARD_MACRO_OFFSET).cast())
  }
  #[doc = "source-name: ClipboardMacro"]
  pub unsafe fn set_clipboard_macro(
    &mut self,
    value: crate::native::client::ui::misc::rapture_macro_module_members::Macro
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CLIPBOARD_MACRO_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMacro {
  #[doc = "source-name: CurrentHistoryIndex"]
  pub const CURRENT_HISTORY_INDEX_OFFSET: usize = 60176;
  #[doc = "source-name: CurrentHistoryIndex"]
  pub unsafe fn current_history_index(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_HISTORY_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: CurrentHistoryIndex"]
  pub unsafe fn set_current_history_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_HISTORY_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMacro {
  #[doc = "source-name: FocusedTextCommandIndex"]
  pub const FOCUSED_TEXT_COMMAND_INDEX_OFFSET: usize = 3048;
  #[doc = "source-name: FocusedTextCommandIndex"]
  pub unsafe fn focused_text_command_index(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::FOCUSED_TEXT_COMMAND_INDEX_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: FocusedTextCommandIndex"]
  pub unsafe fn set_focused_text_command_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FOCUSED_TEXT_COMMAND_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMacro {
  #[doc = "source-name: IconListAddonId"]
  pub const ICON_LIST_ADDON_ID_OFFSET: usize = 2940;
  #[doc = "source-name: IconListAddonId"]
  pub unsafe fn icon_list_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ICON_LIST_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: IconListAddonId"]
  pub unsafe fn set_icon_list_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ICON_LIST_ADDON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMacro {
  #[doc = "source-name: MacroIconCount"]
  pub const MACRO_ICON_COUNT_OFFSET: usize = 1936;
  #[doc = "source-name: MacroIconCount"]
  pub unsafe fn macro_icon_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MACRO_ICON_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: MacroIconCount"]
  pub unsafe fn set_macro_icon_count(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MACRO_ICON_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMacro {
  #[doc = "source-name: ParsedMacroString"]
  pub const PARSED_MACRO_STRING_OFFSET: usize = 1832;
  #[doc = "source-name: ParsedMacroString"]
  pub unsafe fn parsed_macro_string(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PARSED_MACRO_STRING_OFFSET).cast())
  }
  #[doc = "source-name: ParsedMacroString"]
  pub unsafe fn set_parsed_macro_string(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PARSED_MACRO_STRING_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMacro {
  #[doc = "source-name: RawMacroString"]
  pub const RAW_MACRO_STRING_OFFSET: usize = 1728;
  #[doc = "source-name: RawMacroString"]
  pub unsafe fn raw_macro_string(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RAW_MACRO_STRING_OFFSET).cast())
  }
  #[doc = "source-name: RawMacroString"]
  pub unsafe fn set_raw_macro_string(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RAW_MACRO_STRING_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMacro {
  #[doc = "source-name: SelectedMacroIndex"]
  pub const SELECTED_MACRO_INDEX_OFFSET: usize = 1724;
  #[doc = "source-name: SelectedMacroIndex"]
  pub unsafe fn selected_macro_index(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_MACRO_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: SelectedMacroIndex"]
  pub unsafe fn set_selected_macro_index(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECTED_MACRO_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMacro {
  #[doc = "source-name: SelectedMacroSet"]
  pub const SELECTED_MACRO_SET_OFFSET: usize = 1720;
  #[doc = "source-name: SelectedMacroSet"]
  pub unsafe fn selected_macro_set(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_MACRO_SET_OFFSET).cast())
  }
  #[doc = "source-name: SelectedMacroSet"]
  pub unsafe fn set_selected_macro_set(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_MACRO_SET_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMacro {
  #[doc = "source-name: TextCommandListAddonId"]
  pub const TEXT_COMMAND_LIST_ADDON_ID_OFFSET: usize = 2948;
  #[doc = "source-name: TextCommandListAddonId"]
  pub unsafe fn text_command_list_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::TEXT_COMMAND_LIST_ADDON_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: TextCommandListAddonId"]
  pub unsafe fn set_text_command_list_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TEXT_COMMAND_LIST_ADDON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMacro {
  #[doc = "source-name: TextCommandParamSheet"]
  pub const TEXT_COMMAND_PARAM_SHEET_OFFSET: usize = 1712;
  #[doc = "source-name: TextCommandParamSheet"]
  pub unsafe fn text_command_param_sheet(&self) -> *mut crate::native::common::component::excel::ExcelSheet {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::TEXT_COMMAND_PARAM_SHEET_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: TextCommandParamSheet"]
  pub unsafe fn set_text_command_param_sheet(
    &mut self,
    value: *mut crate::native::common::component::excel::ExcelSheet
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TEXT_COMMAND_PARAM_SHEET_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMacro {
  #[doc = "source-name: TextCommands"]
  pub const TEXT_COMMANDS_OFFSET: usize = 3024;
  #[doc = "source-name: TextCommands"]
  pub unsafe fn text_commands(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentmacro_textcommandentry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEXT_COMMANDS_OFFSET).cast())
  }
  #[doc = "source-name: TextCommands"]
  pub unsafe fn set_text_commands(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentmacro_textcommandentry
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TEXT_COMMANDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMacro {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_macro_members::AgentMacroVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_macro_members::AgentMacroVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMacro {
  #[doc = "source-name: _changeHistory"]
  pub const _CHANGE_HISTORY_OFFSET: usize = 3056;
  #[doc = "source-name: _changeHistory"]
  pub unsafe fn _change_history(
    &self
  ) -> [crate::native::client::ui::agent::agent_macro_members::MacroHistoryEvent; 17] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_CHANGE_HISTORY_OFFSET).cast())
  }
  #[doc = "source-name: _changeHistory"]
  pub unsafe fn set__change_history(
    &mut self,
    value: [crate::native::client::ui::agent::agent_macro_members::MacroHistoryEvent; 17]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_CHANGE_HISTORY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMacro {
  #[doc = "source-name: _macroIcons"]
  pub const _MACRO_ICONS_OFFSET: usize = 1940;
  #[doc = "source-name: _macroIcons"]
  pub unsafe fn _macro_icons(&self) -> [u32; 250] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_MACRO_ICONS_OFFSET).cast())
  }
  #[doc = "source-name: _macroIcons"]
  pub unsafe fn set__macro_icons(&mut self, value: [u32; 250]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_MACRO_ICONS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMacro {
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
impl AgentMacro {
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
impl AgentMacro {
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
impl AgentMacro {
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
impl AgentMacro {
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
impl crate::native::client::ui::agent::AgentMacro {
  /// source-name: OpenMacro
  /// Generated native callable for OpenMacro.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn open_macro_a802ffc9ab<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    macro_set: u32,
    macro_index: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a802ffc9abb3>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, macro_set, macro_index) });
    }
  }
}