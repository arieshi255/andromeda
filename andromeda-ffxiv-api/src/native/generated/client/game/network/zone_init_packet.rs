// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ZoneInitFlags(pub u16);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ZoneInitFlags {
  #[doc = "source-name: IsCrossWorld"]
  pub const IS_CROSS_WORLD: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ZoneInitFlags {
  #[doc = "source-name: IsFlyingEnabled"]
  pub const IS_FLYING_ENABLED: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ZoneInitFlags {
  #[doc = "source-name: IsInitialLogin"]
  pub const IS_INITIAL_LOGIN: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ZoneInitFlags {
  #[doc = "source-name: IsInstancedArea"]
  pub const IS_INSTANCED_AREA: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ZoneInitFlags {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ZoneInitFlags {
  #[doc = "source-name: Unknown1"]
  pub const UNKNOWN1: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ZoneInitFlags {
  #[doc = "source-name: Unknown2"]
  pub const UNKNOWN2: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ZoneInitFlags {
  #[doc = "source-name: Unknown5"]
  pub const UNKNOWN5: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ZoneInitFlags {
  #[doc = "source-name: Unknown6"]
  pub const UNKNOWN6: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ZoneInitFlags {
  #[doc = "source-name: Unknown8"]
  pub const UNKNOWN8: Self = Self(256);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ZoneInitFlags {
  #[doc = "source-name: Unknown9"]
  pub const UNKNOWN9: Self = Self(512);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ZoneInitFlags {
  pub const fn from_raw(value: u16) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u16 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct ZoneInitPacket {
  #[doc = "source-name: ServerId"]
  pub server_id: u16,
  #[doc = "source-name: TerritoryTypeId"]
  pub territory_type_id: u16,
  #[doc = "source-name: Instance"]
  pub instance: u16,
  #[doc = "source-name: ContentFinderConditionId"]
  pub content_finder_condition_id: u16,
  #[doc = "source-name: TransitionTerritoryFilterKey"]
  pub transition_territory_filter_key: u32,
  #[doc = "source-name: PopRangeId"]
  pub pop_range_id: u32,
  #[doc = "source-name: WeatherId"]
  pub weather_id: u8,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: Flags"]
  pub flags: crate::native::client::game::network::ZoneInitFlags,
  pub __pad_1: [u8; 1],
  #[doc = "source-name: UnkInputTimerFlags"]
  pub unk_input_timer_flags: u8,
  pub __pad_2: [u8; 10],
  #[doc = "source-name: RankedCrystallineConflictHostingDataCenterId"]
  pub ranked_crystalline_conflict_hosting_data_center_id: u32,
  #[doc = "source-name: IsLimitedTimeBonusActive"]
  pub is_limited_time_bonus_active: u8,
  pub __pad_3: [u8; 1],
  #[doc = "source-name: _gameFestivalIds"]
  pub _game_festival_ids: [u16; 8],
  #[doc = "source-name: _gameFestivalPhases"]
  pub _game_festival_phases: [u16; 8],
  #[doc = "source-name: _uiFestivalIds"]
  pub _ui_festival_ids: [u16; 8],
  #[doc = "source-name: _uiFestivalPhases"]
  pub _ui_festival_phases: [u16; 8],
  pub __pad_4: [u8; 2],
  #[doc = "source-name: PositionX"]
  pub position_x: f32,
  #[doc = "source-name: PositionY"]
  pub position_y: f32,
  #[doc = "source-name: PositionZ"]
  pub position_z: f32,
  #[doc = "source-name: _contentRouletteRoleBonuses"]
  pub _content_roulette_role_bonuses: [u8; 11],
  pub __pad_5: [u8; 1],
  #[doc = "source-name: _penaltyTimestamps"]
  pub _penalty_timestamps: [i32; 2]
}
