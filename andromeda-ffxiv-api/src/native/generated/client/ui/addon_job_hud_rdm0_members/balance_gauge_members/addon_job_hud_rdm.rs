// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ManaBar {
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: ValueText"]
  pub value_text: *mut crate::native::component::gui::AtkTextNode,
  #[doc = "source-name: BarFill"]
  pub bar_fill: *mut crate::native::component::gui::AtkImageNode,
  #[doc = "source-name: BarGain"]
  pub bar_gain: *mut crate::native::component::gui::AtkImageNode,
  #[doc = "source-name: BarLoss"]
  pub bar_loss: *mut crate::native::component::gui::AtkImageNode,
  #[doc = "source-name: BarHeight"]
  pub bar_height: i32,
  #[doc = "source-name: BarTargetHeight"]
  pub bar_target_height: i32,
  #[doc = "source-name: HeightAdjust"]
  pub height_adjust: f32,
  #[doc = "source-name: MaxHeight"]
  pub max_height: i32,
  #[doc = "source-name: Value"]
  pub value: i32,
  #[doc = "source-name: IsAnimating"]
  pub is_animating: i32,
  #[doc = "source-name: TimelineFrameId"]
  pub timeline_frame_id: i32,
  pub __tail: [u8; 4]
}
