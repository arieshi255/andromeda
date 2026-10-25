// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct PlayState(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayState {
  #[doc = "source-name: Paused"]
  pub const PAUSED: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayState {
  #[doc = "source-name: Playing"]
  pub const PLAYING: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayState {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Scene {
  #[doc = "source-name: SceneId"]
  pub scene_id: u32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: SituationKind"]
  pub situation_kind: crate::native::client::game::bgm_system_members::SituationKind,
  #[doc = "source-name: BgmId"]
  pub bgm_id: u16,
  #[doc = "source-name: PlayingBgmId"]
  pub playing_bgm_id: u16,
  #[doc = "source-name: PreviousBgmId"]
  pub previous_bgm_id: u16,
  #[doc = "source-name: Unk12"]
  pub unk12: u8,
  pub __pad_1: [u8; 1],
  #[doc = "source-name: Unk14"]
  pub unk14: f32,
  #[doc = "source-name: Intermissions"]
  pub intermissions: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_bgmsystem_sceneintermission,
  #[doc = "source-name: EnableCustomFade"]
  pub enable_custom_fade: u8,
  pub __pad_2: [u8; 7],
  #[doc = "source-name: FadeOutTime"]
  pub fade_out_time: u32,
  #[doc = "source-name: FadeInTime"]
  pub fade_in_time: u32,
  #[doc = "source-name: FadeInStartTime"]
  pub fade_in_start_time: u32,
  #[doc = "source-name: ResumeFadeInTime"]
  pub resume_fade_in_time: u32,
  pub __pad_3: [u8; 8],
  #[doc = "source-name: PlayState"]
  pub play_state: crate::native::client::game::bgm_system_members::PlayState,
  pub __pad_4: [u8; 1],
  #[doc = "source-name: Unk55"]
  pub unk55: u8,
  pub __pad_5: [u8; 2],
  #[doc = "source-name: InitialVolume"]
  pub initial_volume: f32,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct SceneIntermission {
  #[doc = "source-name: BgmId"]
  pub bgm_id: u16,
  #[doc = "source-name: IsTimedOut"]
  pub is_timed_out: u8,
  #[doc = "source-name: Unk3"]
  pub unk3: u8,
  #[doc = "source-name: ResetWaitTime"]
  pub reset_wait_time: f32,
  #[doc = "source-name: ElapsedTime"]
  pub elapsed_time: f32,
  #[doc = "source-name: IsEnabled"]
  pub is_enabled: u8,
  pub __tail: [u8; 3]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SituationKind(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SituationKind {
  #[doc = "source-name: Battle"]
  pub const BATTLE: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SituationKind {
  #[doc = "source-name: Daybreak"]
  pub const DAYBREAK: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SituationKind {
  #[doc = "source-name: Daytime"]
  pub const DAYTIME: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SituationKind {
  #[doc = "source-name: Night"]
  pub const NIGHT: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SituationKind {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SituationKind {
  #[doc = "source-name: Twilight"]
  pub const TWILIGHT: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SituationKind {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}
