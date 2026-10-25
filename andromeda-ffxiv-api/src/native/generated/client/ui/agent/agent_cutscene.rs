// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentCutscene {
  pub __storage: [u8; 296]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCutscene {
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
impl AgentCutscene {
  #[doc = "source-name: PendingTextAutoAdvanceSetting"]
  pub const PENDING_TEXT_AUTO_ADVANCE_SETTING_OFFSET: usize = 76;
  #[doc = "source-name: PendingTextAutoAdvanceSetting"]
  pub unsafe fn pending_text_auto_advance_setting(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::PENDING_TEXT_AUTO_ADVANCE_SETTING_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: PendingTextAutoAdvanceSetting"]
  pub unsafe fn set_pending_text_auto_advance_setting(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PENDING_TEXT_AUTO_ADVANCE_SETTING_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCutscene {
  #[doc = "source-name: PendingUnvoicedAutoAdvanceSpeed"]
  pub const PENDING_UNVOICED_AUTO_ADVANCE_SPEED_OFFSET: usize = 77;
  #[doc = "source-name: PendingUnvoicedAutoAdvanceSpeed"]
  pub unsafe fn pending_unvoiced_auto_advance_speed(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::PENDING_UNVOICED_AUTO_ADVANCE_SPEED_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: PendingUnvoicedAutoAdvanceSpeed"]
  pub unsafe fn set_pending_unvoiced_auto_advance_speed(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PENDING_UNVOICED_AUTO_ADVANCE_SPEED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCutscene {
  #[doc = "source-name: SkipCallback"]
  pub const SKIP_CALLBACK_OFFSET: usize = 56;
  #[doc = "source-name: SkipCallback"]
  pub unsafe fn skip_callback(
    &self
  ) -> *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SKIP_CALLBACK_OFFSET).cast())
  }
  #[doc = "source-name: SkipCallback"]
  pub unsafe fn set_skip_callback(
    &mut self,
    value: *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SKIP_CALLBACK_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCutscene {
  #[doc = "source-name: SkipDialogAddonId"]
  pub const SKIP_DIALOG_ADDON_ID_OFFSET: usize = 48;
  #[doc = "source-name: SkipDialogAddonId"]
  pub unsafe fn skip_dialog_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SKIP_DIALOG_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: SkipDialogAddonId"]
  pub unsafe fn set_skip_dialog_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SKIP_DIALOG_ADDON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCutscene {
  #[doc = "source-name: TalkAutoMessageSelectorAddonId"]
  pub const TALK_AUTO_MESSAGE_SELECTOR_ADDON_ID_OFFSET: usize = 68;
  #[doc = "source-name: TalkAutoMessageSelectorAddonId"]
  pub unsafe fn talk_auto_message_selector_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::TALK_AUTO_MESSAGE_SELECTOR_ADDON_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: TalkAutoMessageSelectorAddonId"]
  pub unsafe fn set_talk_auto_message_selector_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TALK_AUTO_MESSAGE_SELECTOR_ADDON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCutscene {
  #[doc = "source-name: TalkAutoMessageSelectorCancelAddonId"]
  pub const TALK_AUTO_MESSAGE_SELECTOR_CANCEL_ADDON_ID_OFFSET: usize = 72;
  #[doc = "source-name: TalkAutoMessageSelectorCancelAddonId"]
  pub unsafe fn talk_auto_message_selector_cancel_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::TALK_AUTO_MESSAGE_SELECTOR_CANCEL_ADDON_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: TalkAutoMessageSelectorCancelAddonId"]
  pub unsafe fn set_talk_auto_message_selector_cancel_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TALK_AUTO_MESSAGE_SELECTOR_CANCEL_ADDON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCutscene {
  #[doc = "source-name: TalkAutoMessageSettingAddonId"]
  pub const TALK_AUTO_MESSAGE_SETTING_ADDON_ID_OFFSET: usize = 64;
  #[doc = "source-name: TalkAutoMessageSettingAddonId"]
  pub unsafe fn talk_auto_message_setting_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::TALK_AUTO_MESSAGE_SETTING_ADDON_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: TalkAutoMessageSettingAddonId"]
  pub unsafe fn set_talk_auto_message_setting_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TALK_AUTO_MESSAGE_SETTING_ADDON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCutscene {
  #[doc = "source-name: TalkName"]
  pub const TALK_NAME_OFFSET: usize = 80;
  #[doc = "source-name: TalkName"]
  pub unsafe fn talk_name(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TALK_NAME_OFFSET).cast())
  }
  #[doc = "source-name: TalkName"]
  pub unsafe fn set_talk_name(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TALK_NAME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCutscene {
  #[doc = "source-name: TalkText"]
  pub const TALK_TEXT_OFFSET: usize = 184;
  #[doc = "source-name: TalkText"]
  pub unsafe fn talk_text(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TALK_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: TalkText"]
  pub unsafe fn set_talk_text(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TALK_TEXT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCutscene {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_cutscene_members::AgentCutsceneVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_cutscene_members::AgentCutsceneVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCutscene {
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
impl AgentCutscene {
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
impl AgentCutscene {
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
impl AgentCutscene {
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
impl AgentCutscene {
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
impl crate::native::client::ui::agent::AgentCutscene {
  /// source-name: OpenSkipDialog
  /// Generated native callable for OpenSkipDialog.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn open_skip_dialog_ade9621b32<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    callback: *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ade9621b32c0>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, callback) });
    }
  }
}