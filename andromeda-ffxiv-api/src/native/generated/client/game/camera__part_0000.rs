// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AimingCamera {
  pub __storage: [u8; 896]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AimingCamera {
  #[doc = "source-name: CameraBase"]
  pub const CAMERA_BASE_OFFSET: usize = 0;
  #[doc = "source-name: CameraBase"]
  pub unsafe fn camera_base(&self) -> crate::native::client::game::CameraBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAMERA_BASE_OFFSET).cast())
  }
  #[doc = "source-name: CameraBase"]
  pub unsafe fn set_camera_base(&mut self, value: crate::native::client::game::CameraBase) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CAMERA_BASE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AimingCamera {
  #[doc = "source-name: SceneCamera0"]
  pub const SCENE_CAMERA0_OFFSET: usize = 288;
  #[doc = "source-name: SceneCamera0"]
  pub unsafe fn scene_camera0(&self) -> crate::native::client::graphics::scene::Camera {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCENE_CAMERA0_OFFSET).cast())
  }
  #[doc = "source-name: SceneCamera0"]
  pub unsafe fn set_scene_camera0(&mut self, value: crate::native::client::graphics::scene::Camera) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SCENE_CAMERA0_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AimingCamera {
  #[doc = "source-name: SceneCamera1"]
  pub const SCENE_CAMERA1_OFFSET: usize = 544;
  #[doc = "source-name: SceneCamera1"]
  pub unsafe fn scene_camera1(&self) -> crate::native::client::graphics::scene::Camera {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCENE_CAMERA1_OFFSET).cast())
  }
  #[doc = "source-name: SceneCamera1"]
  pub unsafe fn set_scene_camera1(&mut self, value: crate::native::client::graphics::scene::Camera) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SCENE_CAMERA1_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AimingCamera {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::aiming_camera_members::AimingCameraVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::aiming_camera_members::AimingCameraVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AimingCamera {
  #[doc = "source-name: CameraBase.SceneCamera"]
  pub const BASE_CAMERA_BASE_SCENE_CAMERA_OFFSET: usize = 16;
  #[doc = "source-name: CameraBase.SceneCamera"]
  pub unsafe fn base_camera_base_scene_camera_ptr(&self) -> *const crate::native::client::graphics::scene::Camera {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_BASE_SCENE_CAMERA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AimingCamera {
  #[doc = "source-name: CameraBase.Unk110"]
  pub const BASE_CAMERA_BASE_UNK110_OFFSET: usize = 272;
  #[doc = "source-name: CameraBase.Unk110"]
  pub unsafe fn base_camera_base_unk110_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_BASE_UNK110_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AimingCamera {
  #[doc = "source-name: CameraBase.Unk114"]
  pub const BASE_CAMERA_BASE_UNK114_OFFSET: usize = 276;
  #[doc = "source-name: CameraBase.Unk114"]
  pub unsafe fn base_camera_base_unk114_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_BASE_UNK114_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AimingCamera {
  #[doc = "source-name: CameraBase.Unk118"]
  pub const BASE_CAMERA_BASE_UNK118_OFFSET: usize = 280;
  #[doc = "source-name: CameraBase.Unk118"]
  pub unsafe fn base_camera_base_unk118_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_BASE_UNK118_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AimingCamera {
  #[doc = "source-name: CameraBase.Unk11C"]
  pub const BASE_CAMERA_BASE_UNK11C_OFFSET: usize = 284;
  #[doc = "source-name: CameraBase.Unk11C"]
  pub unsafe fn base_camera_base_unk11c_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_BASE_UNK11C_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AimingCamera {
  #[doc = "source-name: CameraBase.VirtualTable"]
  pub const BASE_CAMERA_BASE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: CameraBase.VirtualTable"]
  pub unsafe fn base_camera_base_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::camera_base_members::CameraBaseVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_BASE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Camera {
  pub __storage: [u8; 704]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: CameraBase"]
  pub const CAMERA_BASE_OFFSET: usize = 0;
  #[doc = "source-name: CameraBase"]
  pub unsafe fn camera_base(&self) -> crate::native::client::game::CameraBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAMERA_BASE_OFFSET).cast())
  }
  #[doc = "source-name: CameraBase"]
  pub unsafe fn set_camera_base(&mut self, value: crate::native::client::game::CameraBase) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CAMERA_BASE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: ConfigOption_FirstPersonDefaultDistance"]
  pub const CONFIG_OPTION_FIRST_PERSON_DEFAULT_DISTANCE_OFFSET: usize = 676;
  #[doc = "source-name: ConfigOption_FirstPersonDefaultDistance"]
  pub unsafe fn config_option_first_person_default_distance(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONFIG_OPTION_FIRST_PERSON_DEFAULT_DISTANCE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ConfigOption_FirstPersonDefaultDistance"]
  pub unsafe fn set_config_option_first_person_default_distance(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONFIG_OPTION_FIRST_PERSON_DEFAULT_DISTANCE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: ConfigOption_FirstPersonDefaultYAngle"]
  pub const CONFIG_OPTION_FIRST_PERSON_DEFAULT_Y_ANGLE_OFFSET: usize = 668;
  #[doc = "source-name: ConfigOption_FirstPersonDefaultYAngle"]
  pub unsafe fn config_option_first_person_default_y_angle(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONFIG_OPTION_FIRST_PERSON_DEFAULT_Y_ANGLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ConfigOption_FirstPersonDefaultYAngle"]
  pub unsafe fn set_config_option_first_person_default_y_angle(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONFIG_OPTION_FIRST_PERSON_DEFAULT_Y_ANGLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: ConfigOption_FirstPersonDefaultZoom"]
  pub const CONFIG_OPTION_FIRST_PERSON_DEFAULT_ZOOM_OFFSET: usize = 672;
  #[doc = "source-name: ConfigOption_FirstPersonDefaultZoom"]
  pub unsafe fn config_option_first_person_default_zoom(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONFIG_OPTION_FIRST_PERSON_DEFAULT_ZOOM_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ConfigOption_FirstPersonDefaultZoom"]
  pub unsafe fn set_config_option_first_person_default_zoom(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONFIG_OPTION_FIRST_PERSON_DEFAULT_ZOOM_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: ConfigOption_LockonDefaultDistance"]
  pub const CONFIG_OPTION_LOCKON_DEFAULT_DISTANCE_OFFSET: usize = 688;
  #[doc = "source-name: ConfigOption_LockonDefaultDistance"]
  pub unsafe fn config_option_lockon_default_distance(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONFIG_OPTION_LOCKON_DEFAULT_DISTANCE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ConfigOption_LockonDefaultDistance"]
  pub unsafe fn set_config_option_lockon_default_distance(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONFIG_OPTION_LOCKON_DEFAULT_DISTANCE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: ConfigOption_LockonDefaultYAngle"]
  pub const CONFIG_OPTION_LOCKON_DEFAULT_Y_ANGLE_OFFSET: usize = 680;
  #[doc = "source-name: ConfigOption_LockonDefaultYAngle"]
  pub unsafe fn config_option_lockon_default_y_angle(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONFIG_OPTION_LOCKON_DEFAULT_Y_ANGLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ConfigOption_LockonDefaultYAngle"]
  pub unsafe fn set_config_option_lockon_default_y_angle(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONFIG_OPTION_LOCKON_DEFAULT_Y_ANGLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: ConfigOption_LockonDefaultZoom"]
  pub const CONFIG_OPTION_LOCKON_DEFAULT_ZOOM_OFFSET: usize = 684;
  #[doc = "source-name: ConfigOption_LockonDefaultZoom"]
  pub unsafe fn config_option_lockon_default_zoom(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONFIG_OPTION_LOCKON_DEFAULT_ZOOM_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ConfigOption_LockonDefaultZoom"]
  pub unsafe fn set_config_option_lockon_default_zoom(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONFIG_OPTION_LOCKON_DEFAULT_ZOOM_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: ConfigOption_ThirdPersonDefaultDistance"]
  pub const CONFIG_OPTION_THIRD_PERSON_DEFAULT_DISTANCE_OFFSET: usize = 664;
  #[doc = "source-name: ConfigOption_ThirdPersonDefaultDistance"]
  pub unsafe fn config_option_third_person_default_distance(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONFIG_OPTION_THIRD_PERSON_DEFAULT_DISTANCE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ConfigOption_ThirdPersonDefaultDistance"]
  pub unsafe fn set_config_option_third_person_default_distance(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONFIG_OPTION_THIRD_PERSON_DEFAULT_DISTANCE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: ConfigOption_ThirdPersonDefaultYAngle"]
  pub const CONFIG_OPTION_THIRD_PERSON_DEFAULT_Y_ANGLE_OFFSET: usize = 656;
  #[doc = "source-name: ConfigOption_ThirdPersonDefaultYAngle"]
  pub unsafe fn config_option_third_person_default_y_angle(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONFIG_OPTION_THIRD_PERSON_DEFAULT_Y_ANGLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ConfigOption_ThirdPersonDefaultYAngle"]
  pub unsafe fn set_config_option_third_person_default_y_angle(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONFIG_OPTION_THIRD_PERSON_DEFAULT_Y_ANGLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: ConfigOption_ThirdPersonDefaultZoom"]
  pub const CONFIG_OPTION_THIRD_PERSON_DEFAULT_ZOOM_OFFSET: usize = 660;
  #[doc = "source-name: ConfigOption_ThirdPersonDefaultZoom"]
  pub unsafe fn config_option_third_person_default_zoom(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONFIG_OPTION_THIRD_PERSON_DEFAULT_ZOOM_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ConfigOption_ThirdPersonDefaultZoom"]
  pub unsafe fn set_config_option_third_person_default_zoom(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONFIG_OPTION_THIRD_PERSON_DEFAULT_ZOOM_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: ControlMode"]
  pub const CONTROL_MODE_OFFSET: usize = 388;
  #[doc = "source-name: ControlMode"]
  pub unsafe fn control_mode(&self) -> crate::native::client::game::CameraControlMode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTROL_MODE_OFFSET).cast())
  }
  #[doc = "source-name: ControlMode"]
  pub unsafe fn set_control_mode(&mut self, value: crate::native::client::game::CameraControlMode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CONTROL_MODE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: DirH"]
  pub const DIR_H_OFFSET: usize = 320;
  #[doc = "source-name: DirH"]
  pub unsafe fn dir_h(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DIR_H_OFFSET).cast())
  }
  #[doc = "source-name: DirH"]
  pub unsafe fn set_dir_h(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DIR_H_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: DirV"]
  pub const DIR_V_OFFSET: usize = 324;
  #[doc = "source-name: DirV"]
  pub unsafe fn dir_v(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DIR_V_OFFSET).cast())
  }
  #[doc = "source-name: DirV"]
  pub unsafe fn set_dir_v(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DIR_V_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: DirVMax"]
  pub const DIR_V_MAX_OFFSET: usize = 348;
  #[doc = "source-name: DirVMax"]
  pub unsafe fn dir_v_max(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DIR_V_MAX_OFFSET).cast())
  }
  #[doc = "source-name: DirVMax"]
  pub unsafe fn set_dir_v_max(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DIR_V_MAX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: DirVMin"]
  pub const DIR_V_MIN_OFFSET: usize = 344;
  #[doc = "source-name: DirVMin"]
  pub unsafe fn dir_v_min(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DIR_V_MIN_OFFSET).cast())
  }
  #[doc = "source-name: DirVMin"]
  pub unsafe fn set_dir_v_min(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DIR_V_MIN_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: Distance"]
  pub const DISTANCE_OFFSET: usize = 292;
  #[doc = "source-name: Distance"]
  pub unsafe fn distance(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DISTANCE_OFFSET).cast())
  }
  #[doc = "source-name: Distance"]
  pub unsafe fn set_distance(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DISTANCE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: FoV"]
  pub const FO_V_OFFSET: usize = 304;
  #[doc = "source-name: FoV"]
  pub unsafe fn fo_v(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FO_V_OFFSET).cast())
  }
  #[doc = "source-name: FoV"]
  pub unsafe fn set_fo_v(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FO_V_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: InputDeltaH"]
  pub const INPUT_DELTA_H_OFFSET: usize = 336;
  #[doc = "source-name: InputDeltaH"]
  pub unsafe fn input_delta_h(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INPUT_DELTA_H_OFFSET).cast())
  }
  #[doc = "source-name: InputDeltaH"]
  pub unsafe fn set_input_delta_h(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::INPUT_DELTA_H_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: InputDeltaHAdjusted"]
  pub const INPUT_DELTA_H_ADJUSTED_OFFSET: usize = 328;
  #[doc = "source-name: InputDeltaHAdjusted"]
  pub unsafe fn input_delta_h_adjusted(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INPUT_DELTA_H_ADJUSTED_OFFSET).cast())
  }
  #[doc = "source-name: InputDeltaHAdjusted"]
  pub unsafe fn set_input_delta_h_adjusted(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INPUT_DELTA_H_ADJUSTED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: InputDeltaV"]
  pub const INPUT_DELTA_V_OFFSET: usize = 340;
  #[doc = "source-name: InputDeltaV"]
  pub unsafe fn input_delta_v(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INPUT_DELTA_V_OFFSET).cast())
  }
  #[doc = "source-name: InputDeltaV"]
  pub unsafe fn set_input_delta_v(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::INPUT_DELTA_V_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: InputDeltaVAdjusted"]
  pub const INPUT_DELTA_V_ADJUSTED_OFFSET: usize = 332;
  #[doc = "source-name: InputDeltaVAdjusted"]
  pub unsafe fn input_delta_v_adjusted(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INPUT_DELTA_V_ADJUSTED_OFFSET).cast())
  }
  #[doc = "source-name: InputDeltaVAdjusted"]
  pub unsafe fn set_input_delta_v_adjusted(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INPUT_DELTA_V_ADJUSTED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: InterpDistance"]
  pub const INTERP_DISTANCE_OFFSET: usize = 396;
  #[doc = "source-name: InterpDistance"]
  pub unsafe fn interp_distance(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INTERP_DISTANCE_OFFSET).cast())
  }
  #[doc = "source-name: InterpDistance"]
  pub unsafe fn set_interp_distance(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::INTERP_DISTANCE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: IsEventCameraAutoControl"]
  pub const IS_EVENT_CAMERA_AUTO_CONTROL_OFFSET: usize = 488;
  #[doc = "source-name: IsEventCameraAutoControl"]
  pub unsafe fn is_event_camera_auto_control(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::IS_EVENT_CAMERA_AUTO_CONTROL_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IsEventCameraAutoControl"]
  pub unsafe fn set_is_event_camera_auto_control(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_EVENT_CAMERA_AUTO_CONTROL_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: LastLookAtVector"]
  pub const LAST_LOOK_AT_VECTOR_OFFSET: usize = 464;
  #[doc = "source-name: LastLookAtVector"]
  pub unsafe fn last_look_at_vector(&self) -> crate::native::common::math::Vector3 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LAST_LOOK_AT_VECTOR_OFFSET).cast())
  }
  #[doc = "source-name: LastLookAtVector"]
  pub unsafe fn set_last_look_at_vector(&mut self, value: crate::native::common::math::Vector3) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LAST_LOOK_AT_VECTOR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: LastPosition"]
  pub const LAST_POSITION_OFFSET: usize = 448;
  #[doc = "source-name: LastPosition"]
  pub unsafe fn last_position(&self) -> crate::native::common::math::Vector3 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LAST_POSITION_OFFSET).cast())
  }
  #[doc = "source-name: LastPosition"]
  pub unsafe fn set_last_position(&mut self, value: crate::native::common::math::Vector3) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LAST_POSITION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: MaxDistance"]
  pub const MAX_DISTANCE_OFFSET: usize = 300;
  #[doc = "source-name: MaxDistance"]
  pub unsafe fn max_distance(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_DISTANCE_OFFSET).cast())
  }
  #[doc = "source-name: MaxDistance"]
  pub unsafe fn set_max_distance(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAX_DISTANCE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: MaxFoV"]
  pub const MAX_FO_V_OFFSET: usize = 312;
  #[doc = "source-name: MaxFoV"]
  pub unsafe fn max_fo_v(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_FO_V_OFFSET).cast())
  }
  #[doc = "source-name: MaxFoV"]
  pub unsafe fn set_max_fo_v(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAX_FO_V_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: MinDistance"]
  pub const MIN_DISTANCE_OFFSET: usize = 296;
  #[doc = "source-name: MinDistance"]
  pub unsafe fn min_distance(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MIN_DISTANCE_OFFSET).cast())
  }
  #[doc = "source-name: MinDistance"]
  pub unsafe fn set_min_distance(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MIN_DISTANCE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: MinFoV"]
  pub const MIN_FO_V_OFFSET: usize = 308;
  #[doc = "source-name: MinFoV"]
  pub unsafe fn min_fo_v(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MIN_FO_V_OFFSET).cast())
  }
  #[doc = "source-name: MinFoV"]
  pub unsafe fn set_min_fo_v(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MIN_FO_V_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: SavedDistance"]
  pub const SAVED_DISTANCE_OFFSET: usize = 408;
  #[doc = "source-name: SavedDistance"]
  pub unsafe fn saved_distance(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SAVED_DISTANCE_OFFSET).cast())
  }
  #[doc = "source-name: SavedDistance"]
  pub unsafe fn set_saved_distance(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SAVED_DISTANCE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: SavedModelSkeletonId"]
  pub const SAVED_MODEL_SKELETON_ID_OFFSET: usize = 572;
  #[doc = "source-name: SavedModelSkeletonId"]
  pub unsafe fn saved_model_skeleton_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SAVED_MODEL_SKELETON_ID_OFFSET).cast())
  }
  #[doc = "source-name: SavedModelSkeletonId"]
  pub unsafe fn set_saved_model_skeleton_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SAVED_MODEL_SKELETON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: ShouldResetAngles"]
  pub const SHOULD_RESET_ANGLES_OFFSET: usize = 480;
  #[doc = "source-name: ShouldResetAngles"]
  pub unsafe fn should_reset_angles(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHOULD_RESET_ANGLES_OFFSET).cast())
  }
  #[doc = "source-name: ShouldResetAngles"]
  pub unsafe fn set_should_reset_angles(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SHOULD_RESET_ANGLES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: TiltOffset"]
  pub const TILT_OFFSET_OFFSET: usize = 484;
  #[doc = "source-name: TiltOffset"]
  pub unsafe fn tilt_offset(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TILT_OFFSET_OFFSET).cast())
  }
  #[doc = "source-name: TiltOffset"]
  pub unsafe fn set_tilt_offset(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TILT_OFFSET_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::game::camera_members::CameraVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::camera_members::CameraVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: ZoomMode"]
  pub const ZOOM_MODE_OFFSET: usize = 384;
  #[doc = "source-name: ZoomMode"]
  pub unsafe fn zoom_mode(&self) -> crate::native::client::game::CameraZoomMode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ZOOM_MODE_OFFSET).cast())
  }
  #[doc = "source-name: ZoomMode"]
  pub unsafe fn set_zoom_mode(&mut self, value: crate::native::client::game::CameraZoomMode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ZOOM_MODE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: CameraBase.SceneCamera"]
  pub const BASE_CAMERA_BASE_SCENE_CAMERA_OFFSET: usize = 16;
  #[doc = "source-name: CameraBase.SceneCamera"]
  pub unsafe fn base_camera_base_scene_camera_ptr(&self) -> *const crate::native::client::graphics::scene::Camera {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_BASE_SCENE_CAMERA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: CameraBase.Unk110"]
  pub const BASE_CAMERA_BASE_UNK110_OFFSET: usize = 272;
  #[doc = "source-name: CameraBase.Unk110"]
  pub unsafe fn base_camera_base_unk110_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_BASE_UNK110_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: CameraBase.Unk114"]
  pub const BASE_CAMERA_BASE_UNK114_OFFSET: usize = 276;
  #[doc = "source-name: CameraBase.Unk114"]
  pub unsafe fn base_camera_base_unk114_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_BASE_UNK114_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: CameraBase.Unk118"]
  pub const BASE_CAMERA_BASE_UNK118_OFFSET: usize = 280;
  #[doc = "source-name: CameraBase.Unk118"]
  pub unsafe fn base_camera_base_unk118_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_BASE_UNK118_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: CameraBase.Unk11C"]
  pub const BASE_CAMERA_BASE_UNK11C_OFFSET: usize = 284;
  #[doc = "source-name: CameraBase.Unk11C"]
  pub unsafe fn base_camera_base_unk11c_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_BASE_UNK11C_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: CameraBase.VirtualTable"]
  pub const BASE_CAMERA_BASE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: CameraBase.VirtualTable"]
  pub unsafe fn base_camera_base_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::camera_base_members::CameraBaseVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_BASE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct CameraControlMode(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CameraControlMode {
  #[doc = "source-name: FirstPerson"]
  pub const FIRST_PERSON: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CameraControlMode {
  #[doc = "source-name: FirstPersonUnk"]
  pub const FIRST_PERSON_UNK: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CameraControlMode {
  #[doc = "source-name: LockonFirstPerson"]
  pub const LOCKON_FIRST_PERSON: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CameraControlMode {
  #[doc = "source-name: LockonThirdPerson"]
  pub const LOCKON_THIRD_PERSON: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CameraControlMode {
  #[doc = "source-name: LockonUnk6"]
  pub const LOCKON_UNK6: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CameraControlMode {
  #[doc = "source-name: ThirdPersonFixed"]
  pub const THIRD_PERSON_FIXED: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CameraControlMode {
  #[doc = "source-name: ThirdPersonLegacy"]
  pub const THIRD_PERSON_LEGACY: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CameraControlMode {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct CameraInputSource(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CameraInputSource {
  #[doc = "source-name: Analog"]
  pub const ANALOG: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CameraInputSource {
  #[doc = "source-name: Keyboard"]
  pub const KEYBOARD: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CameraInputSource {
  #[doc = "source-name: MouseDrag"]
  pub const MOUSE_DRAG: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CameraInputSource {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CameraInputSource {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct CameraZoomMode(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CameraZoomMode {
  #[doc = "source-name: FirstPerson"]
  pub const FIRST_PERSON: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CameraZoomMode {
  #[doc = "source-name: ThirdPerson"]
  pub const THIRD_PERSON: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CameraZoomMode {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LobbyCamera {
  pub __storage: [u8; 800]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera"]
  pub const CAMERA_OFFSET: usize = 0;
  #[doc = "source-name: Camera"]
  pub unsafe fn camera(&self) -> crate::native::client::game::Camera {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAMERA_OFFSET).cast())
  }
  #[doc = "source-name: Camera"]
  pub unsafe fn set_camera(&mut self, value: crate::native::client::game::Camera) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CAMERA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: LobbyExcelSheet"]
  pub const LOBBY_EXCEL_SHEET_OFFSET: usize = 776;
  #[doc = "source-name: LobbyExcelSheet"]
  pub unsafe fn lobby_excel_sheet(&self) -> *mut crate::native::common::component::excel::ExcelSheet {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOBBY_EXCEL_SHEET_OFFSET).cast())
  }
  #[doc = "source-name: LobbyExcelSheet"]
  pub unsafe fn set_lobby_excel_sheet(&mut self, value: *mut crate::native::common::component::excel::ExcelSheet) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LOBBY_EXCEL_SHEET_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::lobby_camera_members::LobbyCameraVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::lobby_camera_members::LobbyCameraVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera.CameraBase"]
  pub const BASE_CAMERA_CAMERA_BASE_OFFSET: usize = 0;
  #[doc = "source-name: Camera.CameraBase"]
  pub unsafe fn base_camera_camera_base_ptr(&self) -> *const crate::native::client::game::CameraBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_CAMERA_BASE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera.ConfigOption_FirstPersonDefaultDistance"]
  pub const BASE_CAMERA_CONFIG_OPTION_FIRST_PERSON_DEFAULT_DISTANCE_OFFSET: usize = 676;
  #[doc = "source-name: Camera.ConfigOption_FirstPersonDefaultDistance"]
  pub unsafe fn base_camera_config_option_first_person_default_distance_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_CONFIG_OPTION_FIRST_PERSON_DEFAULT_DISTANCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera.ConfigOption_FirstPersonDefaultYAngle"]
  pub const BASE_CAMERA_CONFIG_OPTION_FIRST_PERSON_DEFAULT_Y_ANGLE_OFFSET: usize = 668;
  #[doc = "source-name: Camera.ConfigOption_FirstPersonDefaultYAngle"]
  pub unsafe fn base_camera_config_option_first_person_default_y_angle_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_CONFIG_OPTION_FIRST_PERSON_DEFAULT_Y_ANGLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera.ConfigOption_FirstPersonDefaultZoom"]
  pub const BASE_CAMERA_CONFIG_OPTION_FIRST_PERSON_DEFAULT_ZOOM_OFFSET: usize = 672;
  #[doc = "source-name: Camera.ConfigOption_FirstPersonDefaultZoom"]
  pub unsafe fn base_camera_config_option_first_person_default_zoom_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_CONFIG_OPTION_FIRST_PERSON_DEFAULT_ZOOM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera.ConfigOption_LockonDefaultDistance"]
  pub const BASE_CAMERA_CONFIG_OPTION_LOCKON_DEFAULT_DISTANCE_OFFSET: usize = 688;
  #[doc = "source-name: Camera.ConfigOption_LockonDefaultDistance"]
  pub unsafe fn base_camera_config_option_lockon_default_distance_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_CONFIG_OPTION_LOCKON_DEFAULT_DISTANCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera.ConfigOption_LockonDefaultYAngle"]
  pub const BASE_CAMERA_CONFIG_OPTION_LOCKON_DEFAULT_Y_ANGLE_OFFSET: usize = 680;
  #[doc = "source-name: Camera.ConfigOption_LockonDefaultYAngle"]
  pub unsafe fn base_camera_config_option_lockon_default_y_angle_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_CONFIG_OPTION_LOCKON_DEFAULT_Y_ANGLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera.ConfigOption_LockonDefaultZoom"]
  pub const BASE_CAMERA_CONFIG_OPTION_LOCKON_DEFAULT_ZOOM_OFFSET: usize = 684;
  #[doc = "source-name: Camera.ConfigOption_LockonDefaultZoom"]
  pub unsafe fn base_camera_config_option_lockon_default_zoom_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_CONFIG_OPTION_LOCKON_DEFAULT_ZOOM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera.ConfigOption_ThirdPersonDefaultDistance"]
  pub const BASE_CAMERA_CONFIG_OPTION_THIRD_PERSON_DEFAULT_DISTANCE_OFFSET: usize = 664;
  #[doc = "source-name: Camera.ConfigOption_ThirdPersonDefaultDistance"]
  pub unsafe fn base_camera_config_option_third_person_default_distance_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_CONFIG_OPTION_THIRD_PERSON_DEFAULT_DISTANCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera.ConfigOption_ThirdPersonDefaultYAngle"]
  pub const BASE_CAMERA_CONFIG_OPTION_THIRD_PERSON_DEFAULT_Y_ANGLE_OFFSET: usize = 656;
  #[doc = "source-name: Camera.ConfigOption_ThirdPersonDefaultYAngle"]
  pub unsafe fn base_camera_config_option_third_person_default_y_angle_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_CONFIG_OPTION_THIRD_PERSON_DEFAULT_Y_ANGLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera.ConfigOption_ThirdPersonDefaultZoom"]
  pub const BASE_CAMERA_CONFIG_OPTION_THIRD_PERSON_DEFAULT_ZOOM_OFFSET: usize = 660;
  #[doc = "source-name: Camera.ConfigOption_ThirdPersonDefaultZoom"]
  pub unsafe fn base_camera_config_option_third_person_default_zoom_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_CONFIG_OPTION_THIRD_PERSON_DEFAULT_ZOOM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera.ControlMode"]
  pub const BASE_CAMERA_CONTROL_MODE_OFFSET: usize = 388;
  #[doc = "source-name: Camera.ControlMode"]
  pub unsafe fn base_camera_control_mode_ptr(&self) -> *const crate::native::client::game::CameraControlMode {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_CONTROL_MODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera.DirH"]
  pub const BASE_CAMERA_DIR_H_OFFSET: usize = 320;
  #[doc = "source-name: Camera.DirH"]
  pub unsafe fn base_camera_dir_h_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_DIR_H_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera.DirV"]
  pub const BASE_CAMERA_DIR_V_OFFSET: usize = 324;
  #[doc = "source-name: Camera.DirV"]
  pub unsafe fn base_camera_dir_v_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_DIR_V_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera.DirVMax"]
  pub const BASE_CAMERA_DIR_V_MAX_OFFSET: usize = 348;
  #[doc = "source-name: Camera.DirVMax"]
  pub unsafe fn base_camera_dir_v_max_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_DIR_V_MAX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera.DirVMin"]
  pub const BASE_CAMERA_DIR_V_MIN_OFFSET: usize = 344;
  #[doc = "source-name: Camera.DirVMin"]
  pub unsafe fn base_camera_dir_v_min_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_DIR_V_MIN_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera.Distance"]
  pub const BASE_CAMERA_DISTANCE_OFFSET: usize = 292;
  #[doc = "source-name: Camera.Distance"]
  pub unsafe fn base_camera_distance_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_DISTANCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera.FoV"]
  pub const BASE_CAMERA_FO_V_OFFSET: usize = 304;
  #[doc = "source-name: Camera.FoV"]
  pub unsafe fn base_camera_fo_v_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_FO_V_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera.InputDeltaH"]
  pub const BASE_CAMERA_INPUT_DELTA_H_OFFSET: usize = 336;
  #[doc = "source-name: Camera.InputDeltaH"]
  pub unsafe fn base_camera_input_delta_h_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_INPUT_DELTA_H_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera.InputDeltaHAdjusted"]
  pub const BASE_CAMERA_INPUT_DELTA_H_ADJUSTED_OFFSET: usize = 328;
  #[doc = "source-name: Camera.InputDeltaHAdjusted"]
  pub unsafe fn base_camera_input_delta_h_adjusted_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_INPUT_DELTA_H_ADJUSTED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera.InputDeltaV"]
  pub const BASE_CAMERA_INPUT_DELTA_V_OFFSET: usize = 340;
  #[doc = "source-name: Camera.InputDeltaV"]
  pub unsafe fn base_camera_input_delta_v_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_INPUT_DELTA_V_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera.InputDeltaVAdjusted"]
  pub const BASE_CAMERA_INPUT_DELTA_V_ADJUSTED_OFFSET: usize = 332;
  #[doc = "source-name: Camera.InputDeltaVAdjusted"]
  pub unsafe fn base_camera_input_delta_v_adjusted_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_INPUT_DELTA_V_ADJUSTED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera.InterpDistance"]
  pub const BASE_CAMERA_INTERP_DISTANCE_OFFSET: usize = 396;
  #[doc = "source-name: Camera.InterpDistance"]
  pub unsafe fn base_camera_interp_distance_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_INTERP_DISTANCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera.IsEventCameraAutoControl"]
  pub const BASE_CAMERA_IS_EVENT_CAMERA_AUTO_CONTROL_OFFSET: usize = 488;
  #[doc = "source-name: Camera.IsEventCameraAutoControl"]
  pub unsafe fn base_camera_is_event_camera_auto_control_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_IS_EVENT_CAMERA_AUTO_CONTROL_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera.LastLookAtVector"]
  pub const BASE_CAMERA_LAST_LOOK_AT_VECTOR_OFFSET: usize = 464;
  #[doc = "source-name: Camera.LastLookAtVector"]
  pub unsafe fn base_camera_last_look_at_vector_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_LAST_LOOK_AT_VECTOR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera.LastPosition"]
  pub const BASE_CAMERA_LAST_POSITION_OFFSET: usize = 448;
  #[doc = "source-name: Camera.LastPosition"]
  pub unsafe fn base_camera_last_position_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_LAST_POSITION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera.MaxDistance"]
  pub const BASE_CAMERA_MAX_DISTANCE_OFFSET: usize = 300;
  #[doc = "source-name: Camera.MaxDistance"]
  pub unsafe fn base_camera_max_distance_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_MAX_DISTANCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera.MaxFoV"]
  pub const BASE_CAMERA_MAX_FO_V_OFFSET: usize = 312;
  #[doc = "source-name: Camera.MaxFoV"]
  pub unsafe fn base_camera_max_fo_v_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_MAX_FO_V_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera.MinDistance"]
  pub const BASE_CAMERA_MIN_DISTANCE_OFFSET: usize = 296;
  #[doc = "source-name: Camera.MinDistance"]
  pub unsafe fn base_camera_min_distance_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_MIN_DISTANCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera.MinFoV"]
  pub const BASE_CAMERA_MIN_FO_V_OFFSET: usize = 308;
  #[doc = "source-name: Camera.MinFoV"]
  pub unsafe fn base_camera_min_fo_v_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_MIN_FO_V_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera.SavedDistance"]
  pub const BASE_CAMERA_SAVED_DISTANCE_OFFSET: usize = 408;
  #[doc = "source-name: Camera.SavedDistance"]
  pub unsafe fn base_camera_saved_distance_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_SAVED_DISTANCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera.SavedModelSkeletonId"]
  pub const BASE_CAMERA_SAVED_MODEL_SKELETON_ID_OFFSET: usize = 572;
  #[doc = "source-name: Camera.SavedModelSkeletonId"]
  pub unsafe fn base_camera_saved_model_skeleton_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_SAVED_MODEL_SKELETON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera.SceneCamera"]
  pub const BASE_CAMERA_SCENE_CAMERA_OFFSET: usize = 16;
  #[doc = "source-name: Camera.SceneCamera"]
  pub unsafe fn base_camera_scene_camera_ptr(&self) -> *const crate::native::client::graphics::scene::Camera {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_SCENE_CAMERA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera.ShouldResetAngles"]
  pub const BASE_CAMERA_SHOULD_RESET_ANGLES_OFFSET: usize = 480;
  #[doc = "source-name: Camera.ShouldResetAngles"]
  pub unsafe fn base_camera_should_reset_angles_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_SHOULD_RESET_ANGLES_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera.TiltOffset"]
  pub const BASE_CAMERA_TILT_OFFSET_OFFSET: usize = 484;
  #[doc = "source-name: Camera.TiltOffset"]
  pub unsafe fn base_camera_tilt_offset_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_TILT_OFFSET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera.VirtualTable"]
  pub const BASE_CAMERA_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: Camera.VirtualTable"]
  pub unsafe fn base_camera_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::camera_members::CameraVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyCamera {
  #[doc = "source-name: Camera.ZoomMode"]
  pub const BASE_CAMERA_ZOOM_MODE_OFFSET: usize = 384;
  #[doc = "source-name: Camera.ZoomMode"]
  pub unsafe fn base_camera_zoom_mode_ptr(&self) -> *const crate::native::client::game::CameraZoomMode {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_ZOOM_MODE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LowCutCamera {
  pub __storage: [u8; 864]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LowCutCamera {
  #[doc = "source-name: CameraBase"]
  pub const CAMERA_BASE_OFFSET: usize = 0;
  #[doc = "source-name: CameraBase"]
  pub unsafe fn camera_base(&self) -> crate::native::client::game::CameraBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAMERA_BASE_OFFSET).cast())
  }
  #[doc = "source-name: CameraBase"]
  pub unsafe fn set_camera_base(&mut self, value: crate::native::client::game::CameraBase) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CAMERA_BASE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LowCutCamera {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::low_cut_camera_members::LowCutCameraVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::low_cut_camera_members::LowCutCameraVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LowCutCamera {
  #[doc = "source-name: CameraBase.SceneCamera"]
  pub const BASE_CAMERA_BASE_SCENE_CAMERA_OFFSET: usize = 16;
  #[doc = "source-name: CameraBase.SceneCamera"]
  pub unsafe fn base_camera_base_scene_camera_ptr(&self) -> *const crate::native::client::graphics::scene::Camera {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_BASE_SCENE_CAMERA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LowCutCamera {
  #[doc = "source-name: CameraBase.Unk110"]
  pub const BASE_CAMERA_BASE_UNK110_OFFSET: usize = 272;
  #[doc = "source-name: CameraBase.Unk110"]
  pub unsafe fn base_camera_base_unk110_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_BASE_UNK110_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LowCutCamera {
  #[doc = "source-name: CameraBase.Unk114"]
  pub const BASE_CAMERA_BASE_UNK114_OFFSET: usize = 276;
  #[doc = "source-name: CameraBase.Unk114"]
  pub unsafe fn base_camera_base_unk114_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_BASE_UNK114_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LowCutCamera {
  #[doc = "source-name: CameraBase.Unk118"]
  pub const BASE_CAMERA_BASE_UNK118_OFFSET: usize = 280;
  #[doc = "source-name: CameraBase.Unk118"]
  pub unsafe fn base_camera_base_unk118_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_BASE_UNK118_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LowCutCamera {
  #[doc = "source-name: CameraBase.Unk11C"]
  pub const BASE_CAMERA_BASE_UNK11C_OFFSET: usize = 284;
  #[doc = "source-name: CameraBase.Unk11C"]
  pub unsafe fn base_camera_base_unk11c_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_BASE_UNK11C_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LowCutCamera {
  #[doc = "source-name: CameraBase.VirtualTable"]
  pub const BASE_CAMERA_BASE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: CameraBase.VirtualTable"]
  pub unsafe fn base_camera_base_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::camera_base_members::CameraBaseVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_BASE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SpectatorCamera {
  pub __storage: [u8; 784]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpectatorCamera {
  #[doc = "source-name: Camera"]
  pub const CAMERA_OFFSET: usize = 0;
  #[doc = "source-name: Camera"]
  pub unsafe fn camera(&self) -> crate::native::client::game::Camera {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAMERA_OFFSET).cast())
  }
  #[doc = "source-name: Camera"]
  pub unsafe fn set_camera(&mut self, value: crate::native::client::game::Camera) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CAMERA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpectatorCamera {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::spectator_camera_members::SpectatorCameraVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::spectator_camera_members::SpectatorCameraVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpectatorCamera {
  #[doc = "source-name: Camera.CameraBase"]
  pub const BASE_CAMERA_CAMERA_BASE_OFFSET: usize = 0;
  #[doc = "source-name: Camera.CameraBase"]
  pub unsafe fn base_camera_camera_base_ptr(&self) -> *const crate::native::client::game::CameraBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_CAMERA_BASE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpectatorCamera {
  #[doc = "source-name: Camera.ConfigOption_FirstPersonDefaultDistance"]
  pub const BASE_CAMERA_CONFIG_OPTION_FIRST_PERSON_DEFAULT_DISTANCE_OFFSET: usize = 676;
  #[doc = "source-name: Camera.ConfigOption_FirstPersonDefaultDistance"]
  pub unsafe fn base_camera_config_option_first_person_default_distance_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_CONFIG_OPTION_FIRST_PERSON_DEFAULT_DISTANCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpectatorCamera {
  #[doc = "source-name: Camera.ConfigOption_FirstPersonDefaultYAngle"]
  pub const BASE_CAMERA_CONFIG_OPTION_FIRST_PERSON_DEFAULT_Y_ANGLE_OFFSET: usize = 668;
  #[doc = "source-name: Camera.ConfigOption_FirstPersonDefaultYAngle"]
  pub unsafe fn base_camera_config_option_first_person_default_y_angle_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_CONFIG_OPTION_FIRST_PERSON_DEFAULT_Y_ANGLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpectatorCamera {
  #[doc = "source-name: Camera.ConfigOption_FirstPersonDefaultZoom"]
  pub const BASE_CAMERA_CONFIG_OPTION_FIRST_PERSON_DEFAULT_ZOOM_OFFSET: usize = 672;
  #[doc = "source-name: Camera.ConfigOption_FirstPersonDefaultZoom"]
  pub unsafe fn base_camera_config_option_first_person_default_zoom_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_CONFIG_OPTION_FIRST_PERSON_DEFAULT_ZOOM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpectatorCamera {
  #[doc = "source-name: Camera.ConfigOption_LockonDefaultDistance"]
  pub const BASE_CAMERA_CONFIG_OPTION_LOCKON_DEFAULT_DISTANCE_OFFSET: usize = 688;
  #[doc = "source-name: Camera.ConfigOption_LockonDefaultDistance"]
  pub unsafe fn base_camera_config_option_lockon_default_distance_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_CONFIG_OPTION_LOCKON_DEFAULT_DISTANCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpectatorCamera {
  #[doc = "source-name: Camera.ConfigOption_LockonDefaultYAngle"]
  pub const BASE_CAMERA_CONFIG_OPTION_LOCKON_DEFAULT_Y_ANGLE_OFFSET: usize = 680;
  #[doc = "source-name: Camera.ConfigOption_LockonDefaultYAngle"]
  pub unsafe fn base_camera_config_option_lockon_default_y_angle_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_CONFIG_OPTION_LOCKON_DEFAULT_Y_ANGLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpectatorCamera {
  #[doc = "source-name: Camera.ConfigOption_LockonDefaultZoom"]
  pub const BASE_CAMERA_CONFIG_OPTION_LOCKON_DEFAULT_ZOOM_OFFSET: usize = 684;
  #[doc = "source-name: Camera.ConfigOption_LockonDefaultZoom"]
  pub unsafe fn base_camera_config_option_lockon_default_zoom_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_CONFIG_OPTION_LOCKON_DEFAULT_ZOOM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpectatorCamera {
  #[doc = "source-name: Camera.ConfigOption_ThirdPersonDefaultDistance"]
  pub const BASE_CAMERA_CONFIG_OPTION_THIRD_PERSON_DEFAULT_DISTANCE_OFFSET: usize = 664;
  #[doc = "source-name: Camera.ConfigOption_ThirdPersonDefaultDistance"]
  pub unsafe fn base_camera_config_option_third_person_default_distance_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_CONFIG_OPTION_THIRD_PERSON_DEFAULT_DISTANCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpectatorCamera {
  #[doc = "source-name: Camera.ConfigOption_ThirdPersonDefaultYAngle"]
  pub const BASE_CAMERA_CONFIG_OPTION_THIRD_PERSON_DEFAULT_Y_ANGLE_OFFSET: usize = 656;
  #[doc = "source-name: Camera.ConfigOption_ThirdPersonDefaultYAngle"]
  pub unsafe fn base_camera_config_option_third_person_default_y_angle_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_CONFIG_OPTION_THIRD_PERSON_DEFAULT_Y_ANGLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpectatorCamera {
  #[doc = "source-name: Camera.ConfigOption_ThirdPersonDefaultZoom"]
  pub const BASE_CAMERA_CONFIG_OPTION_THIRD_PERSON_DEFAULT_ZOOM_OFFSET: usize = 660;
  #[doc = "source-name: Camera.ConfigOption_ThirdPersonDefaultZoom"]
  pub unsafe fn base_camera_config_option_third_person_default_zoom_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_CONFIG_OPTION_THIRD_PERSON_DEFAULT_ZOOM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpectatorCamera {
  #[doc = "source-name: Camera.ControlMode"]
  pub const BASE_CAMERA_CONTROL_MODE_OFFSET: usize = 388;
  #[doc = "source-name: Camera.ControlMode"]
  pub unsafe fn base_camera_control_mode_ptr(&self) -> *const crate::native::client::game::CameraControlMode {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_CONTROL_MODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpectatorCamera {
  #[doc = "source-name: Camera.DirH"]
  pub const BASE_CAMERA_DIR_H_OFFSET: usize = 320;
  #[doc = "source-name: Camera.DirH"]
  pub unsafe fn base_camera_dir_h_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_DIR_H_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpectatorCamera {
  #[doc = "source-name: Camera.DirV"]
  pub const BASE_CAMERA_DIR_V_OFFSET: usize = 324;
  #[doc = "source-name: Camera.DirV"]
  pub unsafe fn base_camera_dir_v_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_DIR_V_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpectatorCamera {
  #[doc = "source-name: Camera.DirVMax"]
  pub const BASE_CAMERA_DIR_V_MAX_OFFSET: usize = 348;
  #[doc = "source-name: Camera.DirVMax"]
  pub unsafe fn base_camera_dir_v_max_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_DIR_V_MAX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpectatorCamera {
  #[doc = "source-name: Camera.DirVMin"]
  pub const BASE_CAMERA_DIR_V_MIN_OFFSET: usize = 344;
  #[doc = "source-name: Camera.DirVMin"]
  pub unsafe fn base_camera_dir_v_min_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_DIR_V_MIN_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpectatorCamera {
  #[doc = "source-name: Camera.Distance"]
  pub const BASE_CAMERA_DISTANCE_OFFSET: usize = 292;
  #[doc = "source-name: Camera.Distance"]
  pub unsafe fn base_camera_distance_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_DISTANCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpectatorCamera {
  #[doc = "source-name: Camera.FoV"]
  pub const BASE_CAMERA_FO_V_OFFSET: usize = 304;
  #[doc = "source-name: Camera.FoV"]
  pub unsafe fn base_camera_fo_v_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_FO_V_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpectatorCamera {
  #[doc = "source-name: Camera.InputDeltaH"]
  pub const BASE_CAMERA_INPUT_DELTA_H_OFFSET: usize = 336;
  #[doc = "source-name: Camera.InputDeltaH"]
  pub unsafe fn base_camera_input_delta_h_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_INPUT_DELTA_H_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpectatorCamera {
  #[doc = "source-name: Camera.InputDeltaHAdjusted"]
  pub const BASE_CAMERA_INPUT_DELTA_H_ADJUSTED_OFFSET: usize = 328;
  #[doc = "source-name: Camera.InputDeltaHAdjusted"]
  pub unsafe fn base_camera_input_delta_h_adjusted_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_INPUT_DELTA_H_ADJUSTED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpectatorCamera {
  #[doc = "source-name: Camera.InputDeltaV"]
  pub const BASE_CAMERA_INPUT_DELTA_V_OFFSET: usize = 340;
  #[doc = "source-name: Camera.InputDeltaV"]
  pub unsafe fn base_camera_input_delta_v_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_INPUT_DELTA_V_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpectatorCamera {
  #[doc = "source-name: Camera.InputDeltaVAdjusted"]
  pub const BASE_CAMERA_INPUT_DELTA_V_ADJUSTED_OFFSET: usize = 332;
  #[doc = "source-name: Camera.InputDeltaVAdjusted"]
  pub unsafe fn base_camera_input_delta_v_adjusted_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_INPUT_DELTA_V_ADJUSTED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpectatorCamera {
  #[doc = "source-name: Camera.InterpDistance"]
  pub const BASE_CAMERA_INTERP_DISTANCE_OFFSET: usize = 396;
  #[doc = "source-name: Camera.InterpDistance"]
  pub unsafe fn base_camera_interp_distance_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_INTERP_DISTANCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpectatorCamera {
  #[doc = "source-name: Camera.IsEventCameraAutoControl"]
  pub const BASE_CAMERA_IS_EVENT_CAMERA_AUTO_CONTROL_OFFSET: usize = 488;
  #[doc = "source-name: Camera.IsEventCameraAutoControl"]
  pub unsafe fn base_camera_is_event_camera_auto_control_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_IS_EVENT_CAMERA_AUTO_CONTROL_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpectatorCamera {
  #[doc = "source-name: Camera.LastLookAtVector"]
  pub const BASE_CAMERA_LAST_LOOK_AT_VECTOR_OFFSET: usize = 464;
  #[doc = "source-name: Camera.LastLookAtVector"]
  pub unsafe fn base_camera_last_look_at_vector_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_LAST_LOOK_AT_VECTOR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpectatorCamera {
  #[doc = "source-name: Camera.LastPosition"]
  pub const BASE_CAMERA_LAST_POSITION_OFFSET: usize = 448;
  #[doc = "source-name: Camera.LastPosition"]
  pub unsafe fn base_camera_last_position_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_LAST_POSITION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpectatorCamera {
  #[doc = "source-name: Camera.MaxDistance"]
  pub const BASE_CAMERA_MAX_DISTANCE_OFFSET: usize = 300;
  #[doc = "source-name: Camera.MaxDistance"]
  pub unsafe fn base_camera_max_distance_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_MAX_DISTANCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpectatorCamera {
  #[doc = "source-name: Camera.MaxFoV"]
  pub const BASE_CAMERA_MAX_FO_V_OFFSET: usize = 312;
  #[doc = "source-name: Camera.MaxFoV"]
  pub unsafe fn base_camera_max_fo_v_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_MAX_FO_V_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpectatorCamera {
  #[doc = "source-name: Camera.MinDistance"]
  pub const BASE_CAMERA_MIN_DISTANCE_OFFSET: usize = 296;
  #[doc = "source-name: Camera.MinDistance"]
  pub unsafe fn base_camera_min_distance_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_MIN_DISTANCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpectatorCamera {
  #[doc = "source-name: Camera.MinFoV"]
  pub const BASE_CAMERA_MIN_FO_V_OFFSET: usize = 308;
  #[doc = "source-name: Camera.MinFoV"]
  pub unsafe fn base_camera_min_fo_v_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_MIN_FO_V_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpectatorCamera {
  #[doc = "source-name: Camera.SavedDistance"]
  pub const BASE_CAMERA_SAVED_DISTANCE_OFFSET: usize = 408;
  #[doc = "source-name: Camera.SavedDistance"]
  pub unsafe fn base_camera_saved_distance_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_SAVED_DISTANCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpectatorCamera {
  #[doc = "source-name: Camera.SavedModelSkeletonId"]
  pub const BASE_CAMERA_SAVED_MODEL_SKELETON_ID_OFFSET: usize = 572;
  #[doc = "source-name: Camera.SavedModelSkeletonId"]
  pub unsafe fn base_camera_saved_model_skeleton_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CAMERA_SAVED_MODEL_SKELETON_ID_OFFSET)
      .cast()
  }
}
