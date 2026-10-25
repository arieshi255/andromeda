// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct InfoProxyLetter {
  pub __storage: [u8; 30432]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyLetter {
  #[doc = "source-name: HasLettersFromGameMasters"]
  pub const HAS_LETTERS_FROM_GAME_MASTERS_OFFSET: usize = 42;
  #[doc = "source-name: HasLettersFromGameMasters"]
  pub unsafe fn has_letters_from_game_masters(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::HAS_LETTERS_FROM_GAME_MASTERS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: HasLettersFromGameMasters"]
  pub unsafe fn set_has_letters_from_game_masters(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HAS_LETTERS_FROM_GAME_MASTERS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyLetter {
  #[doc = "source-name: HasLettersFromSupportDesk"]
  pub const HAS_LETTERS_FROM_SUPPORT_DESK_OFFSET: usize = 43;
  #[doc = "source-name: HasLettersFromSupportDesk"]
  pub unsafe fn has_letters_from_support_desk(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::HAS_LETTERS_FROM_SUPPORT_DESK_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: HasLettersFromSupportDesk"]
  pub unsafe fn set_has_letters_from_support_desk(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HAS_LETTERS_FROM_SUPPORT_DESK_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyLetter {
  #[doc = "source-name: InfoProxyPageInterface"]
  pub const INFO_PROXY_PAGE_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: InfoProxyPageInterface"]
  pub unsafe fn info_proxy_page_interface(&self) -> crate::native::client::ui::info::InfoProxyPageInterface {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::INFO_PROXY_PAGE_INTERFACE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: InfoProxyPageInterface"]
  pub unsafe fn set_info_proxy_page_interface(
    &mut self,
    value: crate::native::client::ui::info::InfoProxyPageInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INFO_PROXY_PAGE_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyLetter {
  #[doc = "source-name: NumAttachments"]
  pub const NUM_ATTACHMENTS_OFFSET: usize = 36;
  #[doc = "source-name: NumAttachments"]
  pub unsafe fn num_attachments(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUM_ATTACHMENTS_OFFSET).cast())
  }
  #[doc = "source-name: NumAttachments"]
  pub unsafe fn set_num_attachments(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NUM_ATTACHMENTS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyLetter {
  #[doc = "source-name: NumLettersFromFriends"]
  pub const NUM_LETTERS_FROM_FRIENDS_OFFSET: usize = 39;
  #[doc = "source-name: NumLettersFromFriends"]
  pub unsafe fn num_letters_from_friends(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::NUM_LETTERS_FROM_FRIENDS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: NumLettersFromFriends"]
  pub unsafe fn set_num_letters_from_friends(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::NUM_LETTERS_FROM_FRIENDS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyLetter {
  #[doc = "source-name: NumLettersFromGameMasters"]
  pub const NUM_LETTERS_FROM_GAME_MASTERS_OFFSET: usize = 41;
  #[doc = "source-name: NumLettersFromGameMasters"]
  pub unsafe fn num_letters_from_game_masters(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::NUM_LETTERS_FROM_GAME_MASTERS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: NumLettersFromGameMasters"]
  pub unsafe fn set_num_letters_from_game_masters(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::NUM_LETTERS_FROM_GAME_MASTERS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyLetter {
  #[doc = "source-name: NumLettersFromPurchases"]
  pub const NUM_LETTERS_FROM_PURCHASES_OFFSET: usize = 40;
  #[doc = "source-name: NumLettersFromPurchases"]
  pub unsafe fn num_letters_from_purchases(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::NUM_LETTERS_FROM_PURCHASES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: NumLettersFromPurchases"]
  pub unsafe fn set_num_letters_from_purchases(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::NUM_LETTERS_FROM_PURCHASES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyLetter {
  #[doc = "source-name: NumNewLetters"]
  pub const NUM_NEW_LETTERS_OFFSET: usize = 38;
  #[doc = "source-name: NumNewLetters"]
  pub unsafe fn num_new_letters(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUM_NEW_LETTERS_OFFSET).cast())
  }
  #[doc = "source-name: NumNewLetters"]
  pub unsafe fn set_num_new_letters(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NUM_NEW_LETTERS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyLetter {
  #[doc = "source-name: NumOfDeniedLetters"]
  pub const NUM_OF_DENIED_LETTERS_OFFSET: usize = 32;
  #[doc = "source-name: NumOfDeniedLetters"]
  pub unsafe fn num_of_denied_letters(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUM_OF_DENIED_LETTERS_OFFSET).cast())
  }
  #[doc = "source-name: NumOfDeniedLetters"]
  pub unsafe fn set_num_of_denied_letters(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::NUM_OF_DENIED_LETTERS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyLetter {
  #[doc = "source-name: UnkString0"]
  pub const UNK_STRING0_OFFSET: usize = 30216;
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
impl InfoProxyLetter {
  #[doc = "source-name: UnkString1"]
  pub const UNK_STRING1_OFFSET: usize = 30320;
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
impl InfoProxyLetter {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::info::info_proxy_letter_members::InfoProxyLetterVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::info::info_proxy_letter_members::InfoProxyLetterVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyLetter {
  #[doc = "source-name: _letters"]
  pub const _LETTERS_OFFSET: usize = 48;
  #[doc = "source-name: _letters"]
  pub unsafe fn _letters(&self) -> [crate::native::client::ui::info::info_proxy_letter_members::Letter; 130] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_LETTERS_OFFSET).cast())
  }
  #[doc = "source-name: _letters"]
  pub unsafe fn set__letters(
    &mut self,
    value: [crate::native::client::ui::info::info_proxy_letter_members::Letter; 130]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_LETTERS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyLetter {
  #[doc = "source-name: InfoProxyPageInterface.CurrentRequestId"]
  pub const BASE_INFO_PROXY_PAGE_INTERFACE_CURRENT_REQUEST_ID_OFFSET: usize = 25;
  #[doc = "source-name: InfoProxyPageInterface.CurrentRequestId"]
  pub unsafe fn base_info_proxy_page_interface_current_request_id_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_PAGE_INTERFACE_CURRENT_REQUEST_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyLetter {
  #[doc = "source-name: InfoProxyPageInterface.EntryCount"]
  pub const BASE_INFO_PROXY_PAGE_INTERFACE_ENTRY_COUNT_OFFSET: usize = 16;
  #[doc = "source-name: InfoProxyPageInterface.EntryCount"]
  pub unsafe fn base_info_proxy_page_interface_entry_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_PAGE_INTERFACE_ENTRY_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyLetter {
  #[doc = "source-name: InfoProxyPageInterface.InfoProxyInterface"]
  pub const BASE_INFO_PROXY_PAGE_INTERFACE_INFO_PROXY_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: InfoProxyPageInterface.InfoProxyInterface"]
  pub unsafe fn base_info_proxy_page_interface_info_proxy_interface_ptr(
    &self
  ) -> *const crate::native::client::ui::info::InfoProxyInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_PAGE_INTERFACE_INFO_PROXY_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyLetter {
  #[doc = "source-name: InfoProxyPageInterface.NextRequestId"]
  pub const BASE_INFO_PROXY_PAGE_INTERFACE_NEXT_REQUEST_ID_OFFSET: usize = 24;
  #[doc = "source-name: InfoProxyPageInterface.NextRequestId"]
  pub unsafe fn base_info_proxy_page_interface_next_request_id_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_PAGE_INTERFACE_NEXT_REQUEST_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyLetter {
  #[doc = "source-name: InfoProxyPageInterface.UIModule"]
  pub const BASE_INFO_PROXY_PAGE_INTERFACE_UI_MODULE_OFFSET: usize = 8;
  #[doc = "source-name: InfoProxyPageInterface.UIModule"]
  pub unsafe fn base_info_proxy_page_interface_ui_module_ptr(&self) -> *const *mut crate::native::client::ui::UIModule {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_PAGE_INTERFACE_UI_MODULE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyLetter {
  #[doc = "source-name: InfoProxyPageInterface.VirtualTable"]
  pub const BASE_INFO_PROXY_PAGE_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: InfoProxyPageInterface.VirtualTable"]
  pub unsafe fn base_info_proxy_page_interface_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::info::info_proxy_page_interface_members::InfoProxyPageInterfaceVirtualTable
  {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_PAGE_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::info::InfoProxyLetter {
  /// source-name: DeleteLetter
  /// Generated native callable for DeleteLetter.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn delete_letter_e8699af14b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    letter_index: u32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e8699af14b2e>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, letter_index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::info::InfoProxyLetter {
  /// source-name: RequestRewardDelivery
  /// Generated native callable for RequestRewardDelivery.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn request_reward_delivery_b0fedd95d5<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b0fedd95d5df>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::info::InfoProxyLetter {
  /// source-name: TakeAttachments
  /// Generated native callable for TakeAttachments.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn take_attachments_67c0b52865<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    letter_index: u32,
    attatchment_slot: i32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_67c0b52865ca>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, i32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, letter_index, attatchment_slot) });
    }
  }
}