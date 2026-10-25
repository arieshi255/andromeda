// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SpectatorCameraVirtualTable {
  pub __pad_0: [u8; 16],
  #[doc = "source-name: UpdateState"]
  pub update_state: u64,
  #[doc = "source-name: Update"]
  pub update: u64,
  pub __pad_1: [u8; 16],
  #[doc = "source-name: ResetAngles"]
  pub reset_angles: u64,
  #[doc = "source-name: CalculateSceneCameraPitch"]
  pub calculate_scene_camera_pitch: u64,
  #[doc = "source-name: CalculateSceneCameraYaw"]
  pub calculate_scene_camera_yaw: u64,
  #[doc = "source-name: ResetAngles2"]
  pub reset_angles2: u64,
  pub __pad_2: [u8; 32],
  #[doc = "source-name: UpdateTiltOffset"]
  pub update_tilt_offset: u64,
  pub __pad_3: [u8; 16],
  #[doc = "source-name: DetermineControlMode"]
  pub determine_control_mode: u64,
  #[doc = "source-name: GetCameraTargetObject"]
  pub get_camera_target_object: u64,
  #[doc = "source-name: GetTiltOffset"]
  pub get_tilt_offset: u64,
  pub __pad_4: [u8; 8],
  #[doc = "source-name: GetTargetObject"]
  pub get_target_object: u64,
  #[doc = "source-name: Load"]
  pub load: u64,
  pub __pad_5: [u8; 8],
  #[doc = "source-name: SaveConfigOptions"]
  pub save_config_options: u64,
  #[doc = "source-name: LoadConfigOptions"]
  pub load_config_options: u64,
  #[doc = "source-name: ResetConfigOptions"]
  pub reset_config_options: u64,
  #[doc = "source-name: SetTiltOffset"]
  pub set_tilt_offset: u64,
  #[doc = "source-name: GetZoomSpeed"]
  pub get_zoom_speed: u64,
  #[doc = "source-name: GetZoomModeToggleSpeedMultiplier"]
  pub get_zoom_mode_toggle_speed_multiplier: u64,
  #[doc = "source-name: GetInputDeltaHMultiplier"]
  pub get_input_delta_h_multiplier: u64,
  #[doc = "source-name: GetInputDeltaVMultiplier"]
  pub get_input_delta_v_multiplier: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpectatorCameraVirtualTable {
  pub const CALCULATE_SCENE_CAMERA_PITCH_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.SpectatorCamera))->float";
  pub const CALCULATE_SCENE_CAMERA_PITCH_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const CALCULATE_SCENE_CAMERA_YAW_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.SpectatorCamera))->float";
  pub const CALCULATE_SCENE_CAMERA_YAW_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DETERMINE_CONTROL_MODE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.SpectatorCamera))->global::FFXIVClientStructs.FFXIV.Client.Game.CameraControlMode";
  pub const DETERMINE_CONTROL_MODE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_CAMERA_TARGET_OBJECT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.SpectatorCamera))->pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject)";
  pub const GET_CAMERA_TARGET_OBJECT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_INPUT_DELTA_H_MULTIPLIER_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.SpectatorCamera))->float";
  pub const GET_INPUT_DELTA_H_MULTIPLIER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_INPUT_DELTA_V_MULTIPLIER_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.SpectatorCamera))->float";
  pub const GET_INPUT_DELTA_V_MULTIPLIER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_TARGET_OBJECT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.SpectatorCamera))->pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject)";
  pub const GET_TARGET_OBJECT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_TILT_OFFSET_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.SpectatorCamera))->float";
  pub const GET_TILT_OFFSET_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_ZOOM_MODE_TOGGLE_SPEED_MULTIPLIER_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.SpectatorCamera))->float";
  pub const GET_ZOOM_MODE_TOGGLE_SPEED_MULTIPLIER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_ZOOM_SPEED_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.SpectatorCamera))->float";
  pub const GET_ZOOM_SPEED_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const LOAD_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.SpectatorCamera),None:global::FFXIVClientStructs.FFXIV.Client.Game.CameraControlMode)->void";
  pub const LOAD_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const LOAD_CONFIG_OPTIONS_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.SpectatorCamera))->void";
  pub const LOAD_CONFIG_OPTIONS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RESET_ANGLES_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.SpectatorCamera))->void";
  pub const RESET_ANGLES_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RESET_ANGLES2_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.SpectatorCamera))->void";
  pub const RESET_ANGLES2_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RESET_CONFIG_OPTIONS_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.SpectatorCamera))->void";
  pub const RESET_CONFIG_OPTIONS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SAVE_CONFIG_OPTIONS_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.SpectatorCamera))->void";
  pub const SAVE_CONFIG_OPTIONS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_TILT_OFFSET_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.SpectatorCamera),None:float)->void";
  pub const SET_TILT_OFFSET_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.SpectatorCamera))->void";
  pub const UPDATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_STATE_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.SpectatorCamera))->void";
  pub const UPDATE_STATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_TILT_OFFSET_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.SpectatorCamera))->bool";
  pub const UPDATE_TILT_OFFSET_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
