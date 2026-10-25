// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct EntityRelationKind(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EntityRelationKind {
  #[doc = "source-name: AllianceMember"]
  pub const ALLIANCE_MEMBER: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EntityRelationKind {
  #[doc = "source-name: EngagedEnemy"]
  pub const ENGAGED_ENEMY: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EntityRelationKind {
  #[doc = "source-name: FriendlyNpc"]
  pub const FRIENDLY_NPC: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EntityRelationKind {
  #[doc = "source-name: LocalPlayer"]
  pub const LOCAL_PLAYER: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EntityRelationKind {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EntityRelationKind {
  #[doc = "source-name: OtherPlayer"]
  pub const OTHER_PLAYER: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EntityRelationKind {
  #[doc = "source-name: PartyMember"]
  pub const PARTY_MEMBER: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EntityRelationKind {
  #[doc = "source-name: PetOrCompanion"]
  pub const PET_OR_COMPANION: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EntityRelationKind {
  #[doc = "source-name: PetOrCompanionAlliance"]
  pub const PET_OR_COMPANION_ALLIANCE: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EntityRelationKind {
  #[doc = "source-name: PetOrCompanionOther"]
  pub const PET_OR_COMPANION_OTHER: Self = Self(11);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EntityRelationKind {
  #[doc = "source-name: PetOrCompanionParty"]
  pub const PET_OR_COMPANION_PARTY: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EntityRelationKind {
  #[doc = "source-name: UnengagedEnemy"]
  pub const UNENGAGED_ENEMY: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EntityRelationKind {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct LogInfo {
  #[doc = "source-name: Value"]
  pub value: u16
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LogMessageQueueItem {
  #[doc = "source-name: Parameters"]
  pub parameters: crate::native::std::StdDeque__ffxivclientstructs_ffxiv_component_text_textparameter,
  #[doc = "source-name: _sourceName"]
  pub _source_name: [u8; 256],
  #[doc = "source-name: _targetName"]
  pub _target_name: [u8; 256],
  #[doc = "source-name: LogMessageId"]
  pub log_message_id: u32,
  #[doc = "source-name: SourceKind"]
  pub source_kind: crate::native::client::ui::misc::EntityRelationKind,
  #[doc = "source-name: TargetKind"]
  pub target_kind: crate::native::client::ui::misc::EntityRelationKind,
  #[doc = "source-name: SourceSex"]
  pub source_sex: u8,
  #[doc = "source-name: TargetSex"]
  pub target_sex: u8,
  #[doc = "source-name: SourceObjStrId"]
  pub source_obj_str_id: u32,
  #[doc = "source-name: TargetObjStrId"]
  pub target_obj_str_id: u32,
  #[doc = "source-name: SourceToLocalPlayerYDelta"]
  pub source_to_local_player_y_delta: f32,
  #[doc = "source-name: SourceHomeWorld"]
  pub source_home_world: u16,
  #[doc = "source-name: TargetHomeWorld"]
  pub target_home_world: u16,
  #[doc = "source-name: SourceIsPlayer"]
  pub source_is_player: u8,
  #[doc = "source-name: TargetIsPlayer"]
  pub target_is_player: u8,
  pub __tail: [u8; 6]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LogMessageSource {
  #[doc = "source-name: ContentId"]
  pub content_id: u64,
  #[doc = "source-name: AccountId"]
  pub account_id: u64,
  #[doc = "source-name: LogMessageIndex"]
  pub log_message_index: i32,
  #[doc = "source-name: World"]
  pub world: i16,
  #[doc = "source-name: ChatType"]
  pub chat_type: i16
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureLogModule: by-value-address-copy-type:T:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureLogModule.AddonMessageSub
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct RaptureLogModule;
pub struct RaptureLogModuleView<'a> {
  bytes: &'a [u8]
}
impl<'a> RaptureLogModuleView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field AddonMessageSub3488 at source offset 13448; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureLogModule.cs
impl<'a> RaptureLogModuleView<'a> {
  pub fn addon_message_sub3488(
    &self
  ) -> Option<crate::native::client::ui::misc::rapture_log_module_members::AddonMessageSubBytes> {
    let bytes = self.bytes.get(13448..13448 + 42)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AtkFontCodeModule at source offset 256; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureLogModule.cs
impl<'a> RaptureLogModuleView<'a> {
  pub fn atk_font_code_module(&self) -> Option<*mut crate::native::component::gui::AtkFontCodeModule> {
    let bytes = self.bytes.get(256..256 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ExcelModuleInterface at source offset 240; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureLogModule.cs
impl<'a> RaptureLogModuleView<'a> {
  pub fn excel_module_interface(&self) -> Option<*mut crate::native::component::excel::ExcelModuleInterface> {
    let bytes = self.bytes.get(240..240 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LocalPlayerContentId at source offset 8; provenance: FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureLogModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureLogModuleView<'a> {
  pub fn local_player_content_id(&self) -> Option<u64> {
    let bytes = self.bytes.get(8..8 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LogKindSheet at source offset 1312; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureLogModule.cs
impl<'a> RaptureLogModuleView<'a> {
  pub fn log_kind_sheet(&self) -> Option<*mut crate::native::common::component::excel::ExcelSheet> {
    let bytes = self.bytes.get(1312..1312 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LogMessageCount at source offset 20; provenance: FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureLogModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureLogModuleView<'a> {
  pub fn log_message_count(&self) -> Option<i32> {
    let bytes = self.bytes.get(20..20 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LogMessageData at source offset 96; provenance: FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureLogModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureLogModuleView<'a> {
  pub fn log_message_data(&self) -> Option<crate::native::std::StdVector__byte> {
    let bytes = self.bytes.get(96..96 + 24)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LogMessageDataTerminator at source offset 128; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureLogModule.cs
impl<'a> RaptureLogModuleView<'a> {
  pub fn log_message_data_terminator(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(128..128 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LogMessageIndex at source offset 72; provenance: FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureLogModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureLogModuleView<'a> {
  pub fn log_message_index(&self) -> Option<crate::native::std::StdVector__int> {
    let bytes = self.bytes.get(72..72 + 24)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LogMessageQueue at source offset 13232; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureLogModule.cs
impl<'a> RaptureLogModuleView<'a> {
  pub fn log_message_queue(
    &self
  ) -> Option<crate::native::std::StdDeque__ffxivclientstructs_ffxiv_client_ui_misc_logmessagequeueitem> {
    let bytes = self.bytes.get(13232..13232 + 40)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LogMessageSheet at source offset 13272; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureLogModule.cs
impl<'a> RaptureLogModuleView<'a> {
  pub fn log_message_sheet(&self) -> Option<*mut crate::native::common::component::excel::ExcelSheet> {
    let bytes = self.bytes.get(13272..13272 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LogModule at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureLogModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureLogModuleView<'a> {
  pub fn log_module(&self) -> Option<crate::native::component::log::LogModule> {
    let bytes = self.bytes.get(0..0 + 128)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LogNameType at source offset 13300; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureLogModule.cs
impl<'a> RaptureLogModuleView<'a> {
  pub fn log_name_type(&self) -> Option<u8> {
    let bytes = self.bytes.get(13300..13300 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MsgSourceArray at source offset 13432; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureLogModule.cs
impl<'a> RaptureLogModuleView<'a> {
  pub fn msg_source_array(&self) -> Option<*mut crate::native::client::ui::misc::LogMessageSource> {
    let bytes = self.bytes.get(13432..13432 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MsgSourceArrayLength at source offset 13440; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureLogModule.cs
impl<'a> RaptureLogModuleView<'a> {
  pub fn msg_source_array_length(&self) -> Option<i32> {
    let bytes = self.bytes.get(13440..13440 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field RaptureTextModule at source offset 248; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureLogModule.cs
impl<'a> RaptureLogModuleView<'a> {
  pub fn rapture_text_module(&self) -> Option<*mut crate::native::client::ui::misc::RaptureTextModule> {
    let bytes = self.bytes.get(248..248 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UIModule at source offset 232; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureLogModule.cs
impl<'a> RaptureLogModuleView<'a> {
  pub fn ui_module(&self) -> Option<*mut crate::native::client::ui::UIModule> {
    let bytes = self.bytes.get(232..232 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Use12HourClock at source offset 13299; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureLogModule.cs
impl<'a> RaptureLogModuleView<'a> {
  pub fn use12_hour_clock(&self) -> Option<u8> {
    let bytes = self.bytes.get(13299..13299 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UseServerTime at source offset 13298; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureLogModule.cs
impl<'a> RaptureLogModuleView<'a> {
  pub fn use_server_time(&self) -> Option<u8> {
    let bytes = self.bytes.get(13298..13298 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field VirtualTable at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureLogModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureLogModuleView<'a> {
  pub fn virtual_table(
    &self
  ) -> Option<*mut crate::native::client::ui::misc::rapture_log_module_members::RaptureLogModuleVirtualTable> {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _chatTabIsPendingReload at source offset 13288; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureLogModule.cs
impl<'a> RaptureLogModuleView<'a> {
  pub fn _chat_tab_is_pending_reload(&self) -> Option<[u8; 4]> {
    let bytes = self.bytes.get(13288..13288 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _chatTabShouldDisplayTime at source offset 13293; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureLogModule.cs
impl<'a> RaptureLogModuleView<'a> {
  pub fn _chat_tab_should_display_time(&self) -> Option<[u8; 4]> {
    let bytes = self.bytes.get(13293..13293 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _chatTabs at source offset 1328; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureLogModule.cs
impl<'a> RaptureLogModuleView<'a> {
  pub fn _chat_tabs(&self) -> Option<[crate::native::client::ui::misc::RaptureLogModuleTab; 5]> {
    let bytes = self.bytes.get(1328..1328 + 11720)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _tempParseMessage at source offset 264; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureLogModule.cs
impl<'a> RaptureLogModuleView<'a> {
  pub fn _temp_parse_message(&self) -> Option<[crate::native::client::system::string::Utf8String; 10]> {
    let bytes = self.bytes.get(264..264 + 1040)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RaptureLogModuleTab {
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: VisibleLogLines"]
  pub visible_log_lines: crate::native::client::system::string::Utf8String,
  pub __tail: [u8; 2136]
}
