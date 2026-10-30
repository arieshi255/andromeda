//! FFXIV schemas for `game.object_lifecycle`; native pointers are callback-scoped.
use core::ffi::c_void;
pub const ADDON_REFRESH: u64 = 0x4646_5841_5245_4631;
pub const AGENT_SHOW: u64 = 0x4646_5841_5348_5731;
pub const AGENT_HIDE: u64 = 0x4646_5841_4849_4431;
pub const AGENT_UPDATE: u64 = 0x4646_5841_5550_4431;
pub const AGENT_RECEIVE_EVENT: u64 = 0x4646_5841_5243_5631;
pub const AGENT_RECEIVE_EVENT_WITH_RESULT: u64 = 0x4646_5841_5253_4c31;
pub const AGENT_LEVEL_CHANGE: u64 = 0x4646_5841_4c56_4c31;
pub const AGENT_CLASS_JOB_CHANGE: u64 = 0x4646_5841_434c_5331;
pub const AGENT_GAME_EVENT: u64 = 0x4646_5841_474d_4531;
pub const ADDON_SETUP: u64 = 0x4646_5844_5345_5431;
pub const ADDON_UPDATE: u64 = 0x4646_5844_5550_4431;
pub const ADDON_DRAW: u64 = 0x4646_5844_4452_5731;
pub const ADDON_FINALIZE: u64 = 0x4646_5844_4649_4e31;
pub const ADDON_REQUESTED_UPDATE: u64 = 0x4646_5844_5251_5531;
pub const ADDON_RECEIVE_EVENT: u64 = 0x4646_5844_5243_5631;
pub const ADDON_OPEN: u64 = 0x4646_5844_4f50_4e31;
pub const ADDON_CLOSE: u64 = 0x4646_5844_434c_5331;
pub const ADDON_SHOW: u64 = 0x4646_5844_5348_5731;
pub const ADDON_HIDE: u64 = 0x4646_5844_4849_4431;
pub const ADDON_MOVE: u64 = 0x4646_5844_4d4f_5631;
pub const ADDON_MOUSE_OVER: u64 = 0x4646_5844_4f56_5231;
pub const ADDON_MOUSE_OUT: u64 = 0x4646_5844_4f55_5431;
pub const ADDON_FOCUS: u64 = 0x4646_5844_464f_4331;
pub const ADDON_FOCUS_CHANGED: u64 = 0x4646_5844_4643_4831;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnFfxivAddonRefreshV1 {
  pub values: *mut c_void,
  pub value_count: u32,
  /// Native bool return, meaningful only in POST.
  pub result: u8,
  pub reserved: [u8; 3]
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnFfxivAgentReceiveV1 {
  pub return_value: *mut c_void,
  pub values: *mut c_void,
  pub event_kind: u64,
  pub value_count: u32,
  pub reserved: u32,
  /// Actual pointer returned by original, POST only.
  pub result: *mut c_void
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnFfxivAgentUpdateV1 {
  pub frame_count: u32
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnFfxivAgentLevelChangeV1 {
  pub class_job_id: u8,
  pub reserved: u8,
  pub level: u16
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnFfxivAgentClassJobChangeV1 {
  pub class_job_id: u8
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnFfxivAgentGameEventV1 {
  pub game_event: i32
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnFfxivAddonUpdateV1 {
  pub delta: f32
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnFfxivAddonRequestedUpdateV1 {
  pub number_arrays: *mut c_void,
  pub string_arrays: *mut c_void
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnFfxivAddonReceiveV1 {
  pub event: *mut c_void,
  pub event_data: *mut c_void,
  pub event_param: i32,
  pub event_type: u8,
  pub reserved: [u8; 3]
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnFfxivAddonOpenV1 {
  pub depth_layer: u32,
  pub result: u8,
  pub reserved: [u8; 3]
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnFfxivAddonCloseV1 {
  pub fire_callback: u8,
  pub result: u8,
  pub reserved: [u8; 2]
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnFfxivAddonShowV1 {
  pub unset_flags: u32,
  pub silence: u8,
  pub reserved: [u8; 3]
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnFfxivAddonHideV1 {
  pub set_flags: u32,
  pub unknown: u8,
  pub call_hide_callback: u8,
  pub reserved: [u8; 2]
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnFfxivAddonFocusChangedV1 {
  pub is_focused: u8
}
