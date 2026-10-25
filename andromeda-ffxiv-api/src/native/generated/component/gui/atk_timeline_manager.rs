// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkTimelineManager {
  #[doc = "source-name: Resources"]
  pub resources: *mut crate::native::component::gui::AtkTimelineResource,
  #[doc = "source-name: ResourceCount"]
  pub resource_count: u16,
  #[doc = "source-name: TimelineCount"]
  pub timeline_count: u16,
  #[doc = "source-name: UnkC"]
  pub unk_c: u32,
  #[doc = "source-name: Timelines"]
  pub timelines: *mut crate::native::component::gui::AtkTimeline,
  #[doc = "source-name: TimelineCount2"]
  pub timeline_count2: u16,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: Unk1C"]
  pub unk1c: u32,
  #[doc = "source-name: AnimationCount"]
  pub animation_count: u32,
  #[doc = "source-name: LabelSetCount"]
  pub label_set_count: u32,
  #[doc = "source-name: KeyFrameCount"]
  pub key_frame_count: u32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: LabelSetCount2"]
  pub label_set_count2: u32,
  #[doc = "source-name: KeyFrameCounter2"]
  pub key_frame_counter2: u32,
  #[doc = "source-name: Animations"]
  pub animations: *mut crate::native::component::gui::AtkTimelineAnimation,
  #[doc = "source-name: LabelSets"]
  pub label_sets: *mut crate::native::component::gui::AtkTimelineLabelSet,
  #[doc = "source-name: KeyFrames"]
  pub key_frames: *mut crate::native::component::gui::AtkTimelineKeyFrame,
  #[doc = "source-name: Unk50"]
  pub unk50: u64
}
