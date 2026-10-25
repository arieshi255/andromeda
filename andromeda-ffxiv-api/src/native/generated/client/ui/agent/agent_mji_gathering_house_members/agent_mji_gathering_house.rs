// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentData {
  #[doc = "source-name: Owner"]
  pub owner: *mut crate::native::client::ui::agent::AgentMJIGatheringHouse,
  pub __pad_0: [u8; 48],
  #[doc = "source-name: Expeditions"]
  pub expeditions:
    crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentmjigatheringhouse_expeditiondata,
  #[doc = "source-name: ExpeditionDescs"]
  pub expedition_descs:
    crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentmjigatheringhouse_expeditiondesc,
  #[doc = "source-name: ExpeditionItems"]
  pub expedition_items:
    crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentmjigatheringhouse_expeditionitem,
  #[doc = "source-name: Resources"]
  pub resources:
    crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentmjigatheringhouse_resource,
  #[doc = "source-name: ItemsPendingIconUpdate"]
  pub items_pending_icon_update: crate::native::std::StdVector__uint,
  #[doc = "source-name: Initialized"]
  pub initialized: u8,
  pub __tail: [u8; 7]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Confirmation(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Confirmation {
  #[doc = "source-name: Change"]
  pub const CHANGE: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Confirmation {
  #[doc = "source-name: ChangeExtend"]
  pub const CHANGE_EXTEND: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Confirmation {
  #[doc = "source-name: Extend"]
  pub const EXTEND: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Confirmation {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Confirmation {
  #[doc = "source-name: Start"]
  pub const START: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Confirmation {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ExpeditionData {
  #[doc = "source-name: ExpeditionId"]
  pub expedition_id: u8,
  pub __pad_0: [u8; 7],
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: _normalItemIds"]
  pub _normal_item_ids: [u32; 20],
  #[doc = "source-name: _normalIconIds"]
  pub _normal_icon_ids: [u32; 20],
  #[doc = "source-name: NumNormalItems"]
  pub num_normal_items: u8,
  pub __pad_1: [u8; 3],
  #[doc = "source-name: RareItemId"]
  pub rare_item_id: u32,
  #[doc = "source-name: RareIconId"]
  pub rare_icon_id: u32,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct ExpeditionDesc {
  #[doc = "source-name: ExpeditionId"]
  pub expedition_id: u8,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: RarePouchId"]
  pub rare_pouch_id: u8,
  pub __pad_1: [u8; 3],
  #[doc = "source-name: NameId"]
  pub name_id: u16
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct ExpeditionItem {
  #[doc = "source-name: ExpeditionId"]
  pub expedition_id: u16,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: PouchId"]
  pub pouch_id: u8,
  #[doc = "source-name: u5"]
  pub u5: u8
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct Resource {
  #[doc = "source-name: PouchId"]
  pub pouch_id: u16,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: IconId"]
  pub icon_id: u32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct StringsData {
  #[doc = "source-name: ConfirmText"]
  pub confirm_text: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: _finishTimeText"]
  pub _finish_time_text: [crate::native::client::system::string::Utf8String; 2]
}
