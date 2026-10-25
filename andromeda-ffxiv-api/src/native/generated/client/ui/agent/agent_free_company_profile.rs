// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentFreeCompanyProfile {
  pub __storage: [u8; 640]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompanyProfile {
  #[doc = "source-name: AgentInterface"]
  pub const AGENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AgentInterface"]
  pub unsafe fn agent_interface(&self) -> crate::native::client::ui::agent::AgentInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AGENT_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: AgentInterface"]
  pub unsafe fn set_agent_interface(&mut self, value: crate::native::client::ui::agent::AgentInterface) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::AGENT_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompanyProfile {
  #[doc = "source-name: Crest"]
  pub const CREST_OFFSET: usize = 72;
  #[doc = "source-name: Crest"]
  pub unsafe fn crest(&self) -> crate::native::client::ui::agent::CrestData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CREST_OFFSET).cast())
  }
  #[doc = "source-name: Crest"]
  pub unsafe fn set_crest(&mut self, value: crate::native::client::ui::agent::CrestData) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CREST_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompanyProfile {
  #[doc = "source-name: EstateName"]
  pub const ESTATE_NAME_OFFSET: usize = 528;
  #[doc = "source-name: EstateName"]
  pub unsafe fn estate_name(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ESTATE_NAME_OFFSET).cast())
  }
  #[doc = "source-name: EstateName"]
  pub unsafe fn set_estate_name(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ESTATE_NAME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompanyProfile {
  #[doc = "source-name: EstateZone"]
  pub const ESTATE_ZONE_OFFSET: usize = 84;
  #[doc = "source-name: EstateZone"]
  pub unsafe fn estate_zone(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ESTATE_ZONE_OFFSET).cast())
  }
  #[doc = "source-name: EstateZone"]
  pub unsafe fn set_estate_zone(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ESTATE_ZONE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompanyProfile {
  #[doc = "source-name: FoundationDate"]
  pub const FOUNDATION_DATE_OFFSET: usize = 92;
  #[doc = "source-name: FoundationDate"]
  pub unsafe fn foundation_date(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FOUNDATION_DATE_OFFSET).cast())
  }
  #[doc = "source-name: FoundationDate"]
  pub unsafe fn set_foundation_date(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FOUNDATION_DATE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompanyProfile {
  #[doc = "source-name: GrandCompany"]
  pub const GRAND_COMPANY_OFFSET: usize = 106;
  #[doc = "source-name: GrandCompany"]
  pub unsafe fn grand_company(&self) -> crate::native::client::ui::agent::GrandCompany {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GRAND_COMPANY_OFFSET).cast())
  }
  #[doc = "source-name: GrandCompany"]
  pub unsafe fn set_grand_company(&mut self, value: crate::native::client::ui::agent::GrandCompany) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GRAND_COMPANY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompanyProfile {
  #[doc = "source-name: Master"]
  pub const MASTER_OFFSET: usize = 320;
  #[doc = "source-name: Master"]
  pub unsafe fn master(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MASTER_OFFSET).cast())
  }
  #[doc = "source-name: Master"]
  pub unsafe fn set_master(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MASTER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompanyProfile {
  #[doc = "source-name: MemberCount"]
  pub const MEMBER_COUNT_OFFSET: usize = 96;
  #[doc = "source-name: MemberCount"]
  pub unsafe fn member_count(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MEMBER_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: MemberCount"]
  pub unsafe fn set_member_count(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MEMBER_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompanyProfile {
  #[doc = "source-name: MembersOnline"]
  pub const MEMBERS_ONLINE_OFFSET: usize = 98;
  #[doc = "source-name: MembersOnline"]
  pub unsafe fn members_online(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MEMBERS_ONLINE_OFFSET).cast())
  }
  #[doc = "source-name: MembersOnline"]
  pub unsafe fn set_members_online(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MEMBERS_ONLINE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompanyProfile {
  #[doc = "source-name: Name"]
  pub const NAME_OFFSET: usize = 112;
  #[doc = "source-name: Name"]
  pub unsafe fn name(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NAME_OFFSET).cast())
  }
  #[doc = "source-name: Name"]
  pub unsafe fn set_name(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NAME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompanyProfile {
  #[doc = "source-name: PlotNumber"]
  pub const PLOT_NUMBER_OFFSET: usize = 80;
  #[doc = "source-name: PlotNumber"]
  pub unsafe fn plot_number(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PLOT_NUMBER_OFFSET).cast())
  }
  #[doc = "source-name: PlotNumber"]
  pub unsafe fn set_plot_number(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PLOT_NUMBER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompanyProfile {
  #[doc = "source-name: Profile"]
  pub const PROFILE_OFFSET: usize = 100;
  #[doc = "source-name: Profile"]
  pub unsafe fn profile(&self) -> crate::native::client::ui::agent::agent_free_company_profile_members::FCProfile {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PROFILE_OFFSET).cast())
  }
  #[doc = "source-name: Profile"]
  pub unsafe fn set_profile(
    &mut self,
    value: crate::native::client::ui::agent::agent_free_company_profile_members::FCProfile
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PROFILE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompanyProfile {
  #[doc = "source-name: Rank"]
  pub const RANK_OFFSET: usize = 108;
  #[doc = "source-name: Rank"]
  pub unsafe fn rank(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RANK_OFFSET).cast())
  }
  #[doc = "source-name: Rank"]
  pub unsafe fn set_rank(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::RANK_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompanyProfile {
  #[doc = "source-name: Reputation"]
  pub const REPUTATION_OFFSET: usize = 109;
  #[doc = "source-name: Reputation"]
  pub unsafe fn reputation(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REPUTATION_OFFSET).cast())
  }
  #[doc = "source-name: Reputation"]
  pub unsafe fn set_reputation(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::REPUTATION_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompanyProfile {
  #[doc = "source-name: RequestId"]
  pub const REQUEST_ID_OFFSET: usize = 40;
  #[doc = "source-name: RequestId"]
  pub unsafe fn request_id(&self) -> i64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REQUEST_ID_OFFSET).cast())
  }
  #[doc = "source-name: RequestId"]
  pub unsafe fn set_request_id(&mut self, value: i64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::REQUEST_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompanyProfile {
  #[doc = "source-name: Slogan"]
  pub const SLOGAN_OFFSET: usize = 424;
  #[doc = "source-name: Slogan"]
  pub unsafe fn slogan(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SLOGAN_OFFSET).cast())
  }
  #[doc = "source-name: Slogan"]
  pub unsafe fn set_slogan(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SLOGAN_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompanyProfile {
  #[doc = "source-name: Tag"]
  pub const TAG_OFFSET: usize = 216;
  #[doc = "source-name: Tag"]
  pub unsafe fn tag(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TAG_OFFSET).cast())
  }
  #[doc = "source-name: Tag"]
  pub unsafe fn set_tag(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TAG_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompanyProfile {
  #[doc = "source-name: UnkId2"]
  pub const UNK_ID2_OFFSET: usize = 48;
  #[doc = "source-name: UnkId2"]
  pub unsafe fn unk_id2(&self) -> i64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_ID2_OFFSET).cast())
  }
  #[doc = "source-name: UnkId2"]
  pub unsafe fn set_unk_id2(&mut self, value: i64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_ID2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompanyProfile {
  #[doc = "source-name: UnkId3"]
  pub const UNK_ID3_OFFSET: usize = 56;
  #[doc = "source-name: UnkId3"]
  pub unsafe fn unk_id3(&self) -> i64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_ID3_OFFSET).cast())
  }
  #[doc = "source-name: UnkId3"]
  pub unsafe fn set_unk_id3(&mut self, value: i64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_ID3_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompanyProfile {
  #[doc = "source-name: UnkId4"]
  pub const UNK_ID4_OFFSET: usize = 64;
  #[doc = "source-name: UnkId4"]
  pub unsafe fn unk_id4(&self) -> i64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_ID4_OFFSET).cast())
  }
  #[doc = "source-name: UnkId4"]
  pub unsafe fn set_unk_id4(&mut self, value: i64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_ID4_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompanyProfile {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_free_company_profile_members::AgentFreeCompanyProfileVirtualTable
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_free_company_profile_members::AgentFreeCompanyProfileVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompanyProfile {
  #[doc = "source-name: WardNumber"]
  pub const WARD_NUMBER_OFFSET: usize = 82;
  #[doc = "source-name: WardNumber"]
  pub unsafe fn ward_number(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WARD_NUMBER_OFFSET).cast())
  }
  #[doc = "source-name: WardNumber"]
  pub unsafe fn set_ward_number(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::WARD_NUMBER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompanyProfile {
  #[doc = "source-name: World"]
  pub const WORLD_OFFSET: usize = 86;
  #[doc = "source-name: World"]
  pub unsafe fn world(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WORLD_OFFSET).cast())
  }
  #[doc = "source-name: World"]
  pub unsafe fn set_world(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::WORLD_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompanyProfile {
  #[doc = "source-name: AgentInterface.AddonId"]
  pub const BASE_AGENT_INTERFACE_ADDON_ID_OFFSET: usize = 32;
  #[doc = "source-name: AgentInterface.AddonId"]
  pub unsafe fn base_agent_interface_addon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_ADDON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompanyProfile {
  #[doc = "source-name: AgentInterface.AtkEventInterface"]
  pub const BASE_AGENT_INTERFACE_ATK_EVENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AgentInterface.AtkEventInterface"]
  pub unsafe fn base_agent_interface_atk_event_interface_ptr(
    &self
  ) -> *const crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_ATK_EVENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompanyProfile {
  #[doc = "source-name: AgentInterface.OpenerEventInterface"]
  pub const BASE_AGENT_INTERFACE_OPENER_EVENT_INTERFACE_OFFSET: usize = 24;
  #[doc = "source-name: AgentInterface.OpenerEventInterface"]
  pub unsafe fn base_agent_interface_opener_event_interface_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_OPENER_EVENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompanyProfile {
  #[doc = "source-name: AgentInterface.UIModuleInterface"]
  pub const BASE_AGENT_INTERFACE_UI_MODULE_INTERFACE_OFFSET: usize = 16;
  #[doc = "source-name: AgentInterface.UIModuleInterface"]
  pub unsafe fn base_agent_interface_ui_module_interface_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::UIModuleInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_UI_MODULE_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeCompanyProfile {
  #[doc = "source-name: AgentInterface.VirtualTable"]
  pub const BASE_AGENT_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AgentInterface.VirtualTable"]
  pub unsafe fn base_agent_interface_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::agent::agent_interface_members::AgentInterfaceVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CrestData {
  pub __storage: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrestData {
  #[doc = "source-name: Charge"]
  pub const CHARGE_OFFSET: usize = 0;
  #[doc = "source-name: Charge"]
  pub unsafe fn charge(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHARGE_OFFSET).cast())
  }
  #[doc = "source-name: Charge"]
  pub unsafe fn set_charge(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CHARGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrestData {
  #[doc = "source-name: Data"]
  pub const DATA_OFFSET: usize = 0;
  #[doc = "source-name: Data"]
  pub unsafe fn data(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DATA_OFFSET).cast())
  }
  #[doc = "source-name: Data"]
  pub unsafe fn set_data(&mut self, value: u64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrestData {
  #[doc = "source-name: OrdinaryTinctures"]
  pub const ORDINARY_TINCTURES_OFFSET: usize = 4;
  #[doc = "source-name: OrdinaryTinctures"]
  pub unsafe fn ordinary_tinctures(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ORDINARY_TINCTURES_OFFSET).cast())
  }
  #[doc = "source-name: OrdinaryTinctures"]
  pub unsafe fn set_ordinary_tinctures(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ORDINARY_TINCTURES_OFFSET).cast(),
      value
    );
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct GrandCompany(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GrandCompany {
  #[doc = "source-name: ImmortalFlames"]
  pub const IMMORTAL_FLAMES: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GrandCompany {
  #[doc = "source-name: Maelstrom"]
  pub const MAELSTROM: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GrandCompany {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GrandCompany {
  #[doc = "source-name: TwinAdder"]
  pub const TWIN_ADDER: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GrandCompany {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
