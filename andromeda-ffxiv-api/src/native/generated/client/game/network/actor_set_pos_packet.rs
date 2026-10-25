// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct ActorSetPosPacket {
  #[doc = "source-name: Rotation"]
  pub rotation: u16,
  #[doc = "source-name: WarpType"]
  pub warp_type: u8,
  #[doc = "source-name: Arg"]
  pub arg: u8,
  #[doc = "source-name: TransitionTerritoryFilterKey"]
  pub transition_territory_filter_key: u32,
  #[doc = "source-name: Position"]
  pub position: crate::native::interop::framework::Vector3,
  pub __tail: [u8; 4]
}
