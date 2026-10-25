// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentScenarioTreeData {
  #[doc = "source-name: _mainScenarioQuestIds"]
  pub _main_scenario_quest_ids: [u16; 4],
  #[doc = "source-name: _jobQuestIds"]
  pub _job_quest_ids: [u16; 2],
  #[doc = "source-name: UnkC"]
  pub unk_c: u32,
  #[doc = "source-name: ScenarioTreeTipsId"]
  pub scenario_tree_tips_id: u8,
  #[doc = "source-name: GrandCompany"]
  pub grand_company: i8,
  #[doc = "source-name: JobQuestIndex"]
  pub job_quest_index: u8,
  #[doc = "source-name: Unk13"]
  pub unk13: u8,
  #[doc = "source-name: Unk14"]
  pub unk14: u8,
  #[doc = "source-name: Unk15"]
  pub unk15: u8,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: Unk18"]
  pub unk18: *const core::ffi::c_char,
  #[doc = "source-name: DisplayMode"]
  pub display_mode: u32,
  #[doc = "source-name: CommandType"]
  pub command_type: u32,
  #[doc = "source-name: ScenarioTreeDetailAddonId"]
  pub scenario_tree_detail_addon_id: u32,
  #[doc = "source-name: MSQPathIndex"]
  pub msq_path_index: u8,
  #[doc = "source-name: Unk2D"]
  pub unk2d: u8,
  pub __tail: [u8; 2]
}
