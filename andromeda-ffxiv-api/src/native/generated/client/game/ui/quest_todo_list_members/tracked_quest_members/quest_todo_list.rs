// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct LevelEntry {
  #[doc = "source-name: PlaceNameId"]
  pub place_name_id: u32,
  #[doc = "source-name: LevelId"]
  pub level_id: u32,
  #[doc = "source-name: X"]
  pub x: f32,
  #[doc = "source-name: Y"]
  pub y: f32,
  #[doc = "source-name: Z"]
  pub z: f32,
  #[doc = "source-name: Radius"]
  pub radius: f32,
  #[doc = "source-name: Icon"]
  pub icon: u32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct QuestObjective {
  #[doc = "source-name: IsTodoChecked"]
  pub is_todo_checked: u8,
  pub __pad_0: [u8; 7],
  #[doc = "source-name: Objective"]
  pub objective: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Sequence"]
  pub sequence: u32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: ProgressText"]
  pub progress_text: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: TodoArg0"]
  pub todo_arg0: i32,
  #[doc = "source-name: TodoArg1"]
  pub todo_arg1: i32,
  #[doc = "source-name: TerritoryTypeId"]
  pub territory_type_id: u32,
  #[doc = "source-name: MapId"]
  pub map_id: u32,
  #[doc = "source-name: PlaceNameZoneId"]
  pub place_name_zone_id: u32,
  #[doc = "source-name: _levelEntries"]
  pub _level_entries: [crate::native::client::game::ui::quest_todo_list_members::tracked_quest_members::LevelEntry; 8],
  pub __pad_2: [u8; 12],
  #[doc = "source-name: QuestClassJob"]
  pub quest_class_job: u32,
  #[doc = "source-name: TodoArg2"]
  pub todo_arg2: i32,
  #[doc = "source-name: ToDoParamCountableNum"]
  pub to_do_param_countable_num: u8,
  pub __tail: [u8; 7]
}
