// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct FloatingGamepadTextInputDismissedCallback {
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FloatingGamepadTextInputDismissedCallback {
  #[doc = "source-name: SteamCallbackBase"]
  pub const STEAM_CALLBACK_BASE_OFFSET: usize = 0;
  #[doc = "source-name: SteamCallbackBase"]
  pub unsafe fn steam_callback_base(&self) -> crate::native::component::steam_api::SteamCallbackBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STEAM_CALLBACK_BASE_OFFSET).cast())
  }
  #[doc = "source-name: SteamCallbackBase"]
  pub unsafe fn set_steam_callback_base(&mut self, value: crate::native::component::steam_api::SteamCallbackBase) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::STEAM_CALLBACK_BASE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FloatingGamepadTextInputDismissedCallback {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::component::steam_api::callbacks::floating_gamepad_text_input_dismissed_callback_members::FloatingGamepadTextInputDismissedCallbackVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::steam_api::callbacks::floating_gamepad_text_input_dismissed_callback_members::FloatingGamepadTextInputDismissedCallbackVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FloatingGamepadTextInputDismissedCallback {
  #[doc = "source-name: SteamCallbackBase.CallbackId"]
  pub const BASE_STEAM_CALLBACK_BASE_CALLBACK_ID_OFFSET: usize = 12;
  #[doc = "source-name: SteamCallbackBase.CallbackId"]
  pub unsafe fn base_steam_callback_base_callback_id_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_STEAM_CALLBACK_BASE_CALLBACK_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FloatingGamepadTextInputDismissedCallback {
  #[doc = "source-name: SteamCallbackBase.Flags"]
  pub const BASE_STEAM_CALLBACK_BASE_FLAGS_OFFSET: usize = 8;
  #[doc = "source-name: SteamCallbackBase.Flags"]
  pub unsafe fn base_steam_callback_base_flags_ptr(
    &self
  ) -> *const crate::native::component::steam_api::steam_callback_base_members::SteamCallbackFlags {
    (self as *const Self as *const u8)
      .add(Self::BASE_STEAM_CALLBACK_BASE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FloatingGamepadTextInputDismissedCallback {
  #[doc = "source-name: SteamCallbackBase.VirtualTable"]
  pub const BASE_STEAM_CALLBACK_BASE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: SteamCallbackBase.VirtualTable"]
  pub unsafe fn base_steam_callback_base_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::steam_api::steam_callback_base_members::SteamCallbackBaseVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_STEAM_CALLBACK_BASE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
