// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Tether {
  #[doc = "source-name: Id"]
  pub id: u16,
  #[doc = "source-name: Progress"]
  pub progress: u8,
  pub __pad_0: [u8; 13],
  #[doc = "source-name: TargetId"]
  pub target_id: crate::native::client::game::object::GameObjectId
}
