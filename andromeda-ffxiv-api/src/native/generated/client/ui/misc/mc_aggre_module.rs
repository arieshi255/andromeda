// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct McAggreModule {
  pub __storage: [u8; 712]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl McAggreModule {
  #[doc = "source-name: Unk2C0"]
  pub const UNK2C0_OFFSET: usize = 704;
  #[doc = "source-name: Unk2C0"]
  pub unsafe fn unk2c0(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK2C0_OFFSET).cast())
  }
  #[doc = "source-name: Unk2C0"]
  pub unsafe fn set_unk2c0(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK2C0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl McAggreModule {
  #[doc = "source-name: Unk2C1"]
  pub const UNK2C1_OFFSET: usize = 705;
  #[doc = "source-name: Unk2C1"]
  pub unsafe fn unk2c1(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK2C1_OFFSET).cast())
  }
  #[doc = "source-name: Unk2C1"]
  pub unsafe fn set_unk2c1(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK2C1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl McAggreModule {
  #[doc = "source-name: UnkTimestamp"]
  pub const UNK_TIMESTAMP_OFFSET: usize = 72;
  #[doc = "source-name: UnkTimestamp"]
  pub unsafe fn unk_timestamp(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_TIMESTAMP_OFFSET).cast())
  }
  #[doc = "source-name: UnkTimestamp"]
  pub unsafe fn set_unk_timestamp(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UNK_TIMESTAMP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl McAggreModule {
  #[doc = "source-name: UserFileEvent"]
  pub const USER_FILE_EVENT_OFFSET: usize = 0;
  #[doc = "source-name: UserFileEvent"]
  pub unsafe fn user_file_event(&self) -> crate::native::client::ui::misc::user_file_manager_members::UserFileEvent {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::USER_FILE_EVENT_OFFSET).cast())
  }
  #[doc = "source-name: UserFileEvent"]
  pub unsafe fn set_user_file_event(
    &mut self,
    value: crate::native::client::ui::misc::user_file_manager_members::UserFileEvent
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::USER_FILE_EVENT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl McAggreModule {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::misc::mc_aggre_module_members::McAggreModuleVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::misc::mc_aggre_module_members::McAggreModuleVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl McAggreModule {
  #[doc = "source-name: _failedUsages"]
  pub const _FAILED_USAGES_OFFSET: usize = 388;
  #[doc = "source-name: _failedUsages"]
  pub unsafe fn _failed_usages(&self) -> [i32; 78] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_FAILED_USAGES_OFFSET).cast())
  }
  #[doc = "source-name: _failedUsages"]
  pub unsafe fn set__failed_usages(&mut self, value: [i32; 78]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_FAILED_USAGES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl McAggreModule {
  #[doc = "source-name: _usages"]
  pub const _USAGES_OFFSET: usize = 76;
  #[doc = "source-name: _usages"]
  pub unsafe fn _usages(&self) -> [i32; 78] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_USAGES_OFFSET).cast())
  }
  #[doc = "source-name: _usages"]
  pub unsafe fn set__usages(&mut self, value: [i32; 78]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_USAGES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl McAggreModule {
  #[doc = "source-name: UserFileEvent.CharacterContentId"]
  pub const BASE_USER_FILE_EVENT_CHARACTER_CONTENT_ID_OFFSET: usize = 8;
  #[doc = "source-name: UserFileEvent.CharacterContentId"]
  pub unsafe fn base_user_file_event_character_content_id_ptr(&self) -> *const u64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_CHARACTER_CONTENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl McAggreModule {
  #[doc = "source-name: UserFileEvent.HasChanges"]
  pub const BASE_USER_FILE_EVENT_HAS_CHANGES_OFFSET: usize = 68;
  #[doc = "source-name: UserFileEvent.HasChanges"]
  pub unsafe fn base_user_file_event_has_changes_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_HAS_CHANGES_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl McAggreModule {
  #[doc = "source-name: UserFileEvent.IsSavePending"]
  pub const BASE_USER_FILE_EVENT_IS_SAVE_PENDING_OFFSET: usize = 69;
  #[doc = "source-name: UserFileEvent.IsSavePending"]
  pub unsafe fn base_user_file_event_is_save_pending_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_IS_SAVE_PENDING_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl McAggreModule {
  #[doc = "source-name: UserFileEvent.IsVirtual"]
  pub const BASE_USER_FILE_EVENT_IS_VIRTUAL_OFFSET: usize = 70;
  #[doc = "source-name: UserFileEvent.IsVirtual"]
  pub unsafe fn base_user_file_event_is_virtual_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_IS_VIRTUAL_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl McAggreModule {
  #[doc = "source-name: UserFileEvent.TempDataBytesWritten"]
  pub const BASE_USER_FILE_EVENT_TEMP_DATA_BYTES_WRITTEN_OFFSET: usize = 32;
  #[doc = "source-name: UserFileEvent.TempDataBytesWritten"]
  pub unsafe fn base_user_file_event_temp_data_bytes_written_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_TEMP_DATA_BYTES_WRITTEN_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl McAggreModule {
  #[doc = "source-name: UserFileEvent.TempDataPtr"]
  pub const BASE_USER_FILE_EVENT_TEMP_DATA_PTR_OFFSET: usize = 24;
  #[doc = "source-name: UserFileEvent.TempDataPtr"]
  pub unsafe fn base_user_file_event_temp_data_ptr_ptr(&self) -> *const isize {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_TEMP_DATA_PTR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl McAggreModule {
  #[doc = "source-name: UserFileEvent.Unk3C"]
  pub const BASE_USER_FILE_EVENT_UNK3C_OFFSET: usize = 60;
  #[doc = "source-name: UserFileEvent.Unk3C"]
  pub unsafe fn base_user_file_event_unk3c_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_UNK3C_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl McAggreModule {
  #[doc = "source-name: UserFileEvent.Unk40"]
  pub const BASE_USER_FILE_EVENT_UNK40_OFFSET: usize = 64;
  #[doc = "source-name: UserFileEvent.Unk40"]
  pub unsafe fn base_user_file_event_unk40_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_UNK40_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl McAggreModule {
  #[doc = "source-name: UserFileEvent.UserFileManager"]
  pub const BASE_USER_FILE_EVENT_USER_FILE_MANAGER_OFFSET: usize = 16;
  #[doc = "source-name: UserFileEvent.UserFileManager"]
  pub unsafe fn base_user_file_event_user_file_manager_ptr(&self) -> *const isize {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_USER_FILE_MANAGER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl McAggreModule {
  #[doc = "source-name: UserFileEvent.VirtualTable"]
  pub const BASE_USER_FILE_EVENT_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: UserFileEvent.VirtualTable"]  pub unsafe fn base_user_file_event_virtual_table_ptr(&self) -> *const *mut crate::native::client::ui::misc::user_file_manager_members::user_file_event_members::UserFileEventVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl McAggreModule {
  #[doc = "source-name: UserFileEvent._fileName"]
  pub const BASE_USER_FILE_EVENT__FILE_NAME_OFFSET: usize = 48;
  #[doc = "source-name: UserFileEvent._fileName"]
  pub unsafe fn base_user_file_event__file_name_ptr(&self) -> *const [u8; 12] {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT__FILE_NAME_OFFSET)
      .cast()
  }
}
