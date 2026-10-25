// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkTimelineResource {
  #[doc = "source-name: Id"]
  pub id: u32,
  #[doc = "source-name: AnimationCount"]
  pub animation_count: u16,
  #[doc = "source-name: LabelSetCount"]
  pub label_set_count: u16,
  #[doc = "source-name: Animations"]
  pub animations: *mut crate::native::component::gui::AtkTimelineAnimation,
  #[doc = "source-name: LabelSets"]
  pub label_sets: *mut crate::native::component::gui::AtkTimelineLabelSet
}
