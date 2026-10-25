// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ClientTable {
  #[doc = "source-name: Table"]
  pub table: crate::native::client::game::emj::Table,
  #[doc = "source-name: LocalSeat"]
  pub local_seat: u32,
  pub __tail: [u8; 4]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientTable {
  #[doc = "source-name: Table.Board"]
  pub const BASE_TABLE_BOARD_OFFSET: usize = 4800;
  #[doc = "source-name: Table.Board"]
  pub unsafe fn base_table_board_ptr(&self) -> *const *mut crate::native::client::game::emj::Board {
    (self as *const Self as *const u8)
      .add(Self::BASE_TABLE_BOARD_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientTable {
  #[doc = "source-name: Table.DrawnTile"]
  pub const BASE_TABLE_DRAWN_TILE_OFFSET: usize = 4944;
  #[doc = "source-name: Table.DrawnTile"]
  pub unsafe fn base_table_drawn_tile_ptr(&self) -> *const crate::native::client::game::emj::TileInfo {
    (self as *const Self as *const u8)
      .add(Self::BASE_TABLE_DRAWN_TILE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientTable {
  #[doc = "source-name: Table.LastDiscard"]
  pub const BASE_TABLE_LAST_DISCARD_OFFSET: usize = 4972;
  #[doc = "source-name: Table.LastDiscard"]
  pub unsafe fn base_table_last_discard_ptr(&self) -> *const crate::native::client::game::emj::TileInfo {
    (self as *const Self as *const u8)
      .add(Self::BASE_TABLE_LAST_DISCARD_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientTable {
  #[doc = "source-name: Table._players"]
  pub const BASE_TABLE__PLAYERS_OFFSET: usize = 8;
  #[doc = "source-name: Table._players"]
  pub unsafe fn base_table__players_ptr(&self) -> *const [crate::native::client::game::emj::Player; 4] {
    (self as *const Self as *const u8)
      .add(Self::BASE_TABLE__PLAYERS_OFFSET)
      .cast()
  }
}
