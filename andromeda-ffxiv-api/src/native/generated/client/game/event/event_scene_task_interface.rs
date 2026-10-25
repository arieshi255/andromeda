// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct EventSceneTaskInterface {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: Type"]
  pub type_: crate::native::client::game::event::EventSceneTaskType,
  #[doc = "source-name: Flags"]
  pub flags: u8,
  pub __tail: [u8; 3]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct EventSceneTaskType(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: BindCharacterByEntityId"]
  pub const BIND_CHARACTER_BY_ENTITY_ID: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: BindCharacterByLayoutId"]
  pub const BIND_CHARACTER_BY_LAYOUT_ID: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: BindObjectByLayoutId"]
  pub const BIND_OBJECT_BY_LAYOUT_ID: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: CancelEventScene"]
  pub const CANCEL_EVENT_SCENE: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: CharaMakeInGame"]
  pub const CHARA_MAKE_IN_GAME: Self = Self(36);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: CheckItemsObtainable"]
  pub const CHECK_ITEMS_OBTAINABLE: Self = Self(34);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: CheckItemsObtainableRareCheck"]
  pub const CHECK_ITEMS_OBTAINABLE_RARE_CHECK: Self = Self(35);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: CreateAppearance"]
  pub const CREATE_APPEARANCE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: EquipChange"]
  pub const EQUIP_CHANGE: Self = Self(31);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: EquipQuestModel"]
  pub const EQUIP_QUEST_MODEL: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: FashionCheck"]
  pub const FASHION_CHECK: Self = Self(50);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: FinalizeScene"]
  pub const FINALIZE_SCENE: Self = Self(13);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: GroupPose"]
  pub const GROUP_POSE: Self = Self(48);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: InitializeScene"]
  pub const INITIALIZE_SCENE: Self = Self(12);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: IsItemObtainable"]
  pub const IS_ITEM_OBTAINABLE: Self = Self(33);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: IsQuestSetCompleted"]
  pub const IS_QUEST_SET_COMPLETED: Self = Self(54);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: LoadMovePosition"]
  pub const LOAD_MOVE_POSITION: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: PlayCutScene"]
  pub const PLAY_CUT_SCENE: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: PlayStaffRoll"]
  pub const PLAY_STAFF_ROLL: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: PlayToBeContinued"]
  pub const PLAY_TO_BE_CONTINUED: Self = Self(11);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: PostCutScene"]
  pub const POST_CUT_SCENE: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: PrepareCutScene"]
  pub const PREPARE_CUT_SCENE: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: RacingChocoboName"]
  pub const RACING_CHOCOBO_NAME: Self = Self(40);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: RequestAirshipExplorationResult"]
  pub const REQUEST_AIRSHIP_EXPLORATION_RESULT: Self = Self(43);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: RequestAirshipParam"]
  pub const REQUEST_AIRSHIP_PARAM: Self = Self(42);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: RequestAirshipsInfo"]
  pub const REQUEST_AIRSHIPS_INFO: Self = Self(41);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: RequestRacingChocoboParam"]
  pub const REQUEST_RACING_CHOCOBO_PARAM: Self = Self(39);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: SetPosition"]
  pub const SET_POSITION: Self = Self(14);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: Snipe"]
  pub const SNIPE: Self = Self(49);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: SubmarineWaitCreateExplorationLog"]
  pub const SUBMARINE_WAIT_CREATE_EXPLORATION_LOG: Self = Self(44);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: WaitForAction"]
  pub const WAIT_FOR_ACTION: Self = Self(18);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: WaitForBuildHouse"]
  pub const WAIT_FOR_BUILD_HOUSE: Self = Self(37);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: WaitForCameraDolly"]
  pub const WAIT_FOR_CAMERA_DOLLY: Self = Self(26);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: WaitForCameraGyro"]
  pub const WAIT_FOR_CAMERA_GYRO: Self = Self(28);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: WaitForCameraOrbit"]
  pub const WAIT_FOR_CAMERA_ORBIT: Self = Self(29);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: WaitForCameraPan"]
  pub const WAIT_FOR_CAMERA_PAN: Self = Self(25);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: WaitForCameraZoom"]
  pub const WAIT_FOR_CAMERA_ZOOM: Self = Self(27);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: WaitForCutSceneReplayDataLoaded"]
  pub const WAIT_FOR_CUT_SCENE_REPLAY_DATA_LOADED: Self = Self(46);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: WaitForEmote"]
  pub const WAIT_FOR_EMOTE: Self = Self(19);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: WaitForFade"]
  pub const WAIT_FOR_FADE: Self = Self(24);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: WaitForFeedBuddy"]
  pub const WAIT_FOR_FEED_BUDDY: Self = Self(38);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: WaitForIdleCamera"]
  pub const WAIT_FOR_IDLE_CAMERA: Self = Self(47);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: WaitForLookAt"]
  pub const WAIT_FOR_LOOK_AT: Self = Self(20);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: WaitForMove"]
  pub const WAIT_FOR_MOVE: Self = Self(21);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: WaitForPathMove"]
  pub const WAIT_FOR_PATH_MOVE: Self = Self(53);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: WaitForRetainerTaskLoaded"]
  pub const WAIT_FOR_RETAINER_TASK_LOADED: Self = Self(45);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: WaitForSharedGroupTimeline"]
  pub const WAIT_FOR_SHARED_GROUP_TIMELINE: Self = Self(51);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: WaitForTime"]
  pub const WAIT_FOR_TIME: Self = Self(15);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: WaitForTransparency"]
  pub const WAIT_FOR_TRANSPARENCY: Self = Self(22);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: WaitForTurn"]
  pub const WAIT_FOR_TURN: Self = Self(17);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  #[doc = "source-name: WaitForWhiteFade"]
  pub const WAIT_FOR_WHITE_FADE: Self = Self(52);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneTaskType {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}
