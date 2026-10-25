// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct CatchResult {
  #[doc = "source-name: IKDFishParamId"]
  pub ikd_fish_param_id: u32,
  #[doc = "source-name: Average"]
  pub average: u16,
  #[doc = "source-name: Large"]
  pub large: u16,
  #[doc = "source-name: Points"]
  pub points: u32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct CatchResultInfo {
  #[doc = "source-name: FishParameterId"]
  pub fish_parameter_id: u32,
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: UnkByte"]
  pub unk_byte: u8,
  #[doc = "source-name: IKDContentBonusId"]
  pub ikd_content_bonus_id: u8,
  pub __tail: [u8; 2]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ContentBonusEntry {
  #[doc = "source-name: Objective"]
  pub objective: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Requirement"]
  pub requirement: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: IKDContentBonusId"]
  pub ikd_content_bonus_id: u32,
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  #[doc = "source-name: UnkUShort"]
  pub unk_u_short: u16,
  #[doc = "source-name: Order"]
  pub order: u8,
  pub __tail: [u8; 5]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ResultData {
  #[doc = "source-name: _catchResults"]
  pub _catch_results: [crate::native::client::ui::agent::agent_ikd_result_members::CatchResult; 60],
  #[doc = "source-name: CatchResultCount"]
  pub catch_result_count: u8,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: _contentBonusIds"]
  pub _content_bonus_ids: [u32; 13],
  #[doc = "source-name: ContentBonusCount"]
  pub content_bonus_count: u8,
  pub __pad_1: [u8; 7],
  #[doc = "source-name: PlayerResult"]
  pub player_result: crate::native::client::ui::agent::agent_ikd_result_members::ResultEntry,
  #[doc = "source-name: _groupResults"]
  pub _group_results: [crate::native::client::ui::agent::agent_ikd_result_members::ResultEntry; 10],
  #[doc = "source-name: GroupSize"]
  pub group_size: u8,
  #[doc = "source-name: PlayerGroupIndex"]
  pub player_group_index: u8,
  pub __pad_2: [u8; 2],
  #[doc = "source-name: AvarageCaught"]
  pub avarage_caught: u32,
  #[doc = "source-name: LargeCaught"]
  pub large_caught: u32,
  #[doc = "source-name: Score"]
  pub score: u32,
  pub __pad_3: [u8; 4],
  #[doc = "source-name: TotalScore"]
  pub total_score: u32,
  #[doc = "source-name: ExpReward"]
  pub exp_reward: u32,
  #[doc = "source-name: WhiteScripReward"]
  pub white_scrip_reward: u16,
  #[doc = "source-name: PurpleScripReward"]
  pub purple_scrip_reward: u16,
  pub __pad_4: [u8; 8],
  #[doc = "source-name: _catchResultsInfo"]
  pub _catch_results_info: [crate::native::client::ui::agent::agent_ikd_result_members::CatchResultInfo; 60],
  #[doc = "source-name: _contentBonus"]
  pub _content_bonus: [crate::native::client::ui::agent::agent_ikd_result_members::ContentBonusEntry; 13],
  #[doc = "source-name: _contentBonusPointers"]
  pub _content_bonus_pointers:
    [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_ui_agent_agentikdresult_contentbonusentry; 13],
  pub __tail: [u8; 168]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ResultEntry {
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: WorldId"]
  pub world_id: u16,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: Caught"]
  pub caught: u16,
  pub __pad_1: [u8; 2],
  #[doc = "source-name: Points"]
  pub points: u32,
  pub __tail: [u8; 4]
}
