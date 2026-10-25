// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct InstanceContentTextClipData {
  #[doc = "source-name: Id"]
  pub id: u16,
  #[doc = "source-name: StartFrame"]
  pub start_frame: u16,
  #[doc = "source-name: FrameCount"]
  pub frame_count: u16,
  pub __pad_0: [u8; 6],
  #[doc = "source-name: DisplayMode"]
  pub display_mode:
    crate::native::client::system::scheduler::clip::instance_content_text_clip_members::InstanceContentTextDisplayMode,
  #[doc = "source-name: RowId"]
  pub row_id: u32,
  #[doc = "source-name: BNpcNameRowId"]
  pub b_npc_name_row_id: u32,
  #[doc = "source-name: Duration"]
  pub duration: f32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct InstanceContentTextDisplayMode(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentTextDisplayMode {
  #[doc = "source-name: BattleTalkImage"]
  pub const BATTLE_TALK_IMAGE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentTextDisplayMode {
  #[doc = "source-name: TalkSubtitle"]
  pub const TALK_SUBTITLE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentTextDisplayMode {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}
