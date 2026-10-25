// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct QuickPanelModule {
  pub __storage: [u8; 624]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuickPanelModule {
  #[doc = "source-name: Flags"]
  pub const FLAGS_OFFSET: usize = 620;
  #[doc = "source-name: Flags"]
  pub unsafe fn flags(&self) -> crate::native::client::ui::misc::quick_panel_module_members::QuickPanelFlag {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: Flags"]
  pub unsafe fn set_flags(
    &mut self,
    value: crate::native::client::ui::misc::quick_panel_module_members::QuickPanelFlag
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuickPanelModule {
  #[doc = "source-name: PanelOpenIndex"]
  pub const PANEL_OPEN_INDEX_OFFSET: usize = 623;
  #[doc = "source-name: PanelOpenIndex"]
  pub unsafe fn panel_open_index(&self) -> i8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PANEL_OPEN_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: PanelOpenIndex"]
  pub unsafe fn set_panel_open_index(&mut self, value: i8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PANEL_OPEN_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuickPanelModule {
  #[doc = "source-name: Settings"]
  pub const SETTINGS_OFFSET: usize = 616;
  #[doc = "source-name: Settings"]
  pub unsafe fn settings(&self) -> crate::native::client::ui::misc::quick_panel_module_members::QuickPanelSetting {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SETTINGS_OFFSET).cast())
  }
  #[doc = "source-name: Settings"]
  pub unsafe fn set_settings(
    &mut self,
    value: crate::native::client::ui::misc::quick_panel_module_members::QuickPanelSetting
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SETTINGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuickPanelModule {
  #[doc = "source-name: Tint"]
  pub const TINT_OFFSET: usize = 622;
  #[doc = "source-name: Tint"]
  pub unsafe fn tint(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TINT_OFFSET).cast())
  }
  #[doc = "source-name: Tint"]
  pub unsafe fn set_tint(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TINT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuickPanelModule {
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
impl QuickPanelModule {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::misc::quick_panel_module_members::QuickPanelModuleVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::misc::quick_panel_module_members::QuickPanelModuleVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuickPanelModule {
  #[doc = "source-name: _panel0CommandIds"]
  pub const _PANEL0_COMMAND_IDS_OFFSET: usize = 100;
  #[doc = "source-name: _panel0CommandIds"]
  pub unsafe fn _panel0_command_ids(&self) -> [u32; 25] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_PANEL0_COMMAND_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _panel0CommandIds"]
  pub unsafe fn set__panel0_command_ids(&mut self, value: [u32; 25]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_PANEL0_COMMAND_IDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuickPanelModule {
  #[doc = "source-name: _panel0CommandTypes"]
  pub const _PANEL0_COMMAND_TYPES_OFFSET: usize = 72;
  #[doc = "source-name: _panel0CommandTypes"]
  pub unsafe fn _panel0_command_types(
    &self
  ) -> [crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlotType; 25] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_PANEL0_COMMAND_TYPES_OFFSET).cast())
  }
  #[doc = "source-name: _panel0CommandTypes"]
  pub unsafe fn set__panel0_command_types(
    &mut self,
    value: [crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlotType; 25]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_PANEL0_COMMAND_TYPES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuickPanelModule {
  #[doc = "source-name: _panel1CommandIds"]
  pub const _PANEL1_COMMAND_IDS_OFFSET: usize = 228;
  #[doc = "source-name: _panel1CommandIds"]
  pub unsafe fn _panel1_command_ids(&self) -> [u32; 25] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_PANEL1_COMMAND_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _panel1CommandIds"]
  pub unsafe fn set__panel1_command_ids(&mut self, value: [u32; 25]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_PANEL1_COMMAND_IDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuickPanelModule {
  #[doc = "source-name: _panel1CommandTypes"]
  pub const _PANEL1_COMMAND_TYPES_OFFSET: usize = 200;
  #[doc = "source-name: _panel1CommandTypes"]
  pub unsafe fn _panel1_command_types(
    &self
  ) -> [crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlotType; 25] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_PANEL1_COMMAND_TYPES_OFFSET).cast())
  }
  #[doc = "source-name: _panel1CommandTypes"]
  pub unsafe fn set__panel1_command_types(
    &mut self,
    value: [crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlotType; 25]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_PANEL1_COMMAND_TYPES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuickPanelModule {
  #[doc = "source-name: _panel2CommandIds"]
  pub const _PANEL2_COMMAND_IDS_OFFSET: usize = 356;
  #[doc = "source-name: _panel2CommandIds"]
  pub unsafe fn _panel2_command_ids(&self) -> [u32; 25] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_PANEL2_COMMAND_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _panel2CommandIds"]
  pub unsafe fn set__panel2_command_ids(&mut self, value: [u32; 25]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_PANEL2_COMMAND_IDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuickPanelModule {
  #[doc = "source-name: _panel2CommandTypes"]
  pub const _PANEL2_COMMAND_TYPES_OFFSET: usize = 328;
  #[doc = "source-name: _panel2CommandTypes"]
  pub unsafe fn _panel2_command_types(
    &self
  ) -> [crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlotType; 25] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_PANEL2_COMMAND_TYPES_OFFSET).cast())
  }
  #[doc = "source-name: _panel2CommandTypes"]
  pub unsafe fn set__panel2_command_types(
    &mut self,
    value: [crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlotType; 25]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_PANEL2_COMMAND_TYPES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuickPanelModule {
  #[doc = "source-name: _panel3CommandIds"]
  pub const _PANEL3_COMMAND_IDS_OFFSET: usize = 484;
  #[doc = "source-name: _panel3CommandIds"]
  pub unsafe fn _panel3_command_ids(&self) -> [u32; 25] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_PANEL3_COMMAND_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _panel3CommandIds"]
  pub unsafe fn set__panel3_command_ids(&mut self, value: [u32; 25]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_PANEL3_COMMAND_IDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuickPanelModule {
  #[doc = "source-name: _panel3CommandTypes"]
  pub const _PANEL3_COMMAND_TYPES_OFFSET: usize = 456;
  #[doc = "source-name: _panel3CommandTypes"]
  pub unsafe fn _panel3_command_types(
    &self
  ) -> [crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlotType; 25] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_PANEL3_COMMAND_TYPES_OFFSET).cast())
  }
  #[doc = "source-name: _panel3CommandTypes"]
  pub unsafe fn set__panel3_command_types(
    &mut self,
    value: [crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlotType; 25]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_PANEL3_COMMAND_TYPES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuickPanelModule {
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
impl QuickPanelModule {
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
impl QuickPanelModule {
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
impl QuickPanelModule {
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
impl QuickPanelModule {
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
impl QuickPanelModule {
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
impl QuickPanelModule {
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
impl QuickPanelModule {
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
impl QuickPanelModule {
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
impl QuickPanelModule {
  #[doc = "source-name: UserFileEvent.VirtualTable"]
  pub const BASE_USER_FILE_EVENT_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: UserFileEvent.VirtualTable"]  pub unsafe fn base_user_file_event_virtual_table_ptr(&self) -> *const *mut crate::native::client::ui::misc::user_file_manager_members::user_file_event_members::UserFileEventVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuickPanelModule {
  #[doc = "source-name: UserFileEvent._fileName"]
  pub const BASE_USER_FILE_EVENT__FILE_NAME_OFFSET: usize = 48;
  #[doc = "source-name: UserFileEvent._fileName"]
  pub unsafe fn base_user_file_event__file_name_ptr(&self) -> *const [u8; 12] {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT__FILE_NAME_OFFSET)
      .cast()
  }
}
