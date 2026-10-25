// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MJIFavorState {
  #[doc = "source-name: Manager"]
  pub manager: *mut crate::native::client::game::mji::MJIManager,
  pub __pad_0: [u8; 16],
  #[doc = "source-name: _craftObjectIds"]
  pub _craft_object_ids: [u8; 9],
  #[doc = "source-name: _numDelivered"]
  pub _num_delivered: [u8; 9],
  #[doc = "source-name: _flags1"]
  pub _flags1: [u8; 9],
  #[doc = "source-name: _flags2"]
  pub _flags2: [u8; 9],
  #[doc = "source-name: _numScheduled"]
  pub _num_scheduled: [u8; 9],
  pub __pad_1: [u8; 3],
  #[doc = "source-name: UpdateState"]
  pub update_state: i32,
  pub __tail: [u8; 4]
}
