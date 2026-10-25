// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkTimelineLabelSet {
  #[doc = "source-name: StartFrameIdx"]
  pub start_frame_idx: u16,
  #[doc = "source-name: EndFrameIdx"]
  pub end_frame_idx: u16,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: LabelKeyGroup"]
  pub label_key_group: crate::native::component::gui::AtkTimelineKeyGroup
}
