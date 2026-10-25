// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ContentsReplayManager {
  #[doc = "source-name: GameBuildRevision"]
  pub game_build_revision: u32,
  pub __pad_0: [u8; 68],
  #[doc = "source-name: Header"]
  pub header: crate::native::client::game::contents_replay_manager_members::FFXIVREPLAYHeader,
  #[doc = "source-name: NumChapters"]
  pub num_chapters: u16,
  pub __pad_1: [u8; 2],
  #[doc = "source-name: _chapters"]
  pub _chapters: [crate::native::client::game::contents_replay_manager_members::FFXIVREPLAYChapter; 64],
  pub __pad_2: [u8; 4],
  #[doc = "source-name: ContentTitle"]
  pub content_title: crate::native::client::system::string::Utf8String,
  pub __pad_3: [u8; 48],
  #[doc = "source-name: LocalContentId"]
  pub local_content_id: u64,
  pub __pad_4: [u8; 8],
  #[doc = "source-name: CharacterRecordingName"]
  pub character_recording_name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: ReplayTitle"]
  pub replay_title: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Unk530"]
  pub unk530: crate::native::client::system::string::Utf8String,
  pub __pad_5: [u8; 20],
  #[doc = "source-name: FateId"]
  pub fate_id: u16,
  pub __pad_6: [u8; 34],
  #[doc = "source-name: ZoneInitPacket"]
  pub zone_init_packet: crate::native::client::game::network::ZoneInitPacket,
  pub __pad_7: [u8; 204],
  #[doc = "source-name: PositionMs"]
  pub position_ms: f32,
  pub __pad_8: [u8; 4],
  #[doc = "source-name: PlaybackSpeed"]
  pub playback_speed: f32,
  pub __pad_9: [u8; 16],
  #[doc = "source-name: Level"]
  pub level: u16,
  #[doc = "source-name: Status"]
  pub status: crate::native::client::game::ContentsReplayStatus,
  #[doc = "source-name: PlaybackControls"]
  pub playback_controls: crate::native::client::game::ContentsReplayPlaybackControl,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ContentsReplayPlaybackControl(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentsReplayPlaybackControl {
  #[doc = "source-name: InPlayback"]
  pub const IN_PLAYBACK: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentsReplayPlaybackControl {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentsReplayPlaybackControl {
  #[doc = "source-name: Paused"]
  pub const PAUSED: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentsReplayPlaybackControl {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ContentsReplayStatus(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentsReplayStatus {
  #[doc = "source-name: CanRecord"]
  pub const CAN_RECORD: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentsReplayStatus {
  #[doc = "source-name: ContentStarted"]
  pub const CONTENT_STARTED: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentsReplayStatus {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentsReplayStatus {
  #[doc = "source-name: RecordingPackets"]
  pub const RECORDING_PACKETS: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentsReplayStatus {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct FFXIVREPLAYChapterType(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FFXIVREPLAYChapterType {
  #[doc = "source-name: ContentStart"]
  pub const CONTENT_START: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FFXIVREPLAYChapterType {
  #[doc = "source-name: Countdown"]
  pub const COUNTDOWN: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FFXIVREPLAYChapterType {
  #[doc = "source-name: EventCutscene"]
  pub const EVENT_CUTSCENE: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FFXIVREPLAYChapterType {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FFXIVREPLAYChapterType {
  #[doc = "source-name: StartRestart"]
  pub const START_RESTART: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FFXIVREPLAYChapterType {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ContentsReplayManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_fe68ae202a<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_fe68ae202a01>()?;
    __andromeda_prepared.revalidate(context)
  }
}