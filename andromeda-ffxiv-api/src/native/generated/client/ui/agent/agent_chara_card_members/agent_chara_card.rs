// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Activity {
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct Decoration {
  #[doc = "source-name: Type"]
  pub type_: crate::native::client::ui::agent::agent_chara_card_members::DecorationType,
  #[doc = "source-name: Unk1"]
  pub unk1: u8,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: IconId"]
  pub icon_id: u32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct DecorationType(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DecorationType {
  #[doc = "source-name: Accent"]
  pub const ACCENT: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DecorationType {
  #[doc = "source-name: Backing"]
  pub const BACKING: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DecorationType {
  #[doc = "source-name: Invalid"]
  pub const INVALID: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DecorationType {
  #[doc = "source-name: PatternOverlay"]
  pub const PATTERN_OVERLAY: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DecorationType {
  #[doc = "source-name: PlateFrame"]
  pub const PLATE_FRAME: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DecorationType {
  #[doc = "source-name: PortraitFrame"]
  pub const PORTRAIT_FRAME: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DecorationType {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct PlateDesign {
  #[doc = "source-name: BasePlate"]
  pub base_plate: u16,
  #[doc = "source-name: TopBorder"]
  pub top_border: u8,
  #[doc = "source-name: BottomBorder"]
  pub bottom_border: u8,
  #[doc = "source-name: NumDecorations"]
  pub num_decorations: u8,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: _decorations"]
  pub _decorations: [u16; 5]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Storage {
  #[doc = "source-name: Flag0"]
  pub flag0: u8,
  #[doc = "source-name: Flag1"]
  pub flag1: u8,
  #[doc = "source-name: Flag2"]
  pub flag2: u8,
  #[doc = "source-name: Flag3"]
  pub flag3: u8,
  #[doc = "source-name: EntityId"]
  pub entity_id: u32,
  #[doc = "source-name: AccountId"]
  pub account_id: u64,
  #[doc = "source-name: ContentId"]
  pub content_id: u64,
  #[doc = "source-name: IsNotCreated"]
  pub is_not_created: u8,
  #[doc = "source-name: WasResetDueToFantasia"]
  pub was_reset_due_to_fantasia: u8,
  #[doc = "source-name: CanEdit"]
  pub can_edit: u8,
  #[doc = "source-name: InvertPortraitPlacement"]
  pub invert_portrait_placement: u8,
  #[doc = "source-name: PlateDesign"]
  pub plate_design: crate::native::client::ui::agent::agent_chara_card_members::PlateDesign,
  #[doc = "source-name: NumPlayStyles"]
  pub num_play_styles: u8,
  #[doc = "source-name: _playStyles"]
  pub _play_styles: [u8; 6],
  pub __pad_0: [u8; 5],
  #[doc = "source-name: Unk38"]
  pub unk38: i64,
  #[doc = "source-name: Unk40"]
  pub unk40: i32,
  #[doc = "source-name: Unk44"]
  pub unk44: i32,
  #[doc = "source-name: Unk48"]
  pub unk48: i32,
  #[doc = "source-name: Unk4C"]
  pub unk4c: i32,
  #[doc = "source-name: ActiveHoursWeekdays"]
  pub active_hours_weekdays: u32,
  #[doc = "source-name: ActiveHoursWeekends"]
  pub active_hours_weekends: u32,
  #[doc = "source-name: BannerBg"]
  pub banner_bg: u16,
  #[doc = "source-name: BannerFrame"]
  pub banner_frame: u16,
  #[doc = "source-name: BannerDecoration"]
  pub banner_decoration: u16,
  pub __pad_1: [u8; 2],
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: WorldId"]
  pub world_id: u16,
  #[doc = "source-name: ClassJobId"]
  pub class_job_id: u8,
  #[doc = "source-name: GrandCompany"]
  pub grand_company: u8,
  #[doc = "source-name: GcRank"]
  pub gc_rank: u8,
  #[doc = "source-name: Sex"]
  pub sex: u8,
  #[doc = "source-name: PreferredClassJobId"]
  pub preferred_class_job_id: u8,
  pub __pad_2: [u8; 1],
  #[doc = "source-name: Level"]
  pub level: u16,
  #[doc = "source-name: TitleId"]
  pub title_id: u16,
  pub __pad_3: [u8; 4],
  #[doc = "source-name: FreeCompanyCrestData"]
  pub free_company_crest_data: crate::native::client::ui::agent::CrestData,
  #[doc = "source-name: FreeCompany"]
  pub free_company: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: SearchComment"]
  pub search_comment: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: SearchCommentRaw"]
  pub search_comment_raw: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: BannerBgIconId"]
  pub banner_bg_icon_id: u32,
  #[doc = "source-name: TopBorderIconId"]
  pub top_border_icon_id: u32,
  #[doc = "source-name: BottomBorderIconId"]
  pub bottom_border_icon_id: u32,
  #[doc = "source-name: Unk224"]
  pub unk224: u8,
  #[doc = "source-name: Unk225"]
  pub unk225: u8,
  #[doc = "source-name: Unk226"]
  pub unk226: u8,
  #[doc = "source-name: Unk227"]
  pub unk227: u8,
  pub __pad_4: [u8; 4],
  #[doc = "source-name: _decorations"]
  pub _decorations: [crate::native::client::ui::agent::agent_chara_card_members::Decoration; 5],
  pub __pad_5: [u8; 4],
  #[doc = "source-name: _activities"]
  pub _activities: [crate::native::client::ui::agent::agent_chara_card_members::Activity; 6],
  #[doc = "source-name: BannerFrameIconId"]
  pub banner_frame_icon_id: u32,
  #[doc = "source-name: BannerDecorationIconId"]
  pub banner_decoration_icon_id: u32,
  #[doc = "source-name: BackupPlateDesign"]
  pub backup_plate_design: crate::native::client::ui::agent::agent_chara_card_members::PlateDesign,
  #[doc = "source-name: BackupInvertPortraitPlacement"]
  pub backup_invert_portrait_placement: u8,
  pub __pad_6: [u8; 47],
  #[doc = "source-name: CharaView"]
  pub chara_view: crate::native::client::ui::misc::CharaViewPortrait,
  #[doc = "source-name: PortraitTexture"]
  pub portrait_texture: *mut crate::native::client::graphics::kernel::Texture,
  #[doc = "source-name: PortraitData"]
  pub portrait_data: crate::native::client::ui::misc::ExportedPortraitData,
  #[doc = "source-name: EditAddonId"]
  pub edit_addon_id: u32,
  #[doc = "source-name: SelectOkAddonId"]
  pub select_ok_addon_id: u32,
  #[doc = "source-name: InputSearchCommentAddonId"]
  pub input_search_comment_addon_id: u32,
  #[doc = "source-name: PermissionSettingAddonId"]
  pub permission_setting_addon_id: u32,
  pub __tail: [u8; 4]
}
