// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct InfoProxyPartyInvite {
  pub __storage: [u8; 328]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyPartyInvite {
  #[doc = "source-name: InfoProxyInvitedInterface"]
  pub const INFO_PROXY_INVITED_INTERFACE_OFFSET: usize = 40;
  #[doc = "source-name: InfoProxyInvitedInterface"]
  pub unsafe fn info_proxy_invited_interface(&self) -> crate::native::client::ui::info::InfoProxyInvitedInterface {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::INFO_PROXY_INVITED_INTERFACE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: InfoProxyInvitedInterface"]
  pub unsafe fn set_info_proxy_invited_interface(
    &mut self,
    value: crate::native::client::ui::info::InfoProxyInvitedInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INFO_PROXY_INVITED_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyPartyInvite {
  #[doc = "source-name: InfoProxyInvitedList"]
  pub const INFO_PROXY_INVITED_LIST_OFFSET: usize = 0;
  #[doc = "source-name: InfoProxyInvitedList"]
  pub unsafe fn info_proxy_invited_list(&self) -> crate::native::client::ui::info::InfoProxyInvitedList {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INFO_PROXY_INVITED_LIST_OFFSET).cast())
  }
  #[doc = "source-name: InfoProxyInvitedList"]
  pub unsafe fn set_info_proxy_invited_list(&mut self, value: crate::native::client::ui::info::InfoProxyInvitedList) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INFO_PROXY_INVITED_LIST_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyPartyInvite {
  #[doc = "source-name: InviteTime"]
  pub const INVITE_TIME_OFFSET: usize = 60;
  #[doc = "source-name: InviteTime"]
  pub unsafe fn invite_time(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INVITE_TIME_OFFSET).cast())
  }
  #[doc = "source-name: InviteTime"]
  pub unsafe fn set_invite_time(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::INVITE_TIME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyPartyInvite {
  #[doc = "source-name: InviterName"]
  pub const INVITER_NAME_OFFSET: usize = 72;
  #[doc = "source-name: InviterName"]
  pub unsafe fn inviter_name(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INVITER_NAME_OFFSET).cast())
  }
  #[doc = "source-name: InviterName"]
  pub unsafe fn set_inviter_name(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::INVITER_NAME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyPartyInvite {
  #[doc = "source-name: InviterNameWithHomeworld"]
  pub const INVITER_NAME_WITH_HOMEWORLD_OFFSET: usize = 176;
  #[doc = "source-name: InviterNameWithHomeworld"]
  pub unsafe fn inviter_name_with_homeworld(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::INVITER_NAME_WITH_HOMEWORLD_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: InviterNameWithHomeworld"]
  pub unsafe fn set_inviter_name_with_homeworld(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INVITER_NAME_WITH_HOMEWORLD_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyPartyInvite {
  #[doc = "source-name: InviterWorldId"]
  pub const INVITER_WORLD_ID_OFFSET: usize = 66;
  #[doc = "source-name: InviterWorldId"]
  pub unsafe fn inviter_world_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INVITER_WORLD_ID_OFFSET).cast())
  }
  #[doc = "source-name: InviterWorldId"]
  pub unsafe fn set_inviter_world_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::INVITER_WORLD_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyPartyInvite {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::info::info_proxy_party_invite_members::InfoProxyPartyInviteVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::info::info_proxy_party_invite_members::InfoProxyPartyInviteVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyPartyInvite {
  #[doc = "source-name: InfoProxyInvitedList.EntryCount"]
  pub const BASE_INFO_PROXY_INVITED_LIST_ENTRY_COUNT_OFFSET: usize = 16;
  #[doc = "source-name: InfoProxyInvitedList.EntryCount"]
  pub unsafe fn base_info_proxy_invited_list_entry_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_INVITED_LIST_ENTRY_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyPartyInvite {
  #[doc = "source-name: InfoProxyInvitedList.InfoProxyInterface"]
  pub const BASE_INFO_PROXY_INVITED_LIST_INFO_PROXY_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: InfoProxyInvitedList.InfoProxyInterface"]
  pub unsafe fn base_info_proxy_invited_list_info_proxy_interface_ptr(
    &self
  ) -> *const crate::native::client::ui::info::InfoProxyInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_INVITED_LIST_INFO_PROXY_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyPartyInvite {
  #[doc = "source-name: InfoProxyInvitedList.UIModule"]
  pub const BASE_INFO_PROXY_INVITED_LIST_UI_MODULE_OFFSET: usize = 8;
  #[doc = "source-name: InfoProxyInvitedList.UIModule"]
  pub unsafe fn base_info_proxy_invited_list_ui_module_ptr(&self) -> *const *mut crate::native::client::ui::UIModule {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_INVITED_LIST_UI_MODULE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyPartyInvite {
  #[doc = "source-name: InfoProxyInvitedList.VirtualTable"]
  pub const BASE_INFO_PROXY_INVITED_LIST_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: InfoProxyInvitedList.VirtualTable"]
  pub unsafe fn base_info_proxy_invited_list_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::info::info_proxy_invited_list_members::InfoProxyInvitedListVirtualTable
  {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_INVITED_LIST_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::info::InfoProxyPartyInvite {
  /// source-name: InviteToPartyContentId
  /// Generated native callable for InviteToPartyContentId.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn invite_to_party_content_id_a764c50e08<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    content_id: u64,
    world_id: u16
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a764c50e08d9>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u64, u16) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, content_id, world_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::info::InfoProxyPartyInvite {
  /// source-name: InviteToPartyInInstanceByContentId
  /// Generated native callable for InviteToPartyInInstanceByContentId.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn invite_to_party_in_instance_by_content_id_ce7aebed5f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    content_id: u64
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ce7aebed5f0f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u64) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, content_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::info::InfoProxyPartyInvite {
  /// source-name: InviteToPartyInInstanceByEntityId
  /// Generated native callable for InviteToPartyInInstanceByEntityId.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn invite_to_party_in_instance_by_entity_id_ba6abaadfd<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    entity_id: u32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ba6abaadfd3d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, entity_id) });
    }
  }
}