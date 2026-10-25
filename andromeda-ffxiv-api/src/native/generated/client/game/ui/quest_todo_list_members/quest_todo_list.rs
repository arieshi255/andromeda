// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TodoStruct {
  pub __pad_0: [u8; 524],
  #[doc = "source-name: Unk20C"]
  pub unk20c: u8,
  pub __pad_1: [u8; 3],
  #[doc = "source-name: TrackedQuests"]
  pub tracked_quests: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_ui_questtodolist_trackedquest
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TrackedQuest {
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Id"]
  pub id: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Sequence"]
  pub sequence: u8,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: QuestId"]
  pub quest_id: u16,
  #[doc = "source-name: UnkD4"]
  pub unk_d4: i32,
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: ObjectivesCount"]
  pub objectives_count: i32,
  pub __pad_2: [u8; 4],
  #[doc = "source-name: _objectives"]
  pub _objectives:
    [crate::native::client::game::ui::quest_todo_list_members::tracked_quest_members::QuestObjective; 24],
  pub __pad_3: [u8; 16],
  #[doc = "source-name: CurrentObjective"]
  pub current_objective: i32,
  #[doc = "source-name: Unk2F7C"]
  pub unk2f7c: i32,
  #[doc = "source-name: LeveDataId"]
  pub leve_data_id: i32,
  #[doc = "source-name: LeveAssignmentType"]
  pub leve_assignment_type: i32,
  #[doc = "source-name: LeveFishingSpot"]
  pub leve_fishing_spot: i32,
  #[doc = "source-name: LeveSpearfishingNotebook"]
  pub leve_spearfishing_notebook: i32,
  #[doc = "source-name: _itemIds"]
  pub _item_ids: [u32; 8],
  pub __pad_4: [u8; 4],
  #[doc = "source-name: ItemCount"]
  pub item_count: i32,
  #[doc = "source-name: LeveLevemeteLevel"]
  pub leve_levemete_level: u32,
  #[doc = "source-name: LevelPlaceNameStartZone"]
  pub level_place_name_start_zone: i32,
  #[doc = "source-name: ClassJobLevel"]
  pub class_job_level: u16,
  pub __tail: [u8; 6]
}
