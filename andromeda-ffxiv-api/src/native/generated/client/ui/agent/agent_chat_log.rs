// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentChatLog {
  pub __storage: [u8; 2976]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentChatLog {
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
impl AgentChatLog {
  #[doc = "source-name: ChangeEventInterface"]
  pub const CHANGE_EVENT_INTERFACE_OFFSET: usize = 40;
  #[doc = "source-name: ChangeEventInterface"]
  pub unsafe fn change_event_interface(
    &self
  ) -> crate::native::common::configuration::config_base_members::ChangeEventInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHANGE_EVENT_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: ChangeEventInterface"]
  pub unsafe fn set_change_event_interface(
    &mut self,
    value: crate::native::common::configuration::config_base_members::ChangeEventInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CHANGE_EVENT_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentChatLog {
  #[doc = "source-name: ChannelLabel"]
  pub const CHANNEL_LABEL_OFFSET: usize = 72;
  #[doc = "source-name: ChannelLabel"]
  pub unsafe fn channel_label(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHANNEL_LABEL_OFFSET).cast())
  }
  #[doc = "source-name: ChannelLabel"]
  pub unsafe fn set_channel_label(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CHANNEL_LABEL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentChatLog {
  #[doc = "source-name: ContextItemId"]
  pub const CONTEXT_ITEM_ID_OFFSET: usize = 2496;
  #[doc = "source-name: ContextItemId"]
  pub unsafe fn context_item_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTEXT_ITEM_ID_OFFSET).cast())
  }
  #[doc = "source-name: ContextItemId"]
  pub unsafe fn set_context_item_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTEXT_ITEM_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentChatLog {
  #[doc = "source-name: ContextStatusId"]
  pub const CONTEXT_STATUS_ID_OFFSET: usize = 2744;
  #[doc = "source-name: ContextStatusId"]
  pub unsafe fn context_status_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTEXT_STATUS_ID_OFFSET).cast())
  }
  #[doc = "source-name: ContextStatusId"]
  pub unsafe fn set_context_status_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTEXT_STATUS_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentChatLog {
  #[doc = "source-name: ContextStatusName"]
  pub const CONTEXT_STATUS_NAME_OFFSET: usize = 2752;
  #[doc = "source-name: ContextStatusName"]
  pub unsafe fn context_status_name(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTEXT_STATUS_NAME_OFFSET).cast())
  }
  #[doc = "source-name: ContextStatusName"]
  pub unsafe fn set_context_status_name(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTEXT_STATUS_NAME_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentChatLog {
  #[doc = "source-name: ContextTabIndex"]
  pub const CONTEXT_TAB_INDEX_OFFSET: usize = 408;
  #[doc = "source-name: ContextTabIndex"]
  pub unsafe fn context_tab_index(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTEXT_TAB_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: ContextTabIndex"]
  pub unsafe fn set_context_tab_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTEXT_TAB_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentChatLog {
  #[doc = "source-name: ContextTabOwnerAddonId"]
  pub const CONTEXT_TAB_OWNER_ADDON_ID_OFFSET: usize = 404;
  #[doc = "source-name: ContextTabOwnerAddonId"]
  pub unsafe fn context_tab_owner_addon_id(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONTEXT_TAB_OWNER_ADDON_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ContextTabOwnerAddonId"]
  pub unsafe fn set_context_tab_owner_addon_id(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONTEXT_TAB_OWNER_ADDON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentChatLog {
  #[doc = "source-name: CurrentChannel"]
  pub const CURRENT_CHANNEL_OFFSET: usize = 64;
  #[doc = "source-name: CurrentChannel"]
  pub unsafe fn current_channel(&self) -> crate::native::client::ui::agent::ChatChannel {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_CHANNEL_OFFSET).cast())
  }
  #[doc = "source-name: CurrentChannel"]
  pub unsafe fn set_current_channel(&mut self, value: crate::native::client::ui::agent::ChatChannel) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_CHANNEL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentChatLog {
  #[doc = "source-name: LinkedItem"]
  pub const LINKED_ITEM_OFFSET: usize = 2312;
  #[doc = "source-name: LinkedItem"]
  pub unsafe fn linked_item(&self) -> crate::native::client::ui::agent::agent_chat_log_members::LinkedInventoryItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LINKED_ITEM_OFFSET).cast())
  }
  #[doc = "source-name: LinkedItem"]
  pub unsafe fn set_linked_item(
    &mut self,
    value: crate::native::client::ui::agent::agent_chat_log_members::LinkedInventoryItem
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LINKED_ITEM_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentChatLog {
  #[doc = "source-name: LinkedItemName"]
  pub const LINKED_ITEM_NAME_OFFSET: usize = 2392;
  #[doc = "source-name: LinkedItemName"]
  pub unsafe fn linked_item_name(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LINKED_ITEM_NAME_OFFSET).cast())
  }
  #[doc = "source-name: LinkedItemName"]
  pub unsafe fn set_linked_item_name(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LINKED_ITEM_NAME_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentChatLog {
  #[doc = "source-name: LinkedPartyFinderId"]
  pub const LINKED_PARTY_FINDER_ID_OFFSET: usize = 2512;
  #[doc = "source-name: LinkedPartyFinderId"]
  pub unsafe fn linked_party_finder_id(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LINKED_PARTY_FINDER_ID_OFFSET).cast())
  }
  #[doc = "source-name: LinkedPartyFinderId"]
  pub unsafe fn set_linked_party_finder_id(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LINKED_PARTY_FINDER_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentChatLog {
  #[doc = "source-name: LinkedPartyFinderLeaderName"]
  pub const LINKED_PARTY_FINDER_LEADER_NAME_OFFSET: usize = 2528;
  #[doc = "source-name: LinkedPartyFinderLeaderName"]
  pub unsafe fn linked_party_finder_leader_name(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::LINKED_PARTY_FINDER_LEADER_NAME_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: LinkedPartyFinderLeaderName"]
  pub unsafe fn set_linked_party_finder_leader_name(
    &mut self,
    value: crate::native::client::system::string::Utf8String
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LINKED_PARTY_FINDER_LEADER_NAME_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentChatLog {
  #[doc = "source-name: LinkedQuestId"]
  pub const LINKED_QUEST_ID_OFFSET: usize = 2632;
  #[doc = "source-name: LinkedQuestId"]
  pub unsafe fn linked_quest_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LINKED_QUEST_ID_OFFSET).cast())
  }
  #[doc = "source-name: LinkedQuestId"]
  pub unsafe fn set_linked_quest_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LINKED_QUEST_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentChatLog {
  #[doc = "source-name: LinkedQuestName"]
  pub const LINKED_QUEST_NAME_OFFSET: usize = 2640;
  #[doc = "source-name: LinkedQuestName"]
  pub unsafe fn linked_quest_name(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LINKED_QUEST_NAME_OFFSET).cast())
  }
  #[doc = "source-name: LinkedQuestName"]
  pub unsafe fn set_linked_quest_name(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LINKED_QUEST_NAME_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentChatLog {
  #[doc = "source-name: ReplyChannel"]
  pub const REPLY_CHANNEL_OFFSET: usize = 2964;
  #[doc = "source-name: ReplyChannel"]
  pub unsafe fn reply_channel(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REPLY_CHANNEL_OFFSET).cast())
  }
  #[doc = "source-name: ReplyChannel"]
  pub unsafe fn set_reply_channel(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::REPLY_CHANNEL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentChatLog {
  #[doc = "source-name: TellPlayerName"]
  pub const TELL_PLAYER_NAME_OFFSET: usize = 288;
  #[doc = "source-name: TellPlayerName"]
  pub unsafe fn tell_player_name(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TELL_PLAYER_NAME_OFFSET).cast())
  }
  #[doc = "source-name: TellPlayerName"]
  pub unsafe fn set_tell_player_name(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TELL_PLAYER_NAME_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentChatLog {
  #[doc = "source-name: TellWorldId"]
  pub const TELL_WORLD_ID_OFFSET: usize = 392;
  #[doc = "source-name: TellWorldId"]
  pub unsafe fn tell_world_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TELL_WORLD_ID_OFFSET).cast())
  }
  #[doc = "source-name: TellWorldId"]
  pub unsafe fn set_tell_world_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TELL_WORLD_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentChatLog {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_chat_log_members::AgentChatLogVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_chat_log_members::AgentChatLogVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentChatLog {
  #[doc = "source-name: _channelSelectorCWLSNames"]
  pub const _CHANNEL_SELECTOR_CWLS_NAMES_OFFSET: usize = 1248;
  #[doc = "source-name: _channelSelectorCWLSNames"]
  pub unsafe fn _channel_selector_cwls_names(&self) -> [crate::native::client::system::string::Utf8String; 8] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_CHANNEL_SELECTOR_CWLS_NAMES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _channelSelectorCWLSNames"]
  pub unsafe fn set__channel_selector_cwls_names(
    &mut self,
    value: [crate::native::client::system::string::Utf8String; 8]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_CHANNEL_SELECTOR_CWLS_NAMES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentChatLog {
  #[doc = "source-name: _channelSelectorLSNames"]
  pub const _CHANNEL_SELECTOR_LS_NAMES_OFFSET: usize = 416;
  #[doc = "source-name: _channelSelectorLSNames"]
  pub unsafe fn _channel_selector_ls_names(&self) -> [crate::native::client::system::string::Utf8String; 8] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_CHANNEL_SELECTOR_LS_NAMES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _channelSelectorLSNames"]
  pub unsafe fn set__channel_selector_ls_names(
    &mut self,
    value: [crate::native::client::system::string::Utf8String; 8]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_CHANNEL_SELECTOR_LS_NAMES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentChatLog {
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
impl AgentChatLog {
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
impl AgentChatLog {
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
impl AgentChatLog {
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
impl AgentChatLog {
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
impl AgentChatLog {
  #[doc = "source-name: ChangeEventInterface.NextInterface"]
  pub const BASE_CHANGE_EVENT_INTERFACE_NEXT_INTERFACE_OFFSET: usize = 48;
  #[doc = "source-name: ChangeEventInterface.NextInterface"]
  pub unsafe fn base_change_event_interface_next_interface_ptr(
    &self
  ) -> *const *mut crate::native::common::configuration::config_base_members::ChangeEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHANGE_EVENT_INTERFACE_NEXT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentChatLog {
  #[doc = "source-name: ChangeEventInterface.Owner"]
  pub const BASE_CHANGE_EVENT_INTERFACE_OWNER_OFFSET: usize = 56;
  #[doc = "source-name: ChangeEventInterface.Owner"]
  pub unsafe fn base_change_event_interface_owner_ptr(
    &self
  ) -> *const *mut crate::native::common::configuration::ConfigBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHANGE_EVENT_INTERFACE_OWNER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentChatLog {
  #[doc = "source-name: ChangeEventInterface.VirtualTable"]
  pub const BASE_CHANGE_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 40;
  #[doc = "source-name: ChangeEventInterface.VirtualTable"]  pub unsafe fn base_change_event_interface_virtual_table_ptr(&self) -> *const *mut crate::native::common::configuration::config_base_members::change_event_interface_members::ChangeEventInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_CHANGE_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ChatChannel(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChatChannel {
  #[doc = "source-name: Alliance"]
  pub const ALLIANCE: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChatChannel {
  #[doc = "source-name: Party"]
  pub const PARTY: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChatChannel {
  #[doc = "source-name: Say"]
  pub const SAY: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChatChannel {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentChatLog {
  /// source-name: HideLogWindow
  /// Generated native callable for HideLogWindow.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn hide_log_window_3d93b185b8<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_3d93b185b85f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentChatLog {
  /// source-name: InsertTextCommandParam
  /// Generated native callable for InsertTextCommandParam.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn insert_text_command_param_ed657a9456<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    text_param_id: u32,
    unk: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ed657a945612>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u8) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, text_param_id, unk) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentChatLog {
  /// source-name: LinkItem
  /// Generated native callable for LinkItem.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn link_item_1ac6249eb1<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    item_id: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_1ac6249eb156>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, item_id) });
    }
  }
}