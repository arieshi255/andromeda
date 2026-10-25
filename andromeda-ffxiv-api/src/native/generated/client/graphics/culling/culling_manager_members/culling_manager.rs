// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RenderCallbackJobItem {
  #[doc = "source-name: Type"]
  pub type_: u8,
  pub __pad_0: [u8; 7],
  #[doc = "source-name: ObjectSlots"]
  pub object_slots: *mut u16,
  #[doc = "source-name: ViewSlot"]
  pub view_slot: i32,
  #[doc = "source-name: ViewIndex"]
  pub view_index: i32,
  pub __pad_1: [u8; 24],
  #[doc = "source-name: Start"]
  pub start: u32,
  #[doc = "source-name: Count"]
  pub count: u32,
  pub __tail: [u8; 8]
}
