// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct NpcYellFlags(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NpcYellFlags {
  #[doc = "source-name: HideSpeakerName"]
  pub const HIDE_SPEAKER_NAME: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NpcYellFlags {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NpcYellFlags {
  #[doc = "source-name: SkipCloseChecks"]
  pub const SKIP_CLOSE_CHECKS: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NpcYellFlags {
  #[doc = "source-name: SkipRangeCheck"]
  pub const SKIP_RANGE_CHECK: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NpcYellFlags {
  #[doc = "source-name: SlotAvailable"]
  pub const SLOT_AVAILABLE: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NpcYellFlags {
  #[doc = "source-name: Unk20"]
  pub const UNK20: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NpcYellFlags {
  #[doc = "source-name: Unk4"]
  pub const UNK4: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NpcYellFlags {
  #[doc = "source-name: Unk40"]
  pub const UNK40: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NpcYellFlags {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct NpcYellInfo {
  #[doc = "source-name: NpcYellRowId"]
  pub npc_yell_row_id: u32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: ObjectId"]
  pub object_id: crate::native::client::game::object::GameObjectId,
  #[doc = "source-name: NameId"]
  pub name_id: u32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Message"]
  pub message: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: _messageParams"]
  pub _message_params: [u32; 4],
  #[doc = "source-name: Delay"]
  pub delay: f32,
  #[doc = "source-name: BalloonTime"]
  pub balloon_time: f32,
  #[doc = "source-name: BattleTalkTime"]
  pub battle_talk_time: f32,
  #[doc = "source-name: OutputType"]
  pub output_type: crate::native::client::game::ui::npc_yell_members::NpcYellOutputFlags,
  #[doc = "source-name: BattleTalkStyle"]
  pub battle_talk_style: u8,
  pub __pad_2: [u8; 2],
  #[doc = "source-name: BattleTalkImage"]
  pub battle_talk_image: u32,
  #[doc = "source-name: ParentBone"]
  pub parent_bone: u8,
  pub __pad_3: [u8; 1],
  #[doc = "source-name: Unk10E"]
  pub unk10e: u16,
  #[doc = "source-name: Flags"]
  pub flags: crate::native::client::game::ui::npc_yell_members::NpcYellFlags,
  pub __tail: [u8; 7]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct NpcYellOutputFlags(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NpcYellOutputFlags {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NpcYellOutputFlags {
  #[doc = "source-name: PrintToLog"]
  pub const PRINT_TO_LOG: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NpcYellOutputFlags {
  #[doc = "source-name: ShowBalloon"]
  pub const SHOW_BALLOON: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NpcYellOutputFlags {
  #[doc = "source-name: ShowBattleTalk"]
  pub const SHOW_BATTLE_TALK: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NpcYellOutputFlags {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct NpcYellSlot {
  #[doc = "source-name: ObjectId"]
  pub object_id: crate::native::client::game::object::GameObjectId,
  #[doc = "source-name: NpcYellRowId"]
  pub npc_yell_row_id: u32,
  #[doc = "source-name: NameId"]
  pub name_id: u32,
  #[doc = "source-name: _messageParams"]
  pub _message_params: [u32; 4],
  #[doc = "source-name: Delay"]
  pub delay: f32,
  #[doc = "source-name: Unk24"]
  pub unk24: u8,
  pub __tail: [u8; 3]
}
