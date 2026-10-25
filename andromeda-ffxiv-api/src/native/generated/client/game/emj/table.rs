// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Table {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: _players"]
  pub _players: [crate::native::client::game::emj::Player; 4],
  pub __pad_1: [u8; 1176],
  #[doc = "source-name: Board"]
  pub board: *mut crate::native::client::game::emj::Board,
  pub __pad_2: [u8; 136],
  #[doc = "source-name: DrawnTile"]
  pub drawn_tile: crate::native::client::game::emj::TileInfo,
  #[doc = "source-name: LastDiscard"]
  pub last_discard: crate::native::client::game::emj::TileInfo,
  pub __tail: [u8; 144]
}
