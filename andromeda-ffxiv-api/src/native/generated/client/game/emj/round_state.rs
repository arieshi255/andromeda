// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct RoundState {
  pub __pad_0: [u8; 40],
  #[doc = "source-name: _points"]
  pub _points: [i32; 4],
  pub __pad_1: [u8; 4],
  #[doc = "source-name: RoundWind"]
  pub round_wind: i32,
  #[doc = "source-name: Dealer"]
  pub dealer: i32,
  #[doc = "source-name: Honba"]
  pub honba: i32,
  pub __pad_2: [u8; 4],
  #[doc = "source-name: RiichiSticks"]
  pub riichi_sticks: i32,
  pub __pad_3: [u8; 100],
  #[doc = "source-name: _isRiichi"]
  pub _is_riichi: [i32; 4],
  pub __pad_4: [u8; 36],
  #[doc = "source-name: WallTilesRemaining"]
  pub wall_tiles_remaining: i32,
  pub __pad_5: [u8; 4],
  #[doc = "source-name: DoraIndicatorCount"]
  pub dora_indicator_count: i32,
  #[doc = "source-name: _doraIndicators"]
  pub _dora_indicators: [u32; 5],
  pub __pad_6: [u8; 524],
  #[doc = "source-name: StartSeatOffset"]
  pub start_seat_offset: i32,
  pub __tail: [u8; 80]
}
