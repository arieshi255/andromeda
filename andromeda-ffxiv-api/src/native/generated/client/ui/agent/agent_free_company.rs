// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentFreeCompany {
  pub __storage: [u8; 2776]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompany {
  #[doc = "source-name: ActionTimeRemaining"]
  pub const ACTION_TIME_REMAINING_OFFSET: usize = 2704;
  #[doc = "source-name: ActionTimeRemaining"]
  pub unsafe fn action_time_remaining(
    &self
  ) -> crate::native::client::ui::agent::agent_free_company_members::FreeCompanyActionTimer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTION_TIME_REMAINING_OFFSET).cast())
  }
  #[doc = "source-name: ActionTimeRemaining"]
  pub unsafe fn set_action_time_remaining(
    &mut self,
    value: crate::native::client::ui::agent::agent_free_company_members::FreeCompanyActionTimer
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ACTION_TIME_REMAINING_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompany {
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
impl AgentFreeCompany {
  #[doc = "source-name: Board"]
  pub const BOARD_OFFSET: usize = 808;
  #[doc = "source-name: Board"]
  pub unsafe fn board(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BOARD_OFFSET).cast())
  }
  #[doc = "source-name: Board"]
  pub unsafe fn set_board(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BOARD_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompany {
  #[doc = "source-name: CurrentMemberPageIndex"]
  pub const CURRENT_MEMBER_PAGE_INDEX_OFFSET: usize = 94;
  #[doc = "source-name: CurrentMemberPageIndex"]
  pub unsafe fn current_member_page_index(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CURRENT_MEMBER_PAGE_INDEX_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CurrentMemberPageIndex"]
  pub unsafe fn set_current_member_page_index(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_MEMBER_PAGE_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompany {
  #[doc = "source-name: InfoProxyFreeCompany"]
  pub const INFO_PROXY_FREE_COMPANY_OFFSET: usize = 72;
  #[doc = "source-name: InfoProxyFreeCompany"]
  pub unsafe fn info_proxy_free_company(&self) -> *mut crate::native::client::ui::info::InfoProxyFreeCompany {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INFO_PROXY_FREE_COMPANY_OFFSET).cast())
  }
  #[doc = "source-name: InfoProxyFreeCompany"]
  pub unsafe fn set_info_proxy_free_company(
    &mut self,
    value: *mut crate::native::client::ui::info::InfoProxyFreeCompany
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INFO_PROXY_FREE_COMPANY_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompany {
  #[doc = "source-name: InfoProxyFreeCompanyMember"]
  pub const INFO_PROXY_FREE_COMPANY_MEMBER_OFFSET: usize = 80;
  #[doc = "source-name: InfoProxyFreeCompanyMember"]
  pub unsafe fn info_proxy_free_company_member(
    &self
  ) -> *mut crate::native::client::ui::info::InfoProxyFreeCompanyMember {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::INFO_PROXY_FREE_COMPANY_MEMBER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: InfoProxyFreeCompanyMember"]
  pub unsafe fn set_info_proxy_free_company_member(
    &mut self,
    value: *mut crate::native::client::ui::info::InfoProxyFreeCompanyMember
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INFO_PROXY_FREE_COMPANY_MEMBER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompany {
  #[doc = "source-name: RaptureTextModule"]
  pub const RAPTURE_TEXT_MODULE_OFFSET: usize = 64;
  #[doc = "source-name: RaptureTextModule"]
  pub unsafe fn rapture_text_module(&self) -> *mut crate::native::client::ui::misc::RaptureTextModule {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RAPTURE_TEXT_MODULE_OFFSET).cast())
  }
  #[doc = "source-name: RaptureTextModule"]
  pub unsafe fn set_rapture_text_module(&mut self, value: *mut crate::native::client::ui::misc::RaptureTextModule) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RAPTURE_TEXT_MODULE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompany {
  #[doc = "source-name: ShortMessage"]
  pub const SHORT_MESSAGE_OFFSET: usize = 1240;
  #[doc = "source-name: ShortMessage"]
  pub unsafe fn short_message(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHORT_MESSAGE_OFFSET).cast())
  }
  #[doc = "source-name: ShortMessage"]
  pub unsafe fn set_short_message(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SHORT_MESSAGE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompany {
  #[doc = "source-name: Slogan"]
  pub const SLOGAN_OFFSET: usize = 1024;
  #[doc = "source-name: Slogan"]
  pub unsafe fn slogan(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SLOGAN_OFFSET).cast())
  }
  #[doc = "source-name: Slogan"]
  pub unsafe fn set_slogan(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SLOGAN_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompany {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_free_company_members::AgentFreeCompanyVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_free_company_members::AgentFreeCompanyVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompany {
  #[doc = "source-name: board2"]
  pub const BOARD2_OFFSET: usize = 912;
  #[doc = "source-name: board2"]
  pub unsafe fn board2(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BOARD2_OFFSET).cast())
  }
  #[doc = "source-name: board2"]
  pub unsafe fn set_board2(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BOARD2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompany {
  #[doc = "source-name: shortMessage2"]
  pub const SHORT_MESSAGE2_OFFSET: usize = 1344;
  #[doc = "source-name: shortMessage2"]
  pub unsafe fn short_message2(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHORT_MESSAGE2_OFFSET).cast())
  }
  #[doc = "source-name: shortMessage2"]
  pub unsafe fn set_short_message2(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SHORT_MESSAGE2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompany {
  #[doc = "source-name: slogan2"]
  pub const SLOGAN2_OFFSET: usize = 1128;
  #[doc = "source-name: slogan2"]
  pub unsafe fn slogan2(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SLOGAN2_OFFSET).cast())
  }
  #[doc = "source-name: slogan2"]
  pub unsafe fn set_slogan2(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SLOGAN2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompany {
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
impl AgentFreeCompany {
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
impl AgentFreeCompany {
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
impl AgentFreeCompany {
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
impl AgentFreeCompany {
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
impl crate::native::client::ui::agent::AgentFreeCompany {
  /// source-name: OpenContextMenuForMember
  /// Generated native callable for OpenContextMenuForMember.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn open_context_menu_for_member_802c00837e<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    member_index: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_802c00837e62>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, member_index) });
    }
  }
}