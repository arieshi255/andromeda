// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ClipBoard {
  pub __storage: [u8; 224]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClipBoard {
  #[doc = "source-name: ClipBoardInterface"]
  pub const CLIP_BOARD_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: ClipBoardInterface"]
  pub unsafe fn clip_board_interface(&self) -> crate::native::client::system::input::ClipBoardInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CLIP_BOARD_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: ClipBoardInterface"]
  pub unsafe fn set_clip_board_interface(&mut self, value: crate::native::client::system::input::ClipBoardInterface) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CLIP_BOARD_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClipBoard {
  #[doc = "source-name: CopyStagingText"]
  pub const COPY_STAGING_TEXT_OFFSET: usize = 112;
  #[doc = "source-name: CopyStagingText"]
  pub unsafe fn copy_staging_text(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COPY_STAGING_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: CopyStagingText"]
  pub unsafe fn set_copy_staging_text(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COPY_STAGING_TEXT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClipBoard {
  #[doc = "source-name: SystemClipboardText"]
  pub const SYSTEM_CLIPBOARD_TEXT_OFFSET: usize = 8;
  #[doc = "source-name: SystemClipboardText"]
  pub unsafe fn system_clipboard_text(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SYSTEM_CLIPBOARD_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: SystemClipboardText"]
  pub unsafe fn set_system_clipboard_text(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SYSTEM_CLIPBOARD_TEXT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClipBoard {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::system::input::clip_board_members::ClipBoardVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::system::input::clip_board_members::ClipBoardVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClipBoard {
  #[doc = "source-name: ClipBoardInterface.VirtualTable"]
  pub const BASE_CLIP_BOARD_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ClipBoardInterface.VirtualTable"]
  pub unsafe fn base_clip_board_interface_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::system::input::clip_board_interface_members::ClipBoardInterfaceVirtualTable
  {
    (self as *const Self as *const u8)
      .add(Self::BASE_CLIP_BOARD_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
