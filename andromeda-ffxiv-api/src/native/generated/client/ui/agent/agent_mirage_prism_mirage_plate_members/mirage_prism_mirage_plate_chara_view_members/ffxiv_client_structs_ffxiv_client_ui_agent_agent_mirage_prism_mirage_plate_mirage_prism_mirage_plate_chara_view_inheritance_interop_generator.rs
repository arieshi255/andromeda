// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MiragePrismMiragePlateCharaViewVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: Initialize"]
  pub initialize: u64,
  #[doc = "source-name: Release"]
  pub release: u64,
  #[doc = "source-name: ResetPositions"]
  pub reset_positions: u64,
  #[doc = "source-name: SetCameraDistance"]
  pub set_camera_distance: u64,
  #[doc = "source-name: SetCameraYawAndPitch"]
  pub set_camera_yaw_and_pitch: u64,
  #[doc = "source-name: SetCameraXAndY"]
  pub set_camera_x_and_y: u64,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: OnReady"]
  pub on_ready: u64,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: Update"]
  pub update: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MiragePrismMiragePlateCharaViewVirtualTable {
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMiragePrismMiragePlate.MiragePrismMiragePlateCharaView),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaView)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const INITIALIZE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMiragePrismMiragePlate.MiragePrismMiragePlateCharaView),None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentInterface),None:uint,None:nint)->void";
  pub const INITIALIZE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ON_READY_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMiragePrismMiragePlate.MiragePrismMiragePlateCharaView))->void";
  pub const ON_READY_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RELEASE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMiragePrismMiragePlate.MiragePrismMiragePlateCharaView))->void";
  pub const RELEASE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RESET_POSITIONS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMiragePrismMiragePlate.MiragePrismMiragePlateCharaView))->void";
  pub const RESET_POSITIONS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_CAMERA_DISTANCE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMiragePrismMiragePlate.MiragePrismMiragePlateCharaView),None:float)->void";
  pub const SET_CAMERA_DISTANCE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_CAMERA_X_AND_Y_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMiragePrismMiragePlate.MiragePrismMiragePlateCharaView),None:float,None:float)->void";
  pub const SET_CAMERA_X_AND_Y_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_CAMERA_YAW_AND_PITCH_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMiragePrismMiragePlate.MiragePrismMiragePlateCharaView),None:float,None:float)->void";
  pub const SET_CAMERA_YAW_AND_PITCH_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMiragePrismMiragePlate.MiragePrismMiragePlateCharaView),None:uint,None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.Character))->void";
  pub const UPDATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
