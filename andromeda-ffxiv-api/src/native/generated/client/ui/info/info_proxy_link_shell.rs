// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct InfoProxyLinkshell {
  pub __storage: [u8; 488]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyLinkshell {
  #[doc = "source-name: ActiveLinkShell"]
  pub const ACTIVE_LINK_SHELL_OFFSET: usize = 464;
  #[doc = "source-name: ActiveLinkShell"]
  pub unsafe fn active_link_shell(&self) -> crate::native::client::ui::info::info_proxy_linkshell_members::Entry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTIVE_LINK_SHELL_OFFSET).cast())
  }
  #[doc = "source-name: ActiveLinkShell"]
  pub unsafe fn set_active_link_shell(
    &mut self,
    value: crate::native::client::ui::info::info_proxy_linkshell_members::Entry
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ACTIVE_LINK_SHELL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyLinkshell {
  #[doc = "source-name: ActiveLinkShellIndex"]
  pub const ACTIVE_LINK_SHELL_INDEX_OFFSET: usize = 456;
  #[doc = "source-name: ActiveLinkShellIndex"]
  pub unsafe fn active_link_shell_index(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTIVE_LINK_SHELL_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: ActiveLinkShellIndex"]
  pub unsafe fn set_active_link_shell_index(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ACTIVE_LINK_SHELL_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyLinkshell {
  #[doc = "source-name: InfoProxyInterface"]
  pub const INFO_PROXY_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: InfoProxyInterface"]
  pub unsafe fn info_proxy_interface(&self) -> crate::native::client::ui::info::InfoProxyInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INFO_PROXY_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: InfoProxyInterface"]
  pub unsafe fn set_info_proxy_interface(&mut self, value: crate::native::client::ui::info::InfoProxyInterface) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INFO_PROXY_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyLinkshell {
  #[doc = "source-name: UnkString0"]
  pub const UNK_STRING0_OFFSET: usize = 56;
  #[doc = "source-name: UnkString0"]
  pub unsafe fn unk_string0(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_STRING0_OFFSET).cast())
  }
  #[doc = "source-name: UnkString0"]
  pub unsafe fn set_unk_string0(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_STRING0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyLinkshell {
  #[doc = "source-name: UnkString1"]
  pub const UNK_STRING1_OFFSET: usize = 160;
  #[doc = "source-name: UnkString1"]
  pub unsafe fn unk_string1(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_STRING1_OFFSET).cast())
  }
  #[doc = "source-name: UnkString1"]
  pub unsafe fn set_unk_string1(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_STRING1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyLinkshell {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::info::info_proxy_linkshell_members::InfoProxyLinkshellVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::info::info_proxy_linkshell_members::InfoProxyLinkshellVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyLinkshell {
  #[doc = "source-name: _linkShells"]
  pub const _LINK_SHELLS_OFFSET: usize = 264;
  #[doc = "source-name: _linkShells"]
  pub unsafe fn _link_shells(&self) -> [crate::native::client::ui::info::info_proxy_linkshell_members::Entry; 8] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_LINK_SHELLS_OFFSET).cast())
  }
  #[doc = "source-name: _linkShells"]
  pub unsafe fn set__link_shells(
    &mut self,
    value: [crate::native::client::ui::info::info_proxy_linkshell_members::Entry; 8]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_LINK_SHELLS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyLinkshell {
  #[doc = "source-name: InfoProxyInterface.EntryCount"]
  pub const BASE_INFO_PROXY_INTERFACE_ENTRY_COUNT_OFFSET: usize = 16;
  #[doc = "source-name: InfoProxyInterface.EntryCount"]
  pub unsafe fn base_info_proxy_interface_entry_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_INTERFACE_ENTRY_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyLinkshell {
  #[doc = "source-name: InfoProxyInterface.UIModule"]
  pub const BASE_INFO_PROXY_INTERFACE_UI_MODULE_OFFSET: usize = 8;
  #[doc = "source-name: InfoProxyInterface.UIModule"]
  pub unsafe fn base_info_proxy_interface_ui_module_ptr(&self) -> *const *mut crate::native::client::ui::UIModule {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_INTERFACE_UI_MODULE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyLinkshell {
  #[doc = "source-name: InfoProxyInterface.VirtualTable"]
  pub const BASE_INFO_PROXY_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: InfoProxyInterface.VirtualTable"]
  pub unsafe fn base_info_proxy_interface_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::info::info_proxy_interface_members::InfoProxyInterfaceVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::info::InfoProxyLinkshell {
  /// source-name: GetLinkshellInfo
  /// Generated native callable for GetLinkshellInfo.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_linkshell_info_adf7c85709<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: u32
  ) -> Result<
    *mut crate::native::client::ui::info::info_proxy_linkshell_members::Entry,
    crate::native::support::CallError
  > {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_adf7c8570981>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> *mut crate::native::client::ui::info::info_proxy_linkshell_members::Entry = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index) });
    }
  }
}