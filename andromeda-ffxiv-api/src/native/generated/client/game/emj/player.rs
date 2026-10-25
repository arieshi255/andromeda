// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct Player {
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Seat"]
  pub seat: u32,
  #[doc = "source-name: HandTileCount"]
  pub hand_tile_count: i32,
  pub __pad_1: [u8; 272],
  #[doc = "source-name: _handTiles"]
  pub _hand_tiles: [u32; 14],
  pub __pad_2: [u8; 60],
  #[doc = "source-name: CanRiichi"]
  pub can_riichi: u8,
  pub __tail: [u8; 503]
}
