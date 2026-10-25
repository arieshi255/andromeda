// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Option {
  #[doc = "source-name: GlobalIndex"]
  pub global_index: i32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Handler"]
  pub handler: *mut crate::native::client::game::event::EventHandler,
  #[doc = "source-name: EventType"]
  pub event_type: crate::native::client::game::event::EventType,
  pub __pad_1: [u8; 3],
  #[doc = "source-name: EventParam"]
  pub event_param: u32,
  #[doc = "source-name: IconId"]
  pub icon_id: u16,
  pub __pad_2: [u8; 2],
  #[doc = "source-name: LocalIndex"]
  pub local_index: i32
}
