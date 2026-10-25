// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct QueueInfoStatePacket {
  #[doc = "source-name: QueueState"]
  pub queue_state: crate::native::client::enums::ContentsFinderQueueState,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: InfoState"]
  pub info_state: crate::native::client::game::ui::QueueInfoState
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct QueueUpdatePacket {
  #[doc = "source-name: QueueState"]
  pub queue_state: crate::native::client::enums::ContentsFinderQueueState,
  #[doc = "source-name: ClassJobId"]
  pub class_job_id: u8,
  #[doc = "source-name: LanguageFlags"]
  pub language_flags: crate::native::client::game::network::queue_update_packet_members::Language,
  pub __pad_0: [u8; 5],
  #[doc = "source-name: Flags"]
  pub flags: crate::native::client::game::network::queue_update_packet_members::QueueFlags,
  #[doc = "source-name: RouletteId"]
  pub roulette_id: u8,
  pub __pad_1: [u8; 2],
  #[doc = "source-name: BeganQueue"]
  pub began_queue: u8,
  #[doc = "source-name: _contentFinderConditions"]
  pub _content_finder_conditions: [u32; 5]
}
