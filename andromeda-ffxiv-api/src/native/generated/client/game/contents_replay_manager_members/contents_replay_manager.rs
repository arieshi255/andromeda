// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct FFXIVREPLAYChapter {
  #[doc = "source-name: Type"]
  pub type_: crate::native::client::game::FFXIVREPLAYChapterType,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: Offset"]
  pub offset: u32,
  #[doc = "source-name: PositionMs"]
  pub position_ms: u32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct FFXIVREPLAYHeader {
  #[doc = "source-name: _magic"]
  pub _magic: [u8; 12],
  #[doc = "source-name: Version"]
  pub version: u16,
  #[doc = "source-name: OperatingSystemType"]
  pub operating_system_type: u16,
  #[doc = "source-name: GameBuildRevision"]
  pub game_build_revision: u32,
  #[doc = "source-name: Timestamp"]
  pub timestamp: u32,
  #[doc = "source-name: TotalMs"]
  pub total_ms: u32,
  #[doc = "source-name: DisplayedMs"]
  pub displayed_ms: u32,
  #[doc = "source-name: ContentFinderConditionId"]
  pub content_finder_condition_id: u16,
  pub __pad_0: [u8; 6],
  #[doc = "source-name: Flags"]
  pub flags: u8,
  pub __pad_1: [u8; 7],
  #[doc = "source-name: LocalContentId"]
  pub local_content_id: u64,
  #[doc = "source-name: _jobIds"]
  pub _job_ids: [u8; 8],
  #[doc = "source-name: PlayerIndex"]
  pub player_index: u8,
  pub __pad_2: [u8; 7],
  #[doc = "source-name: ReplayLength"]
  pub replay_length: u32,
  pub __pad_3: [u8; 2],
  #[doc = "source-name: _bNpcNames"]
  pub _b_npc_names: [u16; 7],
  pub __tail: [u8; 12]
}
