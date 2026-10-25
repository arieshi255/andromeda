// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GuildleveAssignmentEventHandler {
  pub __storage: [u8; 1896]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: AssignmentLists"]
  pub const ASSIGNMENT_LISTS_OFFSET: usize = 1728;
  #[doc = "source-name: AssignmentLists"]
  pub unsafe fn assignment_lists(&self) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_event_guildleveassignmenteventhandler_guildleveassignmentcategorylist{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ASSIGNMENT_LISTS_OFFSET).cast())
  }
  #[doc = "source-name: AssignmentLists"]
  pub unsafe fn set_assignment_lists(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_event_guildleveassignmenteventhandler_guildleveassignmentcategorylist
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ASSIGNMENT_LISTS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: AssignmentTalk"]
  pub const ASSIGNMENT_TALK_OFFSET: usize = 876;
  #[doc = "source-name: AssignmentTalk"]
  pub unsafe fn assignment_talk(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ASSIGNMENT_TALK_OFFSET).cast())
  }
  #[doc = "source-name: AssignmentTalk"]
  pub unsafe fn set_assignment_talk(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ASSIGNMENT_TALK_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: AssignmentTalkRow"]
  pub const ASSIGNMENT_TALK_ROW_OFFSET: usize = 896;
  #[doc = "source-name: AssignmentTalkRow"]
  pub unsafe fn assignment_talk_row(&self) -> isize {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ASSIGNMENT_TALK_ROW_OFFSET).cast())
  }
  #[doc = "source-name: AssignmentTalkRow"]
  pub unsafe fn set_assignment_talk_row(&mut self, value: isize) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ASSIGNMENT_TALK_ROW_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: CurrentLeveType"]
  pub const CURRENT_LEVE_TYPE_OFFSET: usize = 832;
  #[doc = "source-name: CurrentLeveType"]
  pub unsafe fn current_leve_type(
    &self
  ) -> crate::native::client::game::event::guildleve_assignment_event_handler_members::GuildleveType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_LEVE_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: CurrentLeveType"]
  pub unsafe fn set_current_leve_type(
    &mut self,
    value: crate::native::client::game::event::guildleve_assignment_event_handler_members::GuildleveType
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_LEVE_TYPE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: DifficultyLabels"]
  pub const DIFFICULTY_LABELS_OFFSET: usize = 1856;
  #[doc = "source-name: DifficultyLabels"]
  pub unsafe fn difficulty_labels(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_system_string_utf8string {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DIFFICULTY_LABELS_OFFSET).cast())
  }
  #[doc = "source-name: DifficultyLabels"]
  pub unsafe fn set_difficulty_labels(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_system_string_utf8string
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DIFFICULTY_LABELS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: EventIconTypeRow"]
  pub const EVENT_ICON_TYPE_ROW_OFFSET: usize = 904;
  #[doc = "source-name: EventIconTypeRow"]
  pub unsafe fn event_icon_type_row(&self) -> isize {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVENT_ICON_TYPE_ROW_OFFSET).cast())
  }
  #[doc = "source-name: EventIconTypeRow"]
  pub unsafe fn set_event_icon_type_row(&mut self, value: isize) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EVENT_ICON_TYPE_ROW_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: LuaEventHandler"]
  pub const LUA_EVENT_HANDLER_OFFSET: usize = 0;
  #[doc = "source-name: LuaEventHandler"]
  pub unsafe fn lua_event_handler(&self) -> crate::native::client::game::event::LuaEventHandler {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LUA_EVENT_HANDLER_OFFSET).cast())
  }
  #[doc = "source-name: LuaEventHandler"]
  pub unsafe fn set_lua_event_handler(&mut self, value: crate::native::client::game::event::LuaEventHandler) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LUA_EVENT_HANDLER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: PackedBool12"]
  pub const PACKED_BOOL12_OFFSET: usize = 890;
  #[doc = "source-name: PackedBool12"]
  pub unsafe fn packed_bool12(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PACKED_BOOL12_OFFSET).cast())
  }
  #[doc = "source-name: PackedBool12"]
  pub unsafe fn set_packed_bool12(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PACKED_BOOL12_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: PendingLeveCursor"]
  pub const PENDING_LEVE_CURSOR_OFFSET: usize = 1792;
  #[doc = "source-name: PendingLeveCursor"]
  pub unsafe fn pending_leve_cursor(&self) -> i64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PENDING_LEVE_CURSOR_OFFSET).cast())
  }
  #[doc = "source-name: PendingLeveCursor"]
  pub unsafe fn set_pending_leve_cursor(&mut self, value: i64) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PENDING_LEVE_CURSOR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: PendingLeveIds"]
  pub const PENDING_LEVE_IDS_OFFSET: usize = 1768;
  #[doc = "source-name: PendingLeveIds"]
  pub unsafe fn pending_leve_ids(&self) -> crate::native::std::StdVector__ushort {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PENDING_LEVE_IDS_OFFSET).cast())
  }
  #[doc = "source-name: PendingLeveIds"]
  pub unsafe fn set_pending_leve_ids(&mut self, value: crate::native::std::StdVector__ushort) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PENDING_LEVE_IDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: PendingSheet"]
  pub const PENDING_SHEET_OFFSET: usize = 1800;
  #[doc = "source-name: PendingSheet"]
  pub unsafe fn pending_sheet(&self) -> *mut crate::native::common::component::excel::ExcelSheet {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PENDING_SHEET_OFFSET).cast())
  }
  #[doc = "source-name: PendingSheet"]
  pub unsafe fn set_pending_sheet(&mut self, value: *mut crate::native::common::component::excel::ExcelSheet) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PENDING_SHEET_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: Quest0"]
  pub const QUEST0_OFFSET: usize = 880;
  #[doc = "source-name: Quest0"]
  pub unsafe fn quest0(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::QUEST0_OFFSET).cast())
  }
  #[doc = "source-name: Quest0"]
  pub unsafe fn set_quest0(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::QUEST0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: Quest1"]
  pub const QUEST1_OFFSET: usize = 884;
  #[doc = "source-name: Quest1"]
  pub unsafe fn quest1(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::QUEST1_OFFSET).cast())
  }
  #[doc = "source-name: Quest1"]
  pub unsafe fn set_quest1(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::QUEST1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: RequiredGrandCompanyRank"]
  pub const REQUIRED_GRAND_COMPANY_RANK_OFFSET: usize = 889;
  #[doc = "source-name: RequiredGrandCompanyRank"]
  pub unsafe fn required_grand_company_rank(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::REQUIRED_GRAND_COMPANY_RANK_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: RequiredGrandCompanyRank"]
  pub unsafe fn set_required_grand_company_rank(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::REQUIRED_GRAND_COMPANY_RANK_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: RewardItemMap"]
  pub const REWARD_ITEM_MAP_OFFSET: usize = 1840;
  #[doc = "source-name: RewardItemMap"]
  pub unsafe fn reward_item_map(&self) -> crate::native::std::StdMap__ushort__uint {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REWARD_ITEM_MAP_OFFSET).cast())
  }
  #[doc = "source-name: RewardItemMap"]
  pub unsafe fn set_reward_item_map(&mut self, value: crate::native::std::StdMap__ushort__uint) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::REWARD_ITEM_MAP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: RewardLeveIds"]
  pub const REWARD_LEVE_IDS_OFFSET: usize = 1816;
  #[doc = "source-name: RewardLeveIds"]
  pub unsafe fn reward_leve_ids(&self) -> crate::native::std::StdVector__uint {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REWARD_LEVE_IDS_OFFSET).cast())
  }
  #[doc = "source-name: RewardLeveIds"]
  pub unsafe fn set_reward_leve_ids(&mut self, value: crate::native::std::StdVector__uint) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::REWARD_LEVE_IDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: SelectedCraftLeveRow"]
  pub const SELECTED_CRAFT_LEVE_ROW_OFFSET: usize = 912;
  #[doc = "source-name: SelectedCraftLeveRow"]
  pub unsafe fn selected_craft_leve_row(&self) -> isize {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_CRAFT_LEVE_ROW_OFFSET).cast())
  }
  #[doc = "source-name: SelectedCraftLeveRow"]
  pub unsafe fn set_selected_craft_leve_row(&mut self, value: isize) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECTED_CRAFT_LEVE_ROW_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: SelectedGatheringLeveId"]
  pub const SELECTED_GATHERING_LEVE_ID_OFFSET: usize = 1712;
  #[doc = "source-name: SelectedGatheringLeveId"]
  pub unsafe fn selected_gathering_leve_id(&self) -> u16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SELECTED_GATHERING_LEVE_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SelectedGatheringLeveId"]
  pub unsafe fn set_selected_gathering_leve_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECTED_GATHERING_LEVE_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: SelectedGatheringLeveRow"]
  pub const SELECTED_GATHERING_LEVE_ROW_OFFSET: usize = 1704;
  #[doc = "source-name: SelectedGatheringLeveRow"]
  pub unsafe fn selected_gathering_leve_row(&self) -> isize {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SELECTED_GATHERING_LEVE_ROW_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SelectedGatheringLeveRow"]
  pub unsafe fn set_selected_gathering_leve_row(&mut self, value: isize) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECTED_GATHERING_LEVE_ROW_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: SelectedLeveEntry"]
  pub const SELECTED_LEVE_ENTRY_OFFSET: usize = 1720;
  #[doc = "source-name: SelectedLeveEntry"]
  pub unsafe fn selected_leve_entry(
    &self
  ) -> *mut crate::native::client::game::event::guildleve_assignment_event_handler_members::GuildleveAssignmentLeve {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_LEVE_ENTRY_OFFSET).cast())
  }
  #[doc = "source-name: SelectedLeveEntry"]
  pub unsafe fn set_selected_leve_entry(
    &mut self,
    value: *mut crate::native::client::game::event::guildleve_assignment_event_handler_members::GuildleveAssignmentLeve
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_LEVE_ENTRY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: SelectedLeveId"]
  pub const SELECTED_LEVE_ID_OFFSET: usize = 1714;
  #[doc = "source-name: SelectedLeveId"]
  pub unsafe fn selected_leve_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_LEVE_ID_OFFSET).cast())
  }
  #[doc = "source-name: SelectedLeveId"]
  pub unsafe fn set_selected_leve_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_LEVE_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: SheetWaiter"]
  pub const SHEET_WAITER_OFFSET: usize = 1808;
  #[doc = "source-name: SheetWaiter"]
  pub unsafe fn sheet_waiter(&self) -> *mut crate::native::common::component::excel::ExcelSheetWaiter {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHEET_WAITER_OFFSET).cast())
  }
  #[doc = "source-name: SheetWaiter"]
  pub unsafe fn set_sheet_waiter(&mut self, value: *mut crate::native::common::component::excel::ExcelSheetWaiter) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SHEET_WAITER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: Type"]
  pub const TYPE__OFFSET: usize = 728;
  #[doc = "source-name: Type"]
  pub unsafe fn type_(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TYPE__OFFSET).cast())
  }
  #[doc = "source-name: Type"]
  pub unsafe fn set_type_(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TYPE__OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: TypeStringOffset"]
  pub const TYPE_STRING_OFFSET_OFFSET: usize = 872;
  #[doc = "source-name: TypeStringOffset"]
  pub unsafe fn type_string_offset(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TYPE_STRING_OFFSET_OFFSET).cast())
  }
  #[doc = "source-name: TypeStringOffset"]
  pub unsafe fn set_type_string_offset(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TYPE_STRING_OFFSET_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: Unk398"]
  pub const UNK398_OFFSET: usize = 920;
  #[doc = "source-name: Unk398"]
  pub unsafe fn unk398(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK398_OFFSET).cast())
  }
  #[doc = "source-name: Unk398"]
  pub unsafe fn set_unk398(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK398_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: Unk6A0"]
  pub const UNK6A0_OFFSET: usize = 1696;
  #[doc = "source-name: Unk6A0"]
  pub unsafe fn unk6a0(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK6A0_OFFSET).cast())
  }
  #[doc = "source-name: Unk6A0"]
  pub unsafe fn set_unk6a0(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK6A0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: Unk6B4"]
  pub const UNK6B4_OFFSET: usize = 1716;
  #[doc = "source-name: Unk6B4"]
  pub unsafe fn unk6b4(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK6B4_OFFSET).cast())
  }
  #[doc = "source-name: Unk6B4"]
  pub unsafe fn set_unk6b4(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK6B4_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: Unk758"]
  pub const UNK758_OFFSET: usize = 1880;
  #[doc = "source-name: Unk758"]
  pub unsafe fn unk758(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK758_OFFSET).cast())
  }
  #[doc = "source-name: Unk758"]
  pub unsafe fn set_unk758(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK758_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: Unk75C"]
  pub const UNK75C_OFFSET: usize = 1884;
  #[doc = "source-name: Unk75C"]
  pub unsafe fn unk75c(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK75C_OFFSET).cast())
  }
  #[doc = "source-name: Unk75C"]
  pub unsafe fn set_unk75c(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK75C_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: Unk75D"]
  pub const UNK75D_OFFSET: usize = 1885;
  #[doc = "source-name: Unk75D"]
  pub unsafe fn unk75d(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK75D_OFFSET).cast())
  }
  #[doc = "source-name: Unk75D"]
  pub unsafe fn set_unk75d(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK75D_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: Unknown0"]
  pub const UNKNOWN0_OFFSET: usize = 888;
  #[doc = "source-name: Unknown0"]
  pub unsafe fn unknown0(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN0_OFFSET).cast())
  }
  #[doc = "source-name: Unknown0"]
  pub unsafe fn set_unknown0(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::game::event::guildleve_assignment_event_handler_members::GuildleveAssignmentEventHandlerVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::event::guildleve_assignment_event_handler_members::GuildleveAssignmentEventHandlerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: _categorySelection"]
  pub const _CATEGORY_SELECTION_OFFSET: usize = 836;
  #[doc = "source-name: _categorySelection"]
  pub unsafe fn _category_selection(&self) -> [i32; 6] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_CATEGORY_SELECTION_OFFSET).cast())
  }
  #[doc = "source-name: _categorySelection"]
  pub unsafe fn set__category_selection(&mut self, value: [i32; 6]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_CATEGORY_SELECTION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: _listLeveId"]
  pub const _LIST_LEVE_ID_OFFSET: usize = 860;
  #[doc = "source-name: _listLeveId"]
  pub unsafe fn _list_leve_id(&self) -> [u16; 6] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_LIST_LEVE_ID_OFFSET).cast())
  }
  #[doc = "source-name: _listLeveId"]
  pub unsafe fn set__list_leve_id(&mut self, value: [u16; 6]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_LIST_LEVE_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: _rewardItems"]
  pub const _REWARD_ITEMS_OFFSET: usize = 928;
  #[doc = "source-name: _rewardItems"]
  pub unsafe fn _reward_items(
    &self
  ) -> [crate::native::client::game::event::guildleve_assignment_event_handler_members::RewardItem; 4] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_REWARD_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: _rewardItems"]
  pub unsafe fn set__reward_items(
    &mut self,
    value: [crate::native::client::game::event::guildleve_assignment_event_handler_members::RewardItem; 4]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_REWARD_ITEMS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: LuaEventHandler.CustomDefineSheet"]
  pub const BASE_LUA_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_OFFSET: usize = 192;
  #[doc = "source-name: LuaEventHandler.CustomDefineSheet"]
  pub unsafe fn base_lua_event_handler_custom_define_sheet_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: LuaEventHandler.CustomDefineSheetName"]
  pub const BASE_LUA_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_NAME_OFFSET: usize = 200;
  #[doc = "source-name: LuaEventHandler.CustomDefineSheetName"]
  pub unsafe fn base_lua_event_handler_custom_define_sheet_name_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_NAME_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: LuaEventHandler.CustomDefineSheetRowCount"]
  pub const BASE_LUA_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_ROW_COUNT_OFFSET: usize = 328;
  #[doc = "source-name: LuaEventHandler.CustomDefineSheetRowCount"]
  pub unsafe fn base_lua_event_handler_custom_define_sheet_row_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_ROW_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: LuaEventHandler.CustomDefineSheetWaiter"]
  pub const BASE_LUA_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_WAITER_OFFSET: usize = 184;
  #[doc = "source-name: LuaEventHandler.CustomDefineSheetWaiter"]
  pub unsafe fn base_lua_event_handler_custom_define_sheet_waiter_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheetWaiter {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_WAITER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: LuaEventHandler.EventGameObject"]
  pub const BASE_LUA_EVENT_HANDLER_EVENT_GAME_OBJECT_OFFSET: usize = 112;
  #[doc = "source-name: LuaEventHandler.EventGameObject"]
  pub unsafe fn base_lua_event_handler_event_game_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_EVENT_GAME_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: LuaEventHandler.EventHandler"]
  pub const BASE_LUA_EVENT_HANDLER_EVENT_HANDLER_OFFSET: usize = 0;
  #[doc = "source-name: LuaEventHandler.EventHandler"]
  pub unsafe fn base_lua_event_handler_event_handler_ptr(
    &self
  ) -> *const crate::native::client::game::event::EventHandler {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_EVENT_HANDLER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: LuaEventHandler.EventObjects"]
  pub const BASE_LUA_EVENT_HANDLER_EVENT_OBJECTS_OFFSET: usize = 8;
  #[doc = "source-name: LuaEventHandler.EventObjects"]  pub unsafe fn base_lua_event_handler_event_objects_ptr(&self) -> *const crate::native::std::StdSet__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_object_gameobject{
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_EVENT_OBJECTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: LuaEventHandler.EventParam"]
  pub const BASE_LUA_EVENT_HANDLER_EVENT_PARAM_OFFSET: usize = 104;
  #[doc = "source-name: LuaEventHandler.EventParam"]
  pub unsafe fn base_lua_event_handler_event_param_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_EVENT_PARAM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: LuaEventHandler.EventSceneModule"]
  pub const BASE_LUA_EVENT_HANDLER_EVENT_SCENE_MODULE_OFFSET: usize = 24;
  #[doc = "source-name: LuaEventHandler.EventSceneModule"]
  pub unsafe fn base_lua_event_handler_event_scene_module_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::EventSceneModule {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_EVENT_SCENE_MODULE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: LuaEventHandler.EventType"]
  pub const BASE_LUA_EVENT_HANDLER_EVENT_TYPE_OFFSET: usize = 100;
  #[doc = "source-name: LuaEventHandler.EventType"]
  pub unsafe fn base_lua_event_handler_event_type_ptr(&self) -> *const crate::native::client::game::event::EventType {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_EVENT_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: LuaEventHandler.IconId"]
  pub const BASE_LUA_EVENT_HANDLER_ICON_ID_OFFSET: usize = 92;
  #[doc = "source-name: LuaEventHandler.IconId"]
  pub unsafe fn base_lua_event_handler_icon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_ICON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: LuaEventHandler.Info"]
  pub const BASE_LUA_EVENT_HANDLER_INFO_OFFSET: usize = 32;
  #[doc = "source-name: LuaEventHandler.Info"]
  pub unsafe fn base_lua_event_handler_info_ptr(&self) -> *const crate::native::client::game::event::EventHandlerInfo {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_INFO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: LuaEventHandler.LuaClass"]
  pub const BASE_LUA_EVENT_HANDLER_LUA_CLASS_OFFSET: usize = 488;
  #[doc = "source-name: LuaEventHandler.LuaClass"]
  pub unsafe fn base_lua_event_handler_lua_class_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_LUA_CLASS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: LuaEventHandler.LuaKey"]
  pub const BASE_LUA_EVENT_HANDLER_LUA_KEY_OFFSET: usize = 592;
  #[doc = "source-name: LuaEventHandler.LuaKey"]
  pub unsafe fn base_lua_event_handler_lua_key_ptr(&self) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_LUA_KEY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: LuaEventHandler.LuaScriptLoader"]
  pub const BASE_LUA_EVENT_HANDLER_LUA_SCRIPT_LOADER_OFFSET: usize = 448;
  #[doc = "source-name: LuaEventHandler.LuaScriptLoader"]  pub unsafe fn base_lua_event_handler_lua_script_loader_ptr(&self) -> *const crate::native::client::game::event::LuaScriptLoader__ffxivclientstructs_ffxiv_client_game_event_luaeventhandler{
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_LUA_SCRIPT_LOADER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: LuaEventHandler.LuaScriptVersion"]
  pub const BASE_LUA_EVENT_HANDLER_LUA_SCRIPT_VERSION_OFFSET: usize = 720;
  #[doc = "source-name: LuaEventHandler.LuaScriptVersion"]
  pub unsafe fn base_lua_event_handler_lua_script_version_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_LUA_SCRIPT_VERSION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: LuaEventHandler.LuaState"]
  pub const BASE_LUA_EVENT_HANDLER_LUA_STATE_OFFSET: usize = 440;
  #[doc = "source-name: LuaEventHandler.LuaState"]
  pub unsafe fn base_lua_event_handler_lua_state_ptr(&self) -> *const *mut crate::native::common::lua::LuaState {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_LUA_STATE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: LuaEventHandler.LuaStatus"]
  pub const BASE_LUA_EVENT_HANDLER_LUA_STATUS_OFFSET: usize = 148;
  #[doc = "source-name: LuaEventHandler.LuaStatus"]
  pub unsafe fn base_lua_event_handler_lua_status_ptr(&self) -> *const crate::native::common::lua::LuaStatus {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_LUA_STATUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: LuaEventHandler.LuaTexts"]
  pub const BASE_LUA_EVENT_HANDLER_LUA_TEXTS_OFFSET: usize = 696;
  #[doc = "source-name: LuaEventHandler.LuaTexts"]
  pub unsafe fn base_lua_event_handler_lua_texts_ptr(
    &self
  ) -> *const crate::native::std::StdMap__uint__ffxivclientstructs_ffxiv_client_game_event_luaeventhandlerluatext {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_LUA_TEXTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: LuaEventHandler.LuaThread"]
  pub const BASE_LUA_EVENT_HANDLER_LUA_THREAD_OFFSET: usize = 712;
  #[doc = "source-name: LuaEventHandler.LuaThread"]
  pub unsafe fn base_lua_event_handler_lua_thread_ptr(&self) -> *const *mut crate::native::common::lua::LuaThread {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_LUA_THREAD_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: LuaEventHandler.Scene"]
  pub const BASE_LUA_EVENT_HANDLER_SCENE_OFFSET: usize = 120;
  #[doc = "source-name: LuaEventHandler.Scene"]
  pub unsafe fn base_lua_event_handler_scene_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_SCENE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: LuaEventHandler.SceneFlags"]
  pub const BASE_LUA_EVENT_HANDLER_SCENE_FLAGS_OFFSET: usize = 136;
  #[doc = "source-name: LuaEventHandler.SceneFlags"]
  pub unsafe fn base_lua_event_handler_scene_flags_ptr(&self) -> *const crate::native::client::game::event::SceneFlag {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_SCENE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: LuaEventHandler.SceneGameObject"]
  pub const BASE_LUA_EVENT_HANDLER_SCENE_GAME_OBJECT_OFFSET: usize = 128;
  #[doc = "source-name: LuaEventHandler.SceneGameObject"]
  pub unsafe fn base_lua_event_handler_scene_game_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_SCENE_GAME_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveAssignmentEventHandler {
  #[doc = "source-name: LuaEventHandler.VirtualTable"]
  pub const BASE_LUA_EVENT_HANDLER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: LuaEventHandler.VirtualTable"]
  pub unsafe fn base_lua_event_handler_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::lua_event_handler_members::LuaEventHandlerVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
