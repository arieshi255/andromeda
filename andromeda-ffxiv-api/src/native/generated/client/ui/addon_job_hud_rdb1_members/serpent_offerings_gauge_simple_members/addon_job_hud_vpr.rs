// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct OfferingsBarSimple {
  pub __pad_0: [u8; 16],
  #[doc = "source-name: GaugeBar"]
  pub gauge_bar: *mut crate::native::component::gui::AtkComponentGaugeBar,
  #[doc = "source-name: ValueDisplay"]
  pub value_display: *mut crate::native::component::gui::AtkComponentTextNineGrid,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: BarContainer"]
  pub bar_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: GaugeFill"]
  pub gauge_fill: *mut crate::native::component::gui::AtkResNode,
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TributeCounterSimple {
  pub __pad_0: [u8; 16],
  #[doc = "source-name: GlowTimelineFrameId"]
  pub glow_timeline_frame_id: i32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: TimerDisplay"]
  pub timer_display: *mut crate::native::component::gui::AtkComponentTextNineGrid,
  #[doc = "source-name: _stacks"]
  pub _stacks: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase; 5]
}
