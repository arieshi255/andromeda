// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RattlingCoilStandard {
  pub __pad_0: [u8; 16],
  #[doc = "source-name: VipersightContainer"]
  pub vipersight_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: RattlingCoilContainer"]
  pub rattling_coil_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: CoilStack1"]
  pub coil_stack1: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: CoilStack2"]
  pub coil_stack2: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: CoilStack3"]
  pub coil_stack3: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: Enabled"]
  pub enabled: u8,
  pub __pad_1: [u8; 3],
  #[doc = "source-name: CoilStacks"]
  pub coil_stacks: i32,
  #[doc = "source-name: CoilMax"]
  pub coil_max: i32,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ViperBladesStandard {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: LeftBlade"]
  pub left_blade: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: RightBlade"]
  pub right_blade: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: LeftGlow"]
  pub left_glow: u8,
  #[doc = "source-name: RightGlow"]
  pub right_glow: u8,
  pub __pad_1: [u8; 2],
  #[doc = "source-name: LeftTimelineFrameId"]
  pub left_timeline_frame_id: i32,
  #[doc = "source-name: RightTimelineFrameId"]
  pub right_timeline_frame_id: i32,
  #[doc = "source-name: ComboStep"]
  pub combo_step: i32
}
