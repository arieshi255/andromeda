// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct Data16Struct {
  pub __storage: [u8; 54]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data16Struct {
  #[doc = "source-name: AnimationProgress"]
  pub const ANIMATION_PROGRESS_OFFSET: usize = 2;
  #[doc = "source-name: AnimationProgress"]
  pub unsafe fn animation_progress(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ANIMATION_PROGRESS_OFFSET).cast())
  }
  #[doc = "source-name: AnimationProgress"]
  pub unsafe fn set_animation_progress(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ANIMATION_PROGRESS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data16Struct {
  #[doc = "source-name: BannerBg"]
  pub const BANNER_BG_OFFSET: usize = 32;
  #[doc = "source-name: BannerBg"]
  pub unsafe fn banner_bg(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BANNER_BG_OFFSET).cast())
  }
  #[doc = "source-name: BannerBg"]
  pub unsafe fn set_banner_bg(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BANNER_BG_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data16Struct {
  #[doc = "source-name: BannerDecoration"]
  pub const BANNER_DECORATION_OFFSET: usize = 30;
  #[doc = "source-name: BannerDecoration"]
  pub unsafe fn banner_decoration(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BANNER_DECORATION_OFFSET).cast())
  }
  #[doc = "source-name: BannerDecoration"]
  pub unsafe fn set_banner_decoration(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BANNER_DECORATION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data16Struct {
  #[doc = "source-name: BannerFrame"]
  pub const BANNER_FRAME_OFFSET: usize = 34;
  #[doc = "source-name: BannerFrame"]
  pub unsafe fn banner_frame(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BANNER_FRAME_OFFSET).cast())
  }
  #[doc = "source-name: BannerFrame"]
  pub unsafe fn set_banner_frame(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BANNER_FRAME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data16Struct {
  #[doc = "source-name: BannerTimeline"]
  pub const BANNER_TIMELINE_OFFSET: usize = 0;
  #[doc = "source-name: BannerTimeline"]
  pub unsafe fn banner_timeline(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BANNER_TIMELINE_OFFSET).cast())
  }
  #[doc = "source-name: BannerTimeline"]
  pub unsafe fn set_banner_timeline(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BANNER_TIMELINE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data16Struct {
  #[doc = "source-name: BasePlate"]
  pub const BASE_PLATE_OFFSET: usize = 38;
  #[doc = "source-name: BasePlate"]
  pub unsafe fn base_plate(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BASE_PLATE_OFFSET).cast())
  }
  #[doc = "source-name: BasePlate"]
  pub unsafe fn set_base_plate(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BASE_PLATE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data16Struct {
  #[doc = "source-name: CameraPositionX"]
  pub const CAMERA_POSITION_X_OFFSET: usize = 12;
  #[doc = "source-name: CameraPositionX"]
  pub unsafe fn camera_position_x(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAMERA_POSITION_X_OFFSET).cast())
  }
  #[doc = "source-name: CameraPositionX"]
  pub unsafe fn set_camera_position_x(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CAMERA_POSITION_X_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data16Struct {
  #[doc = "source-name: CameraPositionY"]
  pub const CAMERA_POSITION_Y_OFFSET: usize = 14;
  #[doc = "source-name: CameraPositionY"]
  pub unsafe fn camera_position_y(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAMERA_POSITION_Y_OFFSET).cast())
  }
  #[doc = "source-name: CameraPositionY"]
  pub unsafe fn set_camera_position_y(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CAMERA_POSITION_Y_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data16Struct {
  #[doc = "source-name: CameraPositionZ"]
  pub const CAMERA_POSITION_Z_OFFSET: usize = 16;
  #[doc = "source-name: CameraPositionZ"]
  pub unsafe fn camera_position_z(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAMERA_POSITION_Z_OFFSET).cast())
  }
  #[doc = "source-name: CameraPositionZ"]
  pub unsafe fn set_camera_position_z(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CAMERA_POSITION_Z_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data16Struct {
  #[doc = "source-name: CameraTargetX"]
  pub const CAMERA_TARGET_X_OFFSET: usize = 18;
  #[doc = "source-name: CameraTargetX"]
  pub unsafe fn camera_target_x(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAMERA_TARGET_X_OFFSET).cast())
  }
  #[doc = "source-name: CameraTargetX"]
  pub unsafe fn set_camera_target_x(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CAMERA_TARGET_X_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data16Struct {
  #[doc = "source-name: CameraTargetY"]
  pub const CAMERA_TARGET_Y_OFFSET: usize = 20;
  #[doc = "source-name: CameraTargetY"]
  pub unsafe fn camera_target_y(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAMERA_TARGET_Y_OFFSET).cast())
  }
  #[doc = "source-name: CameraTargetY"]
  pub unsafe fn set_camera_target_y(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CAMERA_TARGET_Y_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data16Struct {
  #[doc = "source-name: CameraTargetZ"]
  pub const CAMERA_TARGET_Z_OFFSET: usize = 22;
  #[doc = "source-name: CameraTargetZ"]
  pub unsafe fn camera_target_z(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAMERA_TARGET_Z_OFFSET).cast())
  }
  #[doc = "source-name: CameraTargetZ"]
  pub unsafe fn set_camera_target_z(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CAMERA_TARGET_Z_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data16Struct {
  #[doc = "source-name: DirectionalLightingHorizontalAngle"]
  pub const DIRECTIONAL_LIGHTING_HORIZONTAL_ANGLE_OFFSET: usize = 28;
  #[doc = "source-name: DirectionalLightingHorizontalAngle"]
  pub unsafe fn directional_lighting_horizontal_angle(&self) -> u16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::DIRECTIONAL_LIGHTING_HORIZONTAL_ANGLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: DirectionalLightingHorizontalAngle"]
  pub unsafe fn set_directional_lighting_horizontal_angle(&mut self, value: u16) {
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
impl Data16Struct {
  #[doc = "source-name: DirectionalLightingVerticalAngle"]
  pub const DIRECTIONAL_LIGHTING_VERTICAL_ANGLE_OFFSET: usize = 26;
  #[doc = "source-name: DirectionalLightingVerticalAngle"]
  pub unsafe fn directional_lighting_vertical_angle(&self) -> u16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::DIRECTIONAL_LIGHTING_VERTICAL_ANGLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: DirectionalLightingVerticalAngle"]
  pub unsafe fn set_directional_lighting_vertical_angle(&mut self, value: u16) {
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
impl Data16Struct {
  #[doc = "source-name: EyeDirectionX"]
  pub const EYE_DIRECTION_X_OFFSET: usize = 10;
  #[doc = "source-name: EyeDirectionX"]
  pub unsafe fn eye_direction_x(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EYE_DIRECTION_X_OFFSET).cast())
  }
  #[doc = "source-name: EyeDirectionX"]
  pub unsafe fn set_eye_direction_x(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EYE_DIRECTION_X_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data16Struct {
  #[doc = "source-name: EyeDirectionY"]
  pub const EYE_DIRECTION_Y_OFFSET: usize = 8;
  #[doc = "source-name: EyeDirectionY"]
  pub unsafe fn eye_direction_y(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EYE_DIRECTION_Y_OFFSET).cast())
  }
  #[doc = "source-name: EyeDirectionY"]
  pub unsafe fn set_eye_direction_y(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EYE_DIRECTION_Y_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data16Struct {
  #[doc = "source-name: HeadDirectionX"]
  pub const HEAD_DIRECTION_X_OFFSET: usize = 6;
  #[doc = "source-name: HeadDirectionX"]
  pub unsafe fn head_direction_x(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HEAD_DIRECTION_X_OFFSET).cast())
  }
  #[doc = "source-name: HeadDirectionX"]
  pub unsafe fn set_head_direction_x(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HEAD_DIRECTION_X_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data16Struct {
  #[doc = "source-name: HeadDirectionY"]
  pub const HEAD_DIRECTION_Y_OFFSET: usize = 4;
  #[doc = "source-name: HeadDirectionY"]
  pub unsafe fn head_direction_y(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HEAD_DIRECTION_Y_OFFSET).cast())
  }
  #[doc = "source-name: HeadDirectionY"]
  pub unsafe fn set_head_direction_y(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HEAD_DIRECTION_Y_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data16Struct {
  #[doc = "source-name: ImageRotation"]
  pub const IMAGE_ROTATION_OFFSET: usize = 24;
  #[doc = "source-name: ImageRotation"]
  pub unsafe fn image_rotation(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IMAGE_ROTATION_OFFSET).cast())
  }
  #[doc = "source-name: ImageRotation"]
  pub unsafe fn set_image_rotation(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IMAGE_ROTATION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data16Struct {
  #[doc = "source-name: TitleId"]
  pub const TITLE_ID_OFFSET: usize = 36;
  #[doc = "source-name: TitleId"]
  pub unsafe fn title_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TITLE_ID_OFFSET).cast())
  }
  #[doc = "source-name: TitleId"]
  pub unsafe fn set_title_id(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TITLE_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data16Struct {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [u16; 27] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [u16; 27]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data16Struct {
  #[doc = "source-name: _decorations"]
  pub const _DECORATIONS_OFFSET: usize = 40;
  #[doc = "source-name: _decorations"]
  pub unsafe fn _decorations(&self) -> [u16; 5] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DECORATIONS_OFFSET).cast())
  }
  #[doc = "source-name: _decorations"]
  pub unsafe fn set__decorations(&mut self, value: [u16; 5]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DECORATIONS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data16Struct {
  #[doc = "source-name: _glassesIds"]
  pub const _GLASSES_IDS_OFFSET: usize = 50;
  #[doc = "source-name: _glassesIds"]
  pub unsafe fn _glasses_ids(&self) -> [u16; 2] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_GLASSES_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _glassesIds"]
  pub unsafe fn set__glasses_ids(&mut self, value: [u16; 2]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_GLASSES_IDS_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct Data32Struct {
  pub __storage: [u8; 52]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data32Struct {
  #[doc = "source-name: Timestamp"]
  pub const TIMESTAMP_OFFSET: usize = 0;
  #[doc = "source-name: Timestamp"]
  pub unsafe fn timestamp(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TIMESTAMP_OFFSET).cast())
  }
  #[doc = "source-name: Timestamp"]
  pub unsafe fn set_timestamp(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TIMESTAMP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data32Struct {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [u32; 13] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [u32; 13]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data32Struct {
  #[doc = "source-name: _itemIds"]
  pub const _ITEM_IDS_OFFSET: usize = 4;
  #[doc = "source-name: _itemIds"]
  pub unsafe fn _item_ids(&self) -> [u32; 12] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ITEM_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _itemIds"]
  pub unsafe fn set__item_ids(&mut self, value: [u32; 12]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ITEM_IDS_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct Data8Struct {
  pub __storage: [u8; 82]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data8Struct {
  #[doc = "source-name: AmbientLightingBrightness"]
  pub const AMBIENT_LIGHTING_BRIGHTNESS_OFFSET: usize = 10;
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
impl Data8Struct {
  #[doc = "source-name: AmbientLightingColorBlue"]
  pub const AMBIENT_LIGHTING_COLOR_BLUE_OFFSET: usize = 9;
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
impl Data8Struct {
  #[doc = "source-name: AmbientLightingColorGreen"]
  pub const AMBIENT_LIGHTING_COLOR_GREEN_OFFSET: usize = 8;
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
impl Data8Struct {
  #[doc = "source-name: AmbientLightingColorRed"]
  pub const AMBIENT_LIGHTING_COLOR_RED_OFFSET: usize = 7;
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
impl Data8Struct {
  #[doc = "source-name: BottomBorder"]
  pub const BOTTOM_BORDER_OFFSET: usize = 52;
  #[doc = "source-name: BottomBorder"]
  pub unsafe fn bottom_border(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BOTTOM_BORDER_OFFSET).cast())
  }
  #[doc = "source-name: BottomBorder"]
  pub unsafe fn set_bottom_border(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BOTTOM_BORDER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data8Struct {
  #[doc = "source-name: CameraZoom"]
  pub const CAMERA_ZOOM_OFFSET: usize = 2;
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
impl Data8Struct {
  #[doc = "source-name: ClassJobId"]
  pub const CLASS_JOB_ID_OFFSET: usize = 11;
  #[doc = "source-name: ClassJobId"]
  pub unsafe fn class_job_id(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CLASS_JOB_ID_OFFSET).cast())
  }
  #[doc = "source-name: ClassJobId"]
  pub unsafe fn set_class_job_id(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CLASS_JOB_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data8Struct {
  #[doc = "source-name: CustomizeData"]
  pub const CUSTOMIZE_DATA_OFFSET: usize = 12;
  #[doc = "source-name: CustomizeData"]
  pub unsafe fn customize_data(&self) -> crate::native::client::game::character::CustomizeData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CUSTOMIZE_DATA_OFFSET).cast())
  }
  #[doc = "source-name: CustomizeData"]
  pub unsafe fn set_customize_data(&mut self, value: crate::native::client::game::character::CustomizeData) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CUSTOMIZE_DATA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data8Struct {
  #[doc = "source-name: DirectionalLightingBrightness"]
  pub const DIRECTIONAL_LIGHTING_BRIGHTNESS_OFFSET: usize = 6;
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
impl Data8Struct {
  #[doc = "source-name: DirectionalLightingColorBlue"]
  pub const DIRECTIONAL_LIGHTING_COLOR_BLUE_OFFSET: usize = 5;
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
impl Data8Struct {
  #[doc = "source-name: DirectionalLightingColorGreen"]
  pub const DIRECTIONAL_LIGHTING_COLOR_GREEN_OFFSET: usize = 4;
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
impl Data8Struct {
  #[doc = "source-name: DirectionalLightingColorRed"]
  pub const DIRECTIONAL_LIGHTING_COLOR_RED_OFFSET: usize = 3;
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
impl Data8Struct {
  #[doc = "source-name: Expression"]
  pub const EXPRESSION_OFFSET: usize = 1;
  #[doc = "source-name: Expression"]
  pub unsafe fn expression(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXPRESSION_OFFSET).cast())
  }
  #[doc = "source-name: Expression"]
  pub unsafe fn set_expression(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EXPRESSION_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data8Struct {
  #[doc = "source-name: Flags"]
  pub const FLAGS_OFFSET: usize = 66;
  #[doc = "source-name: Flags"]
  pub unsafe fn flags(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: Flags"]
  pub unsafe fn set_flags(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data8Struct {
  #[doc = "source-name: GearVisibilityFlag"]
  pub const GEAR_VISIBILITY_FLAG_OFFSET: usize = 50;
  #[doc = "source-name: GearVisibilityFlag"]
  pub unsafe fn gear_visibility_flag(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GEAR_VISIBILITY_FLAG_OFFSET).cast())
  }
  #[doc = "source-name: GearVisibilityFlag"]
  pub unsafe fn set_gear_visibility_flag(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::GEAR_VISIBILITY_FLAG_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data8Struct {
  #[doc = "source-name: PreferredClassJobId"]
  pub const PREFERRED_CLASS_JOB_ID_OFFSET: usize = 53;
  #[doc = "source-name: PreferredClassJobId"]
  pub unsafe fn preferred_class_job_id(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PREFERRED_CLASS_JOB_ID_OFFSET).cast())
  }
  #[doc = "source-name: PreferredClassJobId"]
  pub unsafe fn set_preferred_class_job_id(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PREFERRED_CLASS_JOB_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data8Struct {
  #[doc = "source-name: PrivacyFlags"]
  pub const PRIVACY_FLAGS_OFFSET: usize = 68;
  #[doc = "source-name: PrivacyFlags"]
  pub unsafe fn privacy_flags(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PRIVACY_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: PrivacyFlags"]
  pub unsafe fn set_privacy_flags(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PRIVACY_FLAGS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data8Struct {
  #[doc = "source-name: TopBorder"]
  pub const TOP_BORDER_OFFSET: usize = 51;
  #[doc = "source-name: TopBorder"]
  pub unsafe fn top_border(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TOP_BORDER_OFFSET).cast())
  }
  #[doc = "source-name: TopBorder"]
  pub unsafe fn set_top_border(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TOP_BORDER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data8Struct {
  #[doc = "source-name: Unk43"]
  pub const UNK43_OFFSET: usize = 67;
  #[doc = "source-name: Unk43"]
  pub unsafe fn unk43(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK43_OFFSET).cast())
  }
  #[doc = "source-name: Unk43"]
  pub unsafe fn set_unk43(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK43_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data8Struct {
  #[doc = "source-name: Unk51"]
  pub const UNK51_OFFSET: usize = 81;
  #[doc = "source-name: Unk51"]
  pub unsafe fn unk51(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK51_OFFSET).cast())
  }
  #[doc = "source-name: Unk51"]
  pub unsafe fn set_unk51(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK51_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data8Struct {
  #[doc = "source-name: Version"]
  pub const VERSION_OFFSET: usize = 0;
  #[doc = "source-name: Version"]
  pub unsafe fn version(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VERSION_OFFSET).cast())
  }
  #[doc = "source-name: Version"]
  pub unsafe fn set_version(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::VERSION_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data8Struct {
  #[doc = "source-name: _activeHoursWeekdays"]
  pub const _ACTIVE_HOURS_WEEKDAYS_OFFSET: usize = 54;
  #[doc = "source-name: _activeHoursWeekdays"]
  pub unsafe fn _active_hours_weekdays(&self) -> [u8; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ACTIVE_HOURS_WEEKDAYS_OFFSET).cast())
  }
  #[doc = "source-name: _activeHoursWeekdays"]
  pub unsafe fn set__active_hours_weekdays(&mut self, value: [u8; 3]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_ACTIVE_HOURS_WEEKDAYS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data8Struct {
  #[doc = "source-name: _activeHoursWeekends"]
  pub const _ACTIVE_HOURS_WEEKENDS_OFFSET: usize = 57;
  #[doc = "source-name: _activeHoursWeekends"]
  pub unsafe fn _active_hours_weekends(&self) -> [u8; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ACTIVE_HOURS_WEEKENDS_OFFSET).cast())
  }
  #[doc = "source-name: _activeHoursWeekends"]
  pub unsafe fn set__active_hours_weekends(&mut self, value: [u8; 3]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_ACTIVE_HOURS_WEEKENDS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data8Struct {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [u8; 82] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [u8; 82]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data8Struct {
  #[doc = "source-name: _itemStain0Ids"]
  pub const _ITEM_STAIN0_IDS_OFFSET: usize = 38;
  #[doc = "source-name: _itemStain0Ids"]
  pub unsafe fn _item_stain0_ids(&self) -> [u8; 12] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ITEM_STAIN0_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _itemStain0Ids"]
  pub unsafe fn set__item_stain0_ids(&mut self, value: [u8; 12]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_ITEM_STAIN0_IDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data8Struct {
  #[doc = "source-name: _itemStain1Ids"]
  pub const _ITEM_STAIN1_IDS_OFFSET: usize = 69;
  #[doc = "source-name: _itemStain1Ids"]
  pub unsafe fn _item_stain1_ids(&self) -> [u8; 12] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ITEM_STAIN1_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _itemStain1Ids"]
  pub unsafe fn set__item_stain1_ids(&mut self, value: [u8; 12]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_ITEM_STAIN1_IDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Data8Struct {
  #[doc = "source-name: _playStyles"]
  pub const _PLAY_STYLES_OFFSET: usize = 60;
  #[doc = "source-name: _playStyles"]
  pub unsafe fn _play_styles(&self) -> [u8; 6] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_PLAY_STYLES_OFFSET).cast())
  }
  #[doc = "source-name: _playStyles"]
  pub unsafe fn set__play_styles(&mut self, value: [u8; 6]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_PLAY_STYLES_OFFSET).cast(), value);
  }
}
