// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct BannerGearData {
  #[doc = "source-name: _itemIds"]
  pub _item_ids: [u32; 14],
  #[doc = "source-name: _stain0Ids"]
  pub _stain0_ids: [u8; 14],
  #[doc = "source-name: _stain1Ids"]
  pub _stain1_ids: [u8; 14],
  #[doc = "source-name: _glassesIds"]
  pub _glasses_ids: [u16; 2],
  #[doc = "source-name: Checksum"]
  pub checksum: u32,
  #[doc = "source-name: GearVisibilityFlag"]
  pub gear_visibility_flag: crate::native::client::ui::misc::BannerGearVisibilityFlag,
  #[doc = "source-name: EnabledGearsetIndex"]
  pub enabled_gearset_index: u8,
  #[doc = "source-name: ClassJobId"]
  pub class_job_id: u8,
  pub __tail: [u8; 2]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct BannerGearVisibilityFlag(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BannerGearVisibilityFlag {
  #[doc = "source-name: HeadgearHidden"]
  pub const HEADGEAR_HIDDEN: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BannerGearVisibilityFlag {
  #[doc = "source-name: HideVieraEars"]
  pub const HIDE_VIERA_EARS: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BannerGearVisibilityFlag {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BannerGearVisibilityFlag {
  #[doc = "source-name: VisorClosed"]
  pub const VISOR_CLOSED: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BannerGearVisibilityFlag {
  #[doc = "source-name: WeaponHidden"]
  pub const WEAPON_HIDDEN: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BannerGearVisibilityFlag {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct BannerHelper {
  pub __storage: [u8; 80]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BannerHelper {
  #[doc = "source-name: DefaultBannerPreset"]
  pub const DEFAULT_BANNER_PRESET_OFFSET: usize = 16;
  #[doc = "source-name: DefaultBannerPreset"]
  pub unsafe fn default_banner_preset(&self) -> crate::native::client::ui::misc::DefaultBannerPreset {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEFAULT_BANNER_PRESET_OFFSET).cast())
  }
  #[doc = "source-name: DefaultBannerPreset"]
  pub unsafe fn set_default_banner_preset(&mut self, value: crate::native::client::ui::misc::DefaultBannerPreset) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DEFAULT_BANNER_PRESET_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BannerHelper {
  #[doc = "source-name: HelperInterface"]
  pub const HELPER_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: HelperInterface"]
  pub unsafe fn helper_interface(&self) -> crate::native::client::ui::misc::HelperInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HELPER_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: HelperInterface"]
  pub unsafe fn set_helper_interface(&mut self, value: crate::native::client::ui::misc::HelperInterface) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HELPER_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BannerHelper {
  #[doc = "source-name: IsDefaultPresetLoaded"]
  pub const IS_DEFAULT_PRESET_LOADED_OFFSET: usize = 72;
  #[doc = "source-name: IsDefaultPresetLoaded"]
  pub unsafe fn is_default_preset_loaded(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::IS_DEFAULT_PRESET_LOADED_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IsDefaultPresetLoaded"]
  pub unsafe fn set_is_default_preset_loaded(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_DEFAULT_PRESET_LOADED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BannerHelper {
  #[doc = "source-name: IsEditingBanner"]
  pub const IS_EDITING_BANNER_OFFSET: usize = 74;
  #[doc = "source-name: IsEditingBanner"]
  pub unsafe fn is_editing_banner(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_EDITING_BANNER_OFFSET).cast())
  }
  #[doc = "source-name: IsEditingBanner"]
  pub unsafe fn set_is_editing_banner(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_EDITING_BANNER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BannerHelper {
  #[doc = "source-name: IsEditingCharaCard"]
  pub const IS_EDITING_CHARA_CARD_OFFSET: usize = 75;
  #[doc = "source-name: IsEditingCharaCard"]
  pub unsafe fn is_editing_chara_card(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_EDITING_CHARA_CARD_OFFSET).cast())
  }
  #[doc = "source-name: IsEditingCharaCard"]
  pub unsafe fn set_is_editing_chara_card(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_EDITING_CHARA_CARD_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BannerHelper {
  #[doc = "source-name: IsPortraitClientObjectSetUp"]
  pub const IS_PORTRAIT_CLIENT_OBJECT_SET_UP_OFFSET: usize = 73;
  #[doc = "source-name: IsPortraitClientObjectSetUp"]
  pub unsafe fn is_portrait_client_object_set_up(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::IS_PORTRAIT_CLIENT_OBJECT_SET_UP_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IsPortraitClientObjectSetUp"]
  pub unsafe fn set_is_portrait_client_object_set_up(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_PORTRAIT_CLIENT_OBJECT_SET_UP_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BannerHelper {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::misc::banner_helper_members::BannerHelperVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::misc::banner_helper_members::BannerHelperVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BannerHelper {
  #[doc = "source-name: HelperInterface.UIModule"]
  pub const BASE_HELPER_INTERFACE_UI_MODULE_OFFSET: usize = 8;
  #[doc = "source-name: HelperInterface.UIModule"]
  pub unsafe fn base_helper_interface_ui_module_ptr(&self) -> *const *mut crate::native::client::ui::UIModule {
    (self as *const Self as *const u8)
      .add(Self::BASE_HELPER_INTERFACE_UI_MODULE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BannerHelper {
  #[doc = "source-name: HelperInterface.VirtualTable"]
  pub const BASE_HELPER_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: HelperInterface.VirtualTable"]
  pub unsafe fn base_helper_interface_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::misc::helper_interface_members::HelperInterfaceVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_HELPER_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct CharaCardDataChangeReason(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaCardDataChangeReason {
  #[doc = "source-name: Banner"]
  pub const BANNER: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaCardDataChangeReason {
  #[doc = "source-name: Design"]
  pub const DESIGN: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaCardDataChangeReason {
  #[doc = "source-name: Permissions"]
  pub const PERMISSIONS: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaCardDataChangeReason {
  #[doc = "source-name: Profile"]
  pub const PROFILE: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaCardDataChangeReason {
  #[doc = "source-name: SearchComment"]
  pub const SEARCH_COMMENT: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaCardDataChangeReason {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct DefaultBannerPreset {
  #[doc = "source-name: ExportedPortraitData"]
  pub exported_portrait_data: crate::native::client::ui::misc::ExportedPortraitData,
  #[doc = "source-name: BannerFrame"]
  pub banner_frame: u16,
  #[doc = "source-name: BannerDecoration"]
  pub banner_decoration: u16
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultBannerPreset {
  #[doc = "source-name: ExportedPortraitData.AmbientLightingBrightness"]
  pub const BASE_EXPORTED_PORTRAIT_DATA_AMBIENT_LIGHTING_BRIGHTNESS_OFFSET: usize = 49;
  #[doc = "source-name: ExportedPortraitData.AmbientLightingBrightness"]
  pub unsafe fn base_exported_portrait_data_ambient_lighting_brightness_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXPORTED_PORTRAIT_DATA_AMBIENT_LIGHTING_BRIGHTNESS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultBannerPreset {
  #[doc = "source-name: ExportedPortraitData.AmbientLightingColorBlue"]
  pub const BASE_EXPORTED_PORTRAIT_DATA_AMBIENT_LIGHTING_COLOR_BLUE_OFFSET: usize = 48;
  #[doc = "source-name: ExportedPortraitData.AmbientLightingColorBlue"]
  pub unsafe fn base_exported_portrait_data_ambient_lighting_color_blue_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXPORTED_PORTRAIT_DATA_AMBIENT_LIGHTING_COLOR_BLUE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultBannerPreset {
  #[doc = "source-name: ExportedPortraitData.AmbientLightingColorGreen"]
  pub const BASE_EXPORTED_PORTRAIT_DATA_AMBIENT_LIGHTING_COLOR_GREEN_OFFSET: usize = 47;
  #[doc = "source-name: ExportedPortraitData.AmbientLightingColorGreen"]
  pub unsafe fn base_exported_portrait_data_ambient_lighting_color_green_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXPORTED_PORTRAIT_DATA_AMBIENT_LIGHTING_COLOR_GREEN_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultBannerPreset {
  #[doc = "source-name: ExportedPortraitData.AmbientLightingColorRed"]
  pub const BASE_EXPORTED_PORTRAIT_DATA_AMBIENT_LIGHTING_COLOR_RED_OFFSET: usize = 46;
  #[doc = "source-name: ExportedPortraitData.AmbientLightingColorRed"]
  pub unsafe fn base_exported_portrait_data_ambient_lighting_color_red_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXPORTED_PORTRAIT_DATA_AMBIENT_LIGHTING_COLOR_RED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultBannerPreset {
  #[doc = "source-name: ExportedPortraitData.AnimationProgress"]
  pub const BASE_EXPORTED_PORTRAIT_DATA_ANIMATION_PROGRESS_OFFSET: usize = 24;
  #[doc = "source-name: ExportedPortraitData.AnimationProgress"]
  pub unsafe fn base_exported_portrait_data_animation_progress_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXPORTED_PORTRAIT_DATA_ANIMATION_PROGRESS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultBannerPreset {
  #[doc = "source-name: ExportedPortraitData.BannerBg"]
  pub const BASE_EXPORTED_PORTRAIT_DATA_BANNER_BG_OFFSET: usize = 50;
  #[doc = "source-name: ExportedPortraitData.BannerBg"]
  pub unsafe fn base_exported_portrait_data_banner_bg_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXPORTED_PORTRAIT_DATA_BANNER_BG_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultBannerPreset {
  #[doc = "source-name: ExportedPortraitData.BannerTimeline"]
  pub const BASE_EXPORTED_PORTRAIT_DATA_BANNER_TIMELINE_OFFSET: usize = 20;
  #[doc = "source-name: ExportedPortraitData.BannerTimeline"]
  pub unsafe fn base_exported_portrait_data_banner_timeline_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXPORTED_PORTRAIT_DATA_BANNER_TIMELINE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultBannerPreset {
  #[doc = "source-name: ExportedPortraitData.CameraPosition"]
  pub const BASE_EXPORTED_PORTRAIT_DATA_CAMERA_POSITION_OFFSET: usize = 0;
  #[doc = "source-name: ExportedPortraitData.CameraPosition"]
  pub unsafe fn base_exported_portrait_data_camera_position_ptr(
    &self
  ) -> *const crate::native::common::math::HalfVector4 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXPORTED_PORTRAIT_DATA_CAMERA_POSITION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultBannerPreset {
  #[doc = "source-name: ExportedPortraitData.CameraTarget"]
  pub const BASE_EXPORTED_PORTRAIT_DATA_CAMERA_TARGET_OFFSET: usize = 8;
  #[doc = "source-name: ExportedPortraitData.CameraTarget"]
  pub unsafe fn base_exported_portrait_data_camera_target_ptr(
    &self
  ) -> *const crate::native::common::math::HalfVector4 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXPORTED_PORTRAIT_DATA_CAMERA_TARGET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultBannerPreset {
  #[doc = "source-name: ExportedPortraitData.CameraZoom"]
  pub const BASE_EXPORTED_PORTRAIT_DATA_CAMERA_ZOOM_OFFSET: usize = 18;
  #[doc = "source-name: ExportedPortraitData.CameraZoom"]
  pub unsafe fn base_exported_portrait_data_camera_zoom_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXPORTED_PORTRAIT_DATA_CAMERA_ZOOM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultBannerPreset {
  #[doc = "source-name: ExportedPortraitData.DirectionalLightingBrightness"]
  pub const BASE_EXPORTED_PORTRAIT_DATA_DIRECTIONAL_LIGHTING_BRIGHTNESS_OFFSET: usize = 41;
  #[doc = "source-name: ExportedPortraitData.DirectionalLightingBrightness"]
  pub unsafe fn base_exported_portrait_data_directional_lighting_brightness_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXPORTED_PORTRAIT_DATA_DIRECTIONAL_LIGHTING_BRIGHTNESS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultBannerPreset {
  #[doc = "source-name: ExportedPortraitData.DirectionalLightingColorBlue"]
  pub const BASE_EXPORTED_PORTRAIT_DATA_DIRECTIONAL_LIGHTING_COLOR_BLUE_OFFSET: usize = 40;
  #[doc = "source-name: ExportedPortraitData.DirectionalLightingColorBlue"]
  pub unsafe fn base_exported_portrait_data_directional_lighting_color_blue_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXPORTED_PORTRAIT_DATA_DIRECTIONAL_LIGHTING_COLOR_BLUE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultBannerPreset {
  #[doc = "source-name: ExportedPortraitData.DirectionalLightingColorGreen"]
  pub const BASE_EXPORTED_PORTRAIT_DATA_DIRECTIONAL_LIGHTING_COLOR_GREEN_OFFSET: usize = 39;
  #[doc = "source-name: ExportedPortraitData.DirectionalLightingColorGreen"]
  pub unsafe fn base_exported_portrait_data_directional_lighting_color_green_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXPORTED_PORTRAIT_DATA_DIRECTIONAL_LIGHTING_COLOR_GREEN_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultBannerPreset {
  #[doc = "source-name: ExportedPortraitData.DirectionalLightingColorRed"]
  pub const BASE_EXPORTED_PORTRAIT_DATA_DIRECTIONAL_LIGHTING_COLOR_RED_OFFSET: usize = 38;
  #[doc = "source-name: ExportedPortraitData.DirectionalLightingColorRed"]
  pub unsafe fn base_exported_portrait_data_directional_lighting_color_red_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXPORTED_PORTRAIT_DATA_DIRECTIONAL_LIGHTING_COLOR_RED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultBannerPreset {
  #[doc = "source-name: ExportedPortraitData.DirectionalLightingHorizontalAngle"]
  pub const BASE_EXPORTED_PORTRAIT_DATA_DIRECTIONAL_LIGHTING_HORIZONTAL_ANGLE_OFFSET: usize = 44;
  #[doc = "source-name: ExportedPortraitData.DirectionalLightingHorizontalAngle"]
  pub unsafe fn base_exported_portrait_data_directional_lighting_horizontal_angle_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXPORTED_PORTRAIT_DATA_DIRECTIONAL_LIGHTING_HORIZONTAL_ANGLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultBannerPreset {
  #[doc = "source-name: ExportedPortraitData.DirectionalLightingVerticalAngle"]
  pub const BASE_EXPORTED_PORTRAIT_DATA_DIRECTIONAL_LIGHTING_VERTICAL_ANGLE_OFFSET: usize = 42;
  #[doc = "source-name: ExportedPortraitData.DirectionalLightingVerticalAngle"]
  pub unsafe fn base_exported_portrait_data_directional_lighting_vertical_angle_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXPORTED_PORTRAIT_DATA_DIRECTIONAL_LIGHTING_VERTICAL_ANGLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultBannerPreset {
  #[doc = "source-name: ExportedPortraitData.Expression"]
  pub const BASE_EXPORTED_PORTRAIT_DATA_EXPRESSION_OFFSET: usize = 28;
  #[doc = "source-name: ExportedPortraitData.Expression"]
  pub unsafe fn base_exported_portrait_data_expression_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXPORTED_PORTRAIT_DATA_EXPRESSION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultBannerPreset {
  #[doc = "source-name: ExportedPortraitData.EyeDirection"]
  pub const BASE_EXPORTED_PORTRAIT_DATA_EYE_DIRECTION_OFFSET: usize = 34;
  #[doc = "source-name: ExportedPortraitData.EyeDirection"]
  pub unsafe fn base_exported_portrait_data_eye_direction_ptr(
    &self
  ) -> *const crate::native::common::math::HalfVector2 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXPORTED_PORTRAIT_DATA_EYE_DIRECTION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultBannerPreset {
  #[doc = "source-name: ExportedPortraitData.HeadDirection"]
  pub const BASE_EXPORTED_PORTRAIT_DATA_HEAD_DIRECTION_OFFSET: usize = 30;
  #[doc = "source-name: ExportedPortraitData.HeadDirection"]
  pub unsafe fn base_exported_portrait_data_head_direction_ptr(
    &self
  ) -> *const crate::native::common::math::HalfVector2 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXPORTED_PORTRAIT_DATA_HEAD_DIRECTION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultBannerPreset {
  #[doc = "source-name: ExportedPortraitData.ImageRotation"]
  pub const BASE_EXPORTED_PORTRAIT_DATA_IMAGE_ROTATION_OFFSET: usize = 16;
  #[doc = "source-name: ExportedPortraitData.ImageRotation"]
  pub unsafe fn base_exported_portrait_data_image_rotation_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXPORTED_PORTRAIT_DATA_IMAGE_ROTATION_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct ExportedPortraitData {
  #[doc = "source-name: CameraPosition"]
  pub camera_position: crate::native::common::math::HalfVector4,
  #[doc = "source-name: CameraTarget"]
  pub camera_target: crate::native::common::math::HalfVector4,
  #[doc = "source-name: ImageRotation"]
  pub image_rotation: i16,
  #[doc = "source-name: CameraZoom"]
  pub camera_zoom: u8,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: BannerTimeline"]
  pub banner_timeline: u16,
  pub __pad_1: [u8; 2],
  #[doc = "source-name: AnimationProgress"]
  pub animation_progress: f32,
  #[doc = "source-name: Expression"]
  pub expression: u8,
  pub __pad_2: [u8; 1],
  #[doc = "source-name: HeadDirection"]
  pub head_direction: crate::native::common::math::HalfVector2,
  #[doc = "source-name: EyeDirection"]
  pub eye_direction: crate::native::common::math::HalfVector2,
  #[doc = "source-name: DirectionalLightingColorRed"]
  pub directional_lighting_color_red: u8,
  #[doc = "source-name: DirectionalLightingColorGreen"]
  pub directional_lighting_color_green: u8,
  #[doc = "source-name: DirectionalLightingColorBlue"]
  pub directional_lighting_color_blue: u8,
  #[doc = "source-name: DirectionalLightingBrightness"]
  pub directional_lighting_brightness: u8,
  #[doc = "source-name: DirectionalLightingVerticalAngle"]
  pub directional_lighting_vertical_angle: i16,
  #[doc = "source-name: DirectionalLightingHorizontalAngle"]
  pub directional_lighting_horizontal_angle: i16,
  #[doc = "source-name: AmbientLightingColorRed"]
  pub ambient_lighting_color_red: u8,
  #[doc = "source-name: AmbientLightingColorGreen"]
  pub ambient_lighting_color_green: u8,
  #[doc = "source-name: AmbientLightingColorBlue"]
  pub ambient_lighting_color_blue: u8,
  #[doc = "source-name: AmbientLightingBrightness"]
  pub ambient_lighting_brightness: u8,
  #[doc = "source-name: BannerBg"]
  pub banner_bg: u16
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::BannerHelper {
  /// source-name: BannerData_ApplyBannerModuleEntry
  /// Generated native callable for BannerData_ApplyBannerModuleEntry.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn banner_data__apply_banner_module_entry_2125677035<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    to: *mut crate::native::client::game::ui::BannerData,
    from: *mut crate::native::client::ui::misc::BannerModuleEntry
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_212567703540>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::game::ui::BannerData,
        *mut crate::native::client::ui::misc::BannerModuleEntry
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, to, from) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::BannerHelper {
  /// source-name: BannerGearData_ApplyClassJobIdAndGearVisibilityFromGearset
  /// Generated native callable for BannerGearData_ApplyClassJobIdAndGearVisibilityFromGearset.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn banner_gear_data__apply_class_job_id_and_gear_visibility_from_gearset_d6c6771194<
    P: crate::native::support::NativeProvider
  >(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    banner_gear_data: *mut crate::native::client::ui::misc::BannerGearData
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d6c677119484>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::ui::misc::BannerGearData
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, banner_gear_data) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::BannerHelper {
  /// source-name: BannerGearData_ApplyGearFromGearset
  /// Generated native callable for BannerGearData_ApplyGearFromGearset.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn banner_gear_data__apply_gear_from_gearset_8aff3fb0aa<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    banner_gear_data: *mut crate::native::client::ui::misc::BannerGearData
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_8aff3fb0aa66>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::ui::misc::BannerGearData
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, banner_gear_data) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::BannerHelper {
  /// source-name: BannerGearData_UpdateGearsetChecksum
  /// Generated native callable for BannerGearData_UpdateGearsetChecksum.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn banner_gear_data__update_gearset_checksum_fcad223da6<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    banner_gear_data: *mut crate::native::client::ui::misc::BannerGearData
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_fcad223da6f0>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::ui::misc::BannerGearData
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, banner_gear_data) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::BannerHelper {
  /// source-name: BannerModuleEntry_ApplyBannerData
  /// Generated native callable for BannerModuleEntry_ApplyBannerData.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn banner_module_entry__apply_banner_data_f747f0e99e<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    to: *mut crate::native::client::ui::misc::BannerModuleEntry,
    from: *mut crate::native::client::game::ui::BannerData
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f747f0e99ebf>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::ui::misc::BannerModuleEntry,
        *mut crate::native::client::game::ui::BannerData
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, to, from) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::BannerHelper {
  /// source-name: BannerModuleEntry_ApplyCharaCardData
  /// Generated native callable for BannerModuleEntry_ApplyCharaCardData.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn banner_module_entry__apply_chara_card_data_7c7ae9e26a<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    to: *mut crate::native::client::ui::misc::BannerModuleEntry,
    from: *mut crate::native::client::game::ui::CharaCardData
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7c7ae9e26a13>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::ui::misc::BannerModuleEntry,
        *mut crate::native::client::game::ui::CharaCardData
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, to, from) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::BannerHelper {
  /// source-name: BannerModuleEntry_ApplyDefaultBannerPreset
  /// Generated native callable for BannerModuleEntry_ApplyDefaultBannerPreset.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn banner_module_entry__apply_default_banner_preset_da64df9458<
    P: crate::native::support::NativeProvider
  >(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    to: *mut crate::native::client::ui::misc::BannerModuleEntry,
    from: *mut crate::native::client::ui::misc::DefaultBannerPreset
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_da64df94589e>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::ui::misc::BannerModuleEntry,
        *mut crate::native::client::ui::misc::DefaultBannerPreset
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, to, from) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::BannerHelper {
  /// source-name: BannerModuleEntry_ApplyRaceGenderHeightTribe
  /// Generated native callable for BannerModuleEntry_ApplyRaceGenderHeightTribe.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn banner_module_entry__apply_race_gender_height_tribe_85ddf49f39<
    P: crate::native::support::NativeProvider
  >(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    banner_module_entry: *mut crate::native::client::ui::misc::BannerModuleEntry,
    character: *mut crate::native::client::game::character::Character
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_85ddf49f3944>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::ui::misc::BannerModuleEntry,
        *mut crate::native::client::game::character::Character
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, banner_module_entry, character) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::BannerHelper {
  /// source-name: BannerModuleEntry_IsCharacterDataOutdated
  /// Generated native callable for BannerModuleEntry_IsCharacterDataOutdated.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn banner_module_entry__is_character_data_outdated_0f79162792<
    P: crate::native::support::NativeProvider
  >(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    banner_module_entry: *mut crate::native::client::ui::misc::BannerModuleEntry,
    log_error: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0f79162792ca>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::ui::misc::BannerModuleEntry,
        u8
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, banner_module_entry, log_error) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::BannerHelper {
  /// source-name: BannerModuleEntry_IsCurrentCharaCardBannerOutdated
  /// Generated native callable for BannerModuleEntry_IsCurrentCharaCardBannerOutdated.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn banner_module_entry__is_current_chara_card_banner_outdated_e82661c731<
    P: crate::native::support::NativeProvider
  >(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    banner_module_entry: *mut crate::native::client::ui::misc::BannerModuleEntry,
    log_error: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e82661c73131>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::ui::misc::BannerModuleEntry,
        u8
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, banner_module_entry, log_error) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::BannerHelper {
  /// source-name: CharaCardData_ApplyCharaViewCharacterData
  /// Generated native callable for CharaCardData_ApplyCharaViewCharacterData.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn chara_card_data__apply_chara_view_character_data_5e7ead2097<
    P: crate::native::support::NativeProvider
  >(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    to: *mut crate::native::client::game::ui::CharaCardData,
    from: *mut crate::native::client::ui::misc::CharaViewCharacterData
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_5e7ead2097e4>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::game::ui::CharaCardData,
        *mut crate::native::client::ui::misc::CharaViewCharacterData
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, to, from) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::BannerHelper {
  /// source-name: CharaCardData_ApplyCharaViewCharacterDataAndBannerModuleEntry
  /// Generated native callable for CharaCardData_ApplyCharaViewCharacterDataAndBannerModuleEntry.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn chara_card_data__apply_chara_view_character_data_and_banner_module_entry_33dbf20642<
    P: crate::native::support::NativeProvider
  >(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    to: *mut crate::native::client::game::ui::CharaCardData,
    from1: *mut crate::native::client::ui::misc::CharaViewCharacterData,
    from2: *mut crate::native::client::ui::misc::BannerModuleEntry
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_33dbf2064292>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::game::ui::CharaCardData,
        *mut crate::native::client::ui::misc::CharaViewCharacterData,
        *mut crate::native::client::ui::misc::BannerModuleEntry
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, to, from1, from2) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::BannerHelper {
  /// source-name: CharaViewCharacterData_ApplyCharaCardData
  /// Generated native callable for CharaViewCharacterData_ApplyCharaCardData.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn chara_view_character_data__apply_chara_card_data_506aa5a0a7<
    P: crate::native::support::NativeProvider
  >(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    to: *mut crate::native::client::ui::misc::CharaViewCharacterData,
    from: *mut crate::native::client::game::ui::CharaCardData
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_506aa5a0a758>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::ui::misc::CharaViewCharacterData,
        *mut crate::native::client::game::ui::CharaCardData
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, to, from) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::BannerHelper {
  /// source-name: ExportedPortraitData_ApplyBannerModuleEntry
  /// Generated native callable for ExportedPortraitData_ApplyBannerModuleEntry.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn exported_portrait_data__apply_banner_module_entry_a96b17e7dd<
    P: crate::native::support::NativeProvider
  >(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    to: *mut crate::native::client::ui::misc::ExportedPortraitData,
    from: *mut crate::native::client::ui::misc::BannerModuleEntry
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a96b17e7dde8>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::ui::misc::ExportedPortraitData,
        *mut crate::native::client::ui::misc::BannerModuleEntry
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, to, from) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::BannerHelper {
  /// source-name: HasCharaCardCreated
  /// Generated native callable for HasCharaCardCreated.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn has_chara_card_created_a175801c94<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a175801c9407>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::BannerHelper {
  /// source-name: HasCurrentBannerData
  /// Generated native callable for HasCurrentBannerData.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn has_current_banner_data_cdb03fbe3f<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_cdb03fbe3fa4>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::BannerHelper {
  /// source-name: HasCurrentCharaCard
  /// Generated native callable for HasCurrentCharaCard.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn has_current_chara_card_ed70a233e0<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ed70a233e0bf>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::BannerHelper {
  /// source-name: RequestCurrentBannerData
  /// Generated native callable for RequestCurrentBannerData.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn request_current_banner_data_f77fb3525c<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f77fb3525c66>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::BannerHelper {
  /// source-name: RequestCurrentCharaCard
  /// Generated native callable for RequestCurrentCharaCard.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn request_current_chara_card_440fcc4434<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_440fcc4434b7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::BannerHelper {
  /// source-name: SendBannerData
  /// Generated native callable for SendBannerData.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn send_banner_data_10df0074cd<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    banner_data: *mut crate::native::client::game::ui::BannerData
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_10df0074cd47>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::game::ui::BannerData
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, banner_data) });
    }
  }
}