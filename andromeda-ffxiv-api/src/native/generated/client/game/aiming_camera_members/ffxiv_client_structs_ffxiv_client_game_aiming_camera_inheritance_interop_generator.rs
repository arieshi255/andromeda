// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AimingCameraVirtualTable {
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
  pub reset_angles2: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AimingCameraVirtualTable {
  pub const CALCULATE_SCENE_CAMERA_PITCH_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.AimingCamera))->float";
  pub const CALCULATE_SCENE_CAMERA_PITCH_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const CALCULATE_SCENE_CAMERA_YAW_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.AimingCamera))->float";
  pub const CALCULATE_SCENE_CAMERA_YAW_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RESET_ANGLES_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.AimingCamera))->void";
  pub const RESET_ANGLES_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RESET_ANGLES2_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.AimingCamera))->void";
  pub const RESET_ANGLES2_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.AimingCamera))->void";
  pub const UPDATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_STATE_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.AimingCamera))->void";
  pub const UPDATE_STATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
