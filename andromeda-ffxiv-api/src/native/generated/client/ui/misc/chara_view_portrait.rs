// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CharaViewPortrait {
  pub __storage: [u8; 1072]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: AgentEventId"]
  pub const AGENT_EVENT_ID_OFFSET: usize = 1048;
  #[doc = "source-name: AgentEventId"]
  pub unsafe fn agent_event_id(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AGENT_EVENT_ID_OFFSET).cast())
  }
  #[doc = "source-name: AgentEventId"]
  pub unsafe fn set_agent_event_id(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::AGENT_EVENT_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: AgentEventKind"]
  pub const AGENT_EVENT_KIND_OFFSET: usize = 1056;
  #[doc = "source-name: AgentEventKind"]
  pub unsafe fn agent_event_kind(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AGENT_EVENT_KIND_OFFSET).cast())
  }
  #[doc = "source-name: AgentEventKind"]
  pub unsafe fn set_agent_event_kind(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::AGENT_EVENT_KIND_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: AmbientLightingBrightness"]
  pub const AMBIENT_LIGHTING_BRIGHTNESS_OFFSET: usize = 863;
  #[doc = "source-name: AmbientLightingBrightness"]
  pub unsafe fn ambient_lighting_brightness(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::AMBIENT_LIGHTING_BRIGHTNESS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: AmbientLightingBrightness"]
  pub unsafe fn set_ambient_lighting_brightness(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::AMBIENT_LIGHTING_BRIGHTNESS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: AmbientLightingColorBlue"]
  pub const AMBIENT_LIGHTING_COLOR_BLUE_OFFSET: usize = 862;
  #[doc = "source-name: AmbientLightingColorBlue"]
  pub unsafe fn ambient_lighting_color_blue(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::AMBIENT_LIGHTING_COLOR_BLUE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: AmbientLightingColorBlue"]
  pub unsafe fn set_ambient_lighting_color_blue(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::AMBIENT_LIGHTING_COLOR_BLUE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: AmbientLightingColorGreen"]
  pub const AMBIENT_LIGHTING_COLOR_GREEN_OFFSET: usize = 861;
  #[doc = "source-name: AmbientLightingColorGreen"]
  pub unsafe fn ambient_lighting_color_green(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::AMBIENT_LIGHTING_COLOR_GREEN_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: AmbientLightingColorGreen"]
  pub unsafe fn set_ambient_lighting_color_green(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::AMBIENT_LIGHTING_COLOR_GREEN_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: AmbientLightingColorRed"]
  pub const AMBIENT_LIGHTING_COLOR_RED_OFFSET: usize = 860;
  #[doc = "source-name: AmbientLightingColorRed"]
  pub unsafe fn ambient_lighting_color_red(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::AMBIENT_LIGHTING_COLOR_RED_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: AmbientLightingColorRed"]
  pub unsafe fn set_ambient_lighting_color_red(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::AMBIENT_LIGHTING_COLOR_RED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: BackgroundState"]
  pub const BACKGROUND_STATE_OFFSET: usize = 872;
  #[doc = "source-name: BackgroundState"]
  pub unsafe fn background_state(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BACKGROUND_STATE_OFFSET).cast())
  }
  #[doc = "source-name: BackgroundState"]
  pub unsafe fn set_background_state(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BACKGROUND_STATE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: BackgroundTexture"]
  pub const BACKGROUND_TEXTURE_OFFSET: usize = 880;
  #[doc = "source-name: BackgroundTexture"]
  pub unsafe fn background_texture(&self) -> crate::native::component::gui::AtkTexture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BACKGROUND_TEXTURE_OFFSET).cast())
  }
  #[doc = "source-name: BackgroundTexture"]
  pub unsafe fn set_background_texture(&mut self, value: crate::native::component::gui::AtkTexture) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BACKGROUND_TEXTURE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: BannerBg"]
  pub const BANNER_BG_OFFSET: usize = 870;
  #[doc = "source-name: BannerBg"]
  pub unsafe fn banner_bg(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BANNER_BG_OFFSET).cast())
  }
  #[doc = "source-name: BannerBg"]
  pub unsafe fn set_banner_bg(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BANNER_BG_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: CameraDistance"]
  pub const CAMERA_DISTANCE_OFFSET: usize = 840;
  #[doc = "source-name: CameraDistance"]
  pub unsafe fn camera_distance(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAMERA_DISTANCE_OFFSET).cast())
  }
  #[doc = "source-name: CameraDistance"]
  pub unsafe fn set_camera_distance(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CAMERA_DISTANCE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: CameraPitch"]
  pub const CAMERA_PITCH_OFFSET: usize = 836;
  #[doc = "source-name: CameraPitch"]
  pub unsafe fn camera_pitch(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAMERA_PITCH_OFFSET).cast())
  }
  #[doc = "source-name: CameraPitch"]
  pub unsafe fn set_camera_pitch(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CAMERA_PITCH_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: CameraPosition"]
  pub const CAMERA_POSITION_OFFSET: usize = 800;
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
impl CharaViewPortrait {
  #[doc = "source-name: CameraTarget"]
  pub const CAMERA_TARGET_OFFSET: usize = 816;
  #[doc = "source-name: CameraTarget"]
  pub unsafe fn camera_target(&self) -> crate::native::common::math::Vector4 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAMERA_TARGET_OFFSET).cast())
  }
  #[doc = "source-name: CameraTarget"]
  pub unsafe fn set_camera_target(&mut self, value: crate::native::common::math::Vector4) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CAMERA_TARGET_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: CameraYaw"]
  pub const CAMERA_YAW_OFFSET: usize = 832;
  #[doc = "source-name: CameraYaw"]
  pub unsafe fn camera_yaw(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAMERA_YAW_OFFSET).cast())
  }
  #[doc = "source-name: CameraYaw"]
  pub unsafe fn set_camera_yaw(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CAMERA_YAW_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: CameraZoom"]
  pub const CAMERA_ZOOM_OFFSET: usize = 846;
  #[doc = "source-name: CameraZoom"]
  pub unsafe fn camera_zoom(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAMERA_ZOOM_OFFSET).cast())
  }
  #[doc = "source-name: CameraZoom"]
  pub unsafe fn set_camera_zoom(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CAMERA_ZOOM_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: CameraZoomNormalized"]
  pub const CAMERA_ZOOM_NORMALIZED_OFFSET: usize = 848;
  #[doc = "source-name: CameraZoomNormalized"]
  pub unsafe fn camera_zoom_normalized(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAMERA_ZOOM_NORMALIZED_OFFSET).cast())
  }
  #[doc = "source-name: CameraZoomNormalized"]
  pub unsafe fn set_camera_zoom_normalized(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CAMERA_ZOOM_NORMALIZED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: CharaView"]
  pub const CHARA_VIEW_OFFSET: usize = 0;
  #[doc = "source-name: CharaView"]
  pub unsafe fn chara_view(&self) -> crate::native::client::ui::misc::CharaView {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHARA_VIEW_OFFSET).cast())
  }
  #[doc = "source-name: CharaView"]
  pub unsafe fn set_chara_view(&mut self, value: crate::native::client::ui::misc::CharaView) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CHARA_VIEW_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: CharaViewPortraitCharacterDataCopied"]
  pub const CHARA_VIEW_PORTRAIT_CHARACTER_DATA_COPIED_OFFSET: usize = 1029;
  #[doc = "source-name: CharaViewPortraitCharacterDataCopied"]
  pub unsafe fn chara_view_portrait_character_data_copied(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CHARA_VIEW_PORTRAIT_CHARACTER_DATA_COPIED_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CharaViewPortraitCharacterDataCopied"]
  pub unsafe fn set_chara_view_portrait_character_data_copied(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CHARA_VIEW_PORTRAIT_CHARACTER_DATA_COPIED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: CharaViewPortraitCharacterLoaded"]
  pub const CHARA_VIEW_PORTRAIT_CHARACTER_LOADED_OFFSET: usize = 1030;
  #[doc = "source-name: CharaViewPortraitCharacterLoaded"]
  pub unsafe fn chara_view_portrait_character_loaded(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CHARA_VIEW_PORTRAIT_CHARACTER_LOADED_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CharaViewPortraitCharacterLoaded"]
  pub unsafe fn set_chara_view_portrait_character_loaded(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CHARA_VIEW_PORTRAIT_CHARACTER_LOADED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: CharacterVisible"]
  pub const CHARACTER_VISIBLE_OFFSET: usize = 1028;
  #[doc = "source-name: CharacterVisible"]
  pub unsafe fn character_visible(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHARACTER_VISIBLE_OFFSET).cast())
  }
  #[doc = "source-name: CharacterVisible"]
  pub unsafe fn set_character_visible(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CHARACTER_VISIBLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: DirectionalLightingBrightness"]
  pub const DIRECTIONAL_LIGHTING_BRIGHTNESS_OFFSET: usize = 855;
  #[doc = "source-name: DirectionalLightingBrightness"]
  pub unsafe fn directional_lighting_brightness(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::DIRECTIONAL_LIGHTING_BRIGHTNESS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: DirectionalLightingBrightness"]
  pub unsafe fn set_directional_lighting_brightness(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DIRECTIONAL_LIGHTING_BRIGHTNESS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: DirectionalLightingColorBlue"]
  pub const DIRECTIONAL_LIGHTING_COLOR_BLUE_OFFSET: usize = 854;
  #[doc = "source-name: DirectionalLightingColorBlue"]
  pub unsafe fn directional_lighting_color_blue(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::DIRECTIONAL_LIGHTING_COLOR_BLUE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: DirectionalLightingColorBlue"]
  pub unsafe fn set_directional_lighting_color_blue(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DIRECTIONAL_LIGHTING_COLOR_BLUE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: DirectionalLightingColorGreen"]
  pub const DIRECTIONAL_LIGHTING_COLOR_GREEN_OFFSET: usize = 853;
  #[doc = "source-name: DirectionalLightingColorGreen"]
  pub unsafe fn directional_lighting_color_green(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::DIRECTIONAL_LIGHTING_COLOR_GREEN_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: DirectionalLightingColorGreen"]
  pub unsafe fn set_directional_lighting_color_green(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DIRECTIONAL_LIGHTING_COLOR_GREEN_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: DirectionalLightingColorRed"]
  pub const DIRECTIONAL_LIGHTING_COLOR_RED_OFFSET: usize = 852;
  #[doc = "source-name: DirectionalLightingColorRed"]
  pub unsafe fn directional_lighting_color_red(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::DIRECTIONAL_LIGHTING_COLOR_RED_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: DirectionalLightingColorRed"]
  pub unsafe fn set_directional_lighting_color_red(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DIRECTIONAL_LIGHTING_COLOR_RED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: DirectionalLightingHorizontalAngle"]
  pub const DIRECTIONAL_LIGHTING_HORIZONTAL_ANGLE_OFFSET: usize = 858;
  #[doc = "source-name: DirectionalLightingHorizontalAngle"]
  pub unsafe fn directional_lighting_horizontal_angle(&self) -> i16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::DIRECTIONAL_LIGHTING_HORIZONTAL_ANGLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: DirectionalLightingHorizontalAngle"]
  pub unsafe fn set_directional_lighting_horizontal_angle(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DIRECTIONAL_LIGHTING_HORIZONTAL_ANGLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: DirectionalLightingVerticalAngle"]
  pub const DIRECTIONAL_LIGHTING_VERTICAL_ANGLE_OFFSET: usize = 856;
  #[doc = "source-name: DirectionalLightingVerticalAngle"]
  pub unsafe fn directional_lighting_vertical_angle(&self) -> i16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::DIRECTIONAL_LIGHTING_VERTICAL_ANGLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: DirectionalLightingVerticalAngle"]
  pub unsafe fn set_directional_lighting_vertical_angle(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DIRECTIONAL_LIGHTING_VERTICAL_ANGLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: EventAgent"]
  pub const EVENT_AGENT_OFFSET: usize = 1040;
  #[doc = "source-name: EventAgent"]
  pub unsafe fn event_agent(&self) -> *mut crate::native::client::ui::agent::AgentInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVENT_AGENT_OFFSET).cast())
  }
  #[doc = "source-name: EventAgent"]
  pub unsafe fn set_event_agent(&mut self, value: *mut crate::native::client::ui::agent::AgentInterface) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EVENT_AGENT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: ImageRotation"]
  pub const IMAGE_ROTATION_OFFSET: usize = 844;
  #[doc = "source-name: ImageRotation"]
  pub unsafe fn image_rotation(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IMAGE_ROTATION_OFFSET).cast())
  }
  #[doc = "source-name: ImageRotation"]
  pub unsafe fn set_image_rotation(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IMAGE_ROTATION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: IsAnimationPauseStatePending"]
  pub const IS_ANIMATION_PAUSE_STATE_PENDING_OFFSET: usize = 1031;
  #[doc = "source-name: IsAnimationPauseStatePending"]
  pub unsafe fn is_animation_pause_state_pending(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::IS_ANIMATION_PAUSE_STATE_PENDING_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IsAnimationPauseStatePending"]
  pub unsafe fn set_is_animation_pause_state_pending(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_ANIMATION_PAUSE_STATE_PENDING_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: PendingAnimationPauseState"]
  pub const PENDING_ANIMATION_PAUSE_STATE_OFFSET: usize = 1032;
  #[doc = "source-name: PendingAnimationPauseState"]
  pub unsafe fn pending_animation_pause_state(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::PENDING_ANIMATION_PAUSE_STATE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: PendingAnimationPauseState"]
  pub unsafe fn set_pending_animation_pause_state(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PENDING_ANIMATION_PAUSE_STATE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: PortraitCharacterData"]
  pub const PORTRAIT_CHARACTER_DATA_OFFSET: usize = 904;
  #[doc = "source-name: PortraitCharacterData"]
  pub unsafe fn portrait_character_data(&self) -> crate::native::client::ui::misc::CharaViewCharacterData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PORTRAIT_CHARACTER_DATA_OFFSET).cast())
  }
  #[doc = "source-name: PortraitCharacterData"]
  pub unsafe fn set_portrait_character_data(&mut self, value: crate::native::client::ui::misc::CharaViewCharacterData) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PORTRAIT_CHARACTER_DATA_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: PoseClassJob"]
  pub const POSE_CLASS_JOB_OFFSET: usize = 868;
  #[doc = "source-name: PoseClassJob"]
  pub unsafe fn pose_class_job(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::POSE_CLASS_JOB_OFFSET).cast())
  }
  #[doc = "source-name: PoseClassJob"]
  pub unsafe fn set_pose_class_job(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::POSE_CLASS_JOB_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::misc::chara_view_portrait_members::CharaViewPortraitVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::misc::chara_view_portrait_members::CharaViewPortraitVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: CharaView.Agent"]
  pub const BASE_CHARA_VIEW_AGENT_OFFSET: usize = 48;
  #[doc = "source-name: CharaView.Agent"]
  pub unsafe fn base_chara_view_agent_ptr(&self) -> *const *mut crate::native::client::ui::agent::AgentInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_AGENT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: CharaView.AgentCallbackGetCharacter"]
  pub const BASE_CHARA_VIEW_AGENT_CALLBACK_GET_CHARACTER_OFFSET: usize = 64;
  #[doc = "source-name: CharaView.AgentCallbackGetCharacter"]
  pub unsafe fn base_chara_view_agent_callback_get_character_ptr(&self) -> *const isize {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_AGENT_CALLBACK_GET_CHARACTER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: CharaView.AgentCallbackReady"]
  pub const BASE_CHARA_VIEW_AGENT_CALLBACK_READY_OFFSET: usize = 56;
  #[doc = "source-name: CharaView.AgentCallbackReady"]
  pub unsafe fn base_chara_view_agent_callback_ready_ptr(&self) -> *const isize {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_AGENT_CALLBACK_READY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: CharaView.Camera"]
  pub const BASE_CHARA_VIEW_CAMERA_OFFSET: usize = 32;
  #[doc = "source-name: CharaView.Camera"]
  pub unsafe fn base_chara_view_camera_ptr(&self) -> *const *mut crate::native::client::graphics::scene::Camera {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_CAMERA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: CharaView.CameraManager"]
  pub const BASE_CHARA_VIEW_CAMERA_MANAGER_OFFSET: usize = 24;
  #[doc = "source-name: CharaView.CameraManager"]
  pub unsafe fn base_chara_view_camera_manager_ptr(&self) -> *const isize {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_CAMERA_MANAGER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: CharaView.CameraType"]
  pub const BASE_CHARA_VIEW_CAMERA_TYPE_OFFSET: usize = 20;
  #[doc = "source-name: CharaView.CameraType"]
  pub unsafe fn base_chara_view_camera_type_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_CAMERA_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: CharaView.CharacterDataCopied"]
  pub const BASE_CHARA_VIEW_CHARACTER_DATA_COPIED_OFFSET: usize = 777;
  #[doc = "source-name: CharaView.CharacterDataCopied"]
  pub unsafe fn base_chara_view_character_data_copied_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_CHARACTER_DATA_COPIED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: CharaView.CharacterLoaded"]
  pub const BASE_CHARA_VIEW_CHARACTER_LOADED_OFFSET: usize = 778;
  #[doc = "source-name: CharaView.CharacterLoaded"]
  pub unsafe fn base_chara_view_character_loaded_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_CHARACTER_LOADED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: CharaView.ClientObjectId"]
  pub const BASE_CHARA_VIEW_CLIENT_OBJECT_ID_OFFSET: usize = 12;
  #[doc = "source-name: CharaView.ClientObjectId"]
  pub unsafe fn base_chara_view_client_object_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_CLIENT_OBJECT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: CharaView.ClientObjectIndex"]
  pub const BASE_CHARA_VIEW_CLIENT_OBJECT_INDEX_OFFSET: usize = 16;
  #[doc = "source-name: CharaView.ClientObjectIndex"]
  pub unsafe fn base_chara_view_client_object_index_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_CLIENT_OBJECT_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: CharaView.FreeCompanyCrestBitfield"]
  pub const BASE_CHARA_VIEW_FREE_COMPANY_CREST_BITFIELD_OFFSET: usize = 776;
  #[doc = "source-name: CharaView.FreeCompanyCrestBitfield"]
  pub unsafe fn base_chara_view_free_company_crest_bitfield_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_FREE_COMPANY_CREST_BITFIELD_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: CharaView.IsInSanctumOfTheTwelve"]
  pub const BASE_CHARA_VIEW_IS_IN_SANCTUM_OF_THE_TWELVE_OFFSET: usize = 779;
  #[doc = "source-name: CharaView.IsInSanctumOfTheTwelve"]
  pub unsafe fn base_chara_view_is_in_sanctum_of_the_twelve_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_IS_IN_SANCTUM_OF_THE_TWELVE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: CharaView.ModelData"]
  pub const BASE_CHARA_VIEW_MODEL_DATA_OFFSET: usize = 72;
  #[doc = "source-name: CharaView.ModelData"]
  pub unsafe fn base_chara_view_model_data_ptr(&self) -> *const crate::native::client::ui::misc::CharaViewModelData {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_MODEL_DATA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: CharaView.Race"]
  pub const BASE_CHARA_VIEW_RACE_OFFSET: usize = 224;
  #[doc = "source-name: CharaView.Race"]
  pub unsafe fn base_chara_view_race_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_RACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: CharaView.Sex"]
  pub const BASE_CHARA_VIEW_SEX_OFFSET: usize = 228;
  #[doc = "source-name: CharaView.Sex"]
  pub unsafe fn base_chara_view_sex_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_SEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: CharaView.State"]
  pub const BASE_CHARA_VIEW_STATE_OFFSET: usize = 8;
  #[doc = "source-name: CharaView.State"]
  pub unsafe fn base_chara_view_state_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_STATE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: CharaView.UnkE8"]
  pub const BASE_CHARA_VIEW_UNK_E8_OFFSET: usize = 232;
  #[doc = "source-name: CharaView.UnkE8"]
  pub unsafe fn base_chara_view_unk_e8_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_UNK_E8_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: CharaView.VirtualTable"]
  pub const BASE_CHARA_VIEW_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: CharaView.VirtualTable"]
  pub unsafe fn base_chara_view_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::misc::chara_view_members::CharaViewVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: CharaView.ZoomRatio"]
  pub const BASE_CHARA_VIEW_ZOOM_RATIO_OFFSET: usize = 236;
  #[doc = "source-name: CharaView.ZoomRatio"]
  pub unsafe fn base_chara_view_zoom_ratio_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_ZOOM_RATIO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewPortrait {
  #[doc = "source-name: CharaView._items"]
  pub const BASE_CHARA_VIEW__ITEMS_OFFSET: usize = 248;
  #[doc = "source-name: CharaView._items"]
  pub unsafe fn base_chara_view__items_ptr(&self) -> *const [crate::native::client::ui::misc::CharaViewItem; 14] {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW__ITEMS_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// source-name: ApplyCameraPositions
  /// Generated native callable for ApplyCameraPositions.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn apply_camera_positions_681cb2c0dc<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_681cb2c0dcd8>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// source-name: Ctor
  /// Generated native callable for Ctor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn ctor_2d8f01685b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::client::ui::misc::CharaViewPortrait, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2d8f01685bac>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      )
        -> *mut crate::native::client::ui::misc::CharaViewPortrait =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// source-name: ExportPortraitData
  /// Generated native callable for ExportPortraitData.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn export_portrait_data_528411ceb6<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    output: *mut crate::native::client::ui::misc::ExportedPortraitData
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_528411ceb6e4>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::ui::misc::ExportedPortraitData
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, output) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// source-name: GetAnimationTime
  /// Generated native callable for GetAnimationTime.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_animation_time_6b94465615<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<f32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6b944656151b>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> f32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// source-name: ImportPortraitData
  /// Generated native callable for ImportPortraitData.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn import_portrait_data_7db97087a2<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    input: *mut crate::native::client::ui::misc::ExportedPortraitData
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7db97087a210>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::ui::misc::ExportedPortraitData
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, input) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// source-name: IsAnimationPaused
  /// Generated native callable for IsAnimationPaused.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_animation_paused_7c18618963<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7c186189637f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// source-name: ResetCamera
  /// Generated native callable for ResetCamera.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn reset_camera_4721e4da36<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4721e4da364d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// source-name: ResetEyeDirection
  /// Generated native callable for ResetEyeDirection.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn reset_eye_direction_e939b0613d<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e939b0613d12>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// source-name: ResetHeadDirection
  /// Generated native callable for ResetHeadDirection.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn reset_head_direction_ec01e66bf4<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ec01e66bf4a5>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// source-name: SetAmbientLightingBrightness
  /// Generated native callable for SetAmbientLightingBrightness.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_ambient_lighting_brightness_2eb131fee3<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    brightness: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2eb131fee3ed>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, brightness) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// source-name: SetAmbientLightingColor
  /// Generated native callable for SetAmbientLightingColor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_ambient_lighting_color_82013b4585<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    red: u32,
    green: u32,
    blue: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_82013b45851b>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u32, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, red, green, blue) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// source-name: SetBackground
  /// Generated native callable for SetBackground.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_background_abc4c22df1<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    id: u16
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_abc4c22df1e7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u16) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// source-name: SetCameraPosition
  /// Generated native callable for SetCameraPosition.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_camera_position_cfcc2148ed<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    cam: *mut crate::native::common::math::HalfVector4,
    target: *mut crate::native::common::math::HalfVector4
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_cfcc2148ed59>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::common::math::HalfVector4,
        *mut crate::native::common::math::HalfVector4
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, cam, target) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// source-name: SetCameraZoom
  /// Generated native callable for SetCameraZoom.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_camera_zoom_16d81d5c4e<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    zoom: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_16d81d5c4e2c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, zoom) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// source-name: SetDirectionalLightingAngle
  /// Generated native callable for SetDirectionalLightingAngle.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_directional_lighting_angle_2d152d2ff5<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    vertical: i16,
    horizontal: i16
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2d152d2ff5bd>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i16, i16) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, vertical, horizontal) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// source-name: SetDirectionalLightingBrightness
  /// Generated native callable for SetDirectionalLightingBrightness.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_directional_lighting_brightness_dbbebbeb02<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    brightness: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_dbbebbeb02ea>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, brightness) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// source-name: SetDirectionalLightingColor
  /// Generated native callable for SetDirectionalLightingColor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_directional_lighting_color_76fe1d2eca<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    red: u32,
    green: u32,
    blue: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_76fe1d2ecae2>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u32, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, red, green, blue) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// source-name: SetExpression
  /// Generated native callable for SetExpression.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_expression_78489ed2d5<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    id: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_78489ed2d5bf>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// source-name: SetEyeDirection
  /// Generated native callable for SetEyeDirection.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_eye_direction_06bb1051ce<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    a2: f32,
    a3: f32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_06bb1051ceee>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, f32, f32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, a2, a3) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// source-name: SetHeadDirection
  /// Generated native callable for SetHeadDirection.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_head_direction_bdc20e7f11<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    a2: f32,
    a3: f32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_bdc20e7f11a0>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, f32, f32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, a2, a3) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// source-name: SetPose
  /// Generated native callable for SetPose.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_pose_e3d1117d8a<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    id: u16
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e3d1117d8aa3>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u16) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// source-name: SetPoseTimed
  /// Generated native callable for SetPoseTimed.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_pose_timed_56f27d7aad<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    id: u16,
    time: f32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_56f27d7aad5f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u16, f32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, id, time) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// source-name: Setup
  /// Generated native callable for Setup.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn setup_56309b4fc1<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    client_object_id: u32,
    character_data: *mut crate::native::client::ui::misc::CharaViewCharacterData,
    agent: *mut crate::native::client::ui::agent::AgentInterface,
    agent_event_id: i32,
    agent_event_kind: u64
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_56309b4fc155>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32,
        *mut crate::native::client::ui::misc::CharaViewCharacterData,
        *mut crate::native::client::ui::agent::AgentInterface,
        i32,
        u64
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          client_object_id,
          character_data,
          agent,
          agent_event_id,
          agent_event_kind
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// source-name: ToggleAnimationPlayback
  /// Generated native callable for ToggleAnimationPlayback.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn toggle_animation_playback_7551e7fec7<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    paused: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7551e7fec75e>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, paused) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// source-name: ToggleCharacterVisibility
  /// Generated native callable for ToggleCharacterVisibility.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn toggle_character_visibility_ba484f49c8<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    visible: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ba484f49c845>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, visible) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// source-name: ToggleGearVisibility
  /// Generated native callable for ToggleGearVisibility.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn toggle_gear_visibility_b0d7a31534<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    hide_visor: u8,
    hide_weapon: u8,
    close_visor: u8,
    hide_viera_ears: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b0d7a315341c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8, u8, u8, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          hide_visor,
          hide_weapon,
          close_visor,
          hide_viera_ears
        )
      });
    }
  }
}