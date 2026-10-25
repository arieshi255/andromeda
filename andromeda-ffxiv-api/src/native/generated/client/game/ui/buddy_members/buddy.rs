// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct BuddyMember {
  #[doc = "source-name: EntityId"]
  pub entity_id: u32,
  #[doc = "source-name: CurrentHealth"]
  pub current_health: u32,
  #[doc = "source-name: MaxHealth"]
  pub max_health: u32,
  #[doc = "source-name: DataId"]
  pub data_id: u8,
  #[doc = "source-name: Synced"]
  pub synced: u8,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: StatusManager"]
  pub status_manager: crate::native::client::game::StatusManager
}
