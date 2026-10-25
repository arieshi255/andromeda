// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GroupPoseModule {
  pub __storage: [u8; 320]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GroupPoseModule {
  #[doc = "source-name: CameraAngle"]
  pub const CAMERA_ANGLE_OFFSET: usize = 84;
  #[doc = "source-name: CameraAngle"]
  pub unsafe fn camera_angle(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAMERA_ANGLE_OFFSET).cast())
  }
  #[doc = "source-name: CameraAngle"]
  pub unsafe fn set_camera_angle(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CAMERA_ANGLE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GroupPoseModule {
  #[doc = "source-name: CameraPosition"]
  pub const CAMERA_POSITION_OFFSET: usize = 120;
  #[doc = "source-name: CameraPosition"]
  pub unsafe fn camera_position(&self) -> crate::native::common::math::Vector4 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAMERA_POSITION_OFFSET).cast())
  }
  #[doc = "source-name: CameraPosition"]
  pub unsafe fn set_camera_position(&mut self, value: crate::native::common::math::Vector4) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CAMERA_POSITION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GroupPoseModule {
  #[doc = "source-name: CameraRotation"]
  pub const CAMERA_ROTATION_OFFSET: usize = 104;
  #[doc = "source-name: CameraRotation"]
  pub unsafe fn camera_rotation(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAMERA_ROTATION_OFFSET).cast())
  }
  #[doc = "source-name: CameraRotation"]
  pub unsafe fn set_camera_rotation(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CAMERA_ROTATION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GroupPoseModule {
  #[doc = "source-name: CharacterLighting"]
  pub const CHARACTER_LIGHTING_OFFSET: usize = 304;
  #[doc = "source-name: CharacterLighting"]
  pub unsafe fn character_lighting(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHARACTER_LIGHTING_OFFSET).cast())
  }
  #[doc = "source-name: CharacterLighting"]
  pub unsafe fn set_character_lighting(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CHARACTER_LIGHTING_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GroupPoseModule {
  #[doc = "source-name: IsCharacterOrientedCamera"]
  pub const IS_CHARACTER_ORIENTED_CAMERA_OFFSET: usize = 136;
  #[doc = "source-name: IsCharacterOrientedCamera"]
  pub unsafe fn is_character_oriented_camera(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::IS_CHARACTER_ORIENTED_CAMERA_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IsCharacterOrientedCamera"]
  pub unsafe fn set_is_character_oriented_camera(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_CHARACTER_ORIENTED_CAMERA_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GroupPoseModule {
  #[doc = "source-name: IsCharacterOrientedLight"]
  pub const IS_CHARACTER_ORIENTED_LIGHT_OFFSET: usize = 296;
  #[doc = "source-name: IsCharacterOrientedLight"]
  pub unsafe fn is_character_oriented_light(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::IS_CHARACTER_ORIENTED_LIGHT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IsCharacterOrientedLight"]
  pub unsafe fn set_is_character_oriented_light(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_CHARACTER_ORIENTED_LIGHT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GroupPoseModule {
  #[doc = "source-name: IsManualBrightnessEnabled"]
  pub const IS_MANUAL_BRIGHTNESS_ENABLED_OFFSET: usize = 297;
  #[doc = "source-name: IsManualBrightnessEnabled"]
  pub unsafe fn is_manual_brightness_enabled(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::IS_MANUAL_BRIGHTNESS_ENABLED_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IsManualBrightnessEnabled"]
  pub unsafe fn set_is_manual_brightness_enabled(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_MANUAL_BRIGHTNESS_ENABLED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GroupPoseModule {
  #[doc = "source-name: ManualBrightness"]
  pub const MANUAL_BRIGHTNESS_OFFSET: usize = 300;
  #[doc = "source-name: ManualBrightness"]
  pub unsafe fn manual_brightness(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MANUAL_BRIGHTNESS_OFFSET).cast())
  }
  #[doc = "source-name: ManualBrightness"]
  pub unsafe fn set_manual_brightness(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MANUAL_BRIGHTNESS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GroupPoseModule {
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
impl GroupPoseModule {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::misc::group_pose_module_members::GroupPoseModuleVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::misc::group_pose_module_members::GroupPoseModuleVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GroupPoseModule {
  #[doc = "source-name: _lights"]
  pub const _LIGHTS_OFFSET: usize = 152;
  #[doc = "source-name: _lights"]
  pub unsafe fn _lights(&self) -> [crate::native::client::ui::misc::group_pose_module_members::Light; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_LIGHTS_OFFSET).cast())
  }
  #[doc = "source-name: _lights"]
  pub unsafe fn set__lights(&mut self, value: [crate::native::client::ui::misc::group_pose_module_members::Light; 3]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_LIGHTS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GroupPoseModule {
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
impl GroupPoseModule {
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
impl GroupPoseModule {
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
impl GroupPoseModule {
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
impl GroupPoseModule {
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
impl GroupPoseModule {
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
impl GroupPoseModule {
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
impl GroupPoseModule {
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
impl GroupPoseModule {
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
impl GroupPoseModule {
  #[doc = "source-name: UserFileEvent.VirtualTable"]
  pub const BASE_USER_FILE_EVENT_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: UserFileEvent.VirtualTable"]  pub unsafe fn base_user_file_event_virtual_table_ptr(&self) -> *const *mut crate::native::client::ui::misc::user_file_manager_members::user_file_event_members::UserFileEventVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GroupPoseModule {
  #[doc = "source-name: UserFileEvent._fileName"]
  pub const BASE_USER_FILE_EVENT__FILE_NAME_OFFSET: usize = 48;
  #[doc = "source-name: UserFileEvent._fileName"]
  pub unsafe fn base_user_file_event__file_name_ptr(&self) -> *const [u8; 12] {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT__FILE_NAME_OFFSET)
      .cast()
  }
}
