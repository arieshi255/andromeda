// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct OfferingsBar {
  pub __pad_0: [u8; 24],
  #[doc = "source-name: SOContainer"]
  pub so_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: GaugeMarker"]
  pub gauge_marker: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: GaugeFill"]
  pub gauge_fill: *mut crate::native::component::gui::AtkResNode,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: GaugeValueText"]
  pub gauge_value_text: *mut crate::native::component::gui::AtkTextNode,
  pub __pad_2: [u8; 8],
  #[doc = "source-name: GaugeFillContainer"]
  pub gauge_fill_container: *mut crate::native::component::gui::AtkResNode,
  pub __pad_3: [u8; 8],
  #[doc = "source-name: MainFillNode"]
  pub main_fill_node: *mut crate::native::component::gui::AtkImageNode,
  #[doc = "source-name: IncreaseFillNode"]
  pub increase_fill_node: *mut crate::native::component::gui::AtkImageNode,
  #[doc = "source-name: DecreaseFillNode"]
  pub decrease_fill_node: *mut crate::native::component::gui::AtkImageNode,
  pub __tail: [u8; 16]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TributeCounter {
  pub __pad_0: [u8; 16],
  #[doc = "source-name: GlowTimelineFrameId"]
  pub glow_timeline_frame_id: i32,
  pub __pad_1: [u8; 12],
  #[doc = "source-name: TributeTimerText"]
  pub tribute_timer_text: *mut crate::native::component::gui::AtkTextNode,
  #[doc = "source-name: _stacks"]
  pub _stacks: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase; 5]
}
