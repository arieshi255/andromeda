// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.Game.Network.ServerIpcSegment`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum ServerIpcSegment {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct ServerIpcSegmentHeader {
  #[doc = "source-name: Magic"]
  pub magic: u16,
  #[doc = "source-name: OpCode"]
  pub op_code: u16,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: ServerId"]
  pub server_id: u16,
  pub __pad_1: [u8; 2],
  #[doc = "source-name: Timestamp"]
  pub timestamp: i32
}
