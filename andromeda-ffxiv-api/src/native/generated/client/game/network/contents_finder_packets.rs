// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct ContentsFinderNotificationPacket {
  #[doc = "source-name: QueueState"]
  pub queue_state: crate::native::client::enums::ContentsFinderQueueState,
  pub __pad_0: [u8; 27],
  #[doc = "source-name: ContentFinderConditionId"]
  pub content_finder_condition_id: u16,
  pub __tail: [u8; 10]
}
