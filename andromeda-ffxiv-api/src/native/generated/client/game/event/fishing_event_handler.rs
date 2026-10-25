// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct FishingBaitFlags(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingBaitFlags {
  #[doc = "source-name: AmbitiousLure"]
  pub const AMBITIOUS_LURE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingBaitFlags {
  #[doc = "source-name: ModestLure"]
  pub const MODEST_LURE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingBaitFlags {
  #[doc = "source-name: Mooch"]
  pub const MOOCH: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingBaitFlags {
  #[doc = "source-name: Normal"]
  pub const NORMAL: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingBaitFlags {
  #[doc = "source-name: Swimbait"]
  pub const SWIMBAIT: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingBaitFlags {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct FishingEventHandler {
  pub __storage: [u8; 560]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: AtkEventInterface"]
  pub const ATK_EVENT_INTERFACE_OFFSET: usize = 440;
  #[doc = "source-name: AtkEventInterface"]
  pub unsafe fn atk_event_interface(
    &self
  ) -> crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_EVENT_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: AtkEventInterface"]
  pub unsafe fn set_atk_event_interface(
    &mut self,
    value: crate::native::component::gui::atk_module_interface_members::AtkEventInterface
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_EVENT_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: CanFish"]
  pub const CAN_FISH_OFFSET: usize = 464;
  #[doc = "source-name: CanFish"]
  pub unsafe fn can_fish(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAN_FISH_OFFSET).cast())
  }
  #[doc = "source-name: CanFish"]
  pub unsafe fn set_can_fish(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CAN_FISH_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: CanIdenticalCastPreviousCatch"]
  pub const CAN_IDENTICAL_CAST_PREVIOUS_CATCH_OFFSET: usize = 469;
  #[doc = "source-name: CanIdenticalCastPreviousCatch"]
  pub unsafe fn can_identical_cast_previous_catch(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CAN_IDENTICAL_CAST_PREVIOUS_CATCH_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CanIdenticalCastPreviousCatch"]
  pub unsafe fn set_can_identical_cast_previous_catch(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CAN_IDENTICAL_CAST_PREVIOUS_CATCH_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: CanMooch2PreviousCatch"]
  pub const CAN_MOOCH2_PREVIOUS_CATCH_OFFSET: usize = 466;
  #[doc = "source-name: CanMooch2PreviousCatch"]
  pub unsafe fn can_mooch2_previous_catch(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CAN_MOOCH2_PREVIOUS_CATCH_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CanMooch2PreviousCatch"]
  pub unsafe fn set_can_mooch2_previous_catch(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CAN_MOOCH2_PREVIOUS_CATCH_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: CanMoochPreviousCatch"]
  pub const CAN_MOOCH_PREVIOUS_CATCH_OFFSET: usize = 465;
  #[doc = "source-name: CanMoochPreviousCatch"]
  pub unsafe fn can_mooch_previous_catch(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CAN_MOOCH_PREVIOUS_CATCH_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CanMoochPreviousCatch"]
  pub unsafe fn set_can_mooch_previous_catch(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CAN_MOOCH_PREVIOUS_CATCH_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: CanReleasePreviousCatch"]
  pub const CAN_RELEASE_PREVIOUS_CATCH_OFFSET: usize = 467;
  #[doc = "source-name: CanReleasePreviousCatch"]
  pub unsafe fn can_release_previous_catch(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CAN_RELEASE_PREVIOUS_CATCH_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CanReleasePreviousCatch"]
  pub unsafe fn set_can_release_previous_catch(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CAN_RELEASE_PREVIOUS_CATCH_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: CanSurfaceSlapPreviousCatch"]
  pub const CAN_SURFACE_SLAP_PREVIOUS_CATCH_OFFSET: usize = 470;
  #[doc = "source-name: CanSurfaceSlapPreviousCatch"]
  pub unsafe fn can_surface_slap_previous_catch(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CAN_SURFACE_SLAP_PREVIOUS_CATCH_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CanSurfaceSlapPreviousCatch"]
  pub unsafe fn set_can_surface_slap_previous_catch(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CAN_SURFACE_SLAP_PREVIOUS_CATCH_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: CatchActionExpirationTime"]
  pub const CATCH_ACTION_EXPIRATION_TIME_OFFSET: usize = 504;
  #[doc = "source-name: CatchActionExpirationTime"]
  pub unsafe fn catch_action_expiration_time(&self) -> i64 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CATCH_ACTION_EXPIRATION_TIME_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CatchActionExpirationTime"]
  pub unsafe fn set_catch_action_expiration_time(&mut self, value: i64) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CATCH_ACTION_EXPIRATION_TIME_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: ChangingPosition"]
  pub const CHANGING_POSITION_OFFSET: usize = 468;
  #[doc = "source-name: ChangingPosition"]
  pub unsafe fn changing_position(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHANGING_POSITION_OFFSET).cast())
  }
  #[doc = "source-name: ChangingPosition"]
  pub unsafe fn set_changing_position(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CHANGING_POSITION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: CurrentCastBaitFlags"]
  pub const CURRENT_CAST_BAIT_FLAGS_OFFSET: usize = 472;
  #[doc = "source-name: CurrentCastBaitFlags"]
  pub unsafe fn current_cast_bait_flags(&self) -> crate::native::client::game::event::FishingBaitFlags {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_CAST_BAIT_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: CurrentCastBaitFlags"]
  pub unsafe fn set_current_cast_bait_flags(&mut self, value: crate::native::client::game::event::FishingBaitFlags) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_CAST_BAIT_FLAGS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: CurrentSelectedSwimBait"]
  pub const CURRENT_SELECTED_SWIM_BAIT_OFFSET: usize = 476;
  #[doc = "source-name: CurrentSelectedSwimBait"]
  pub unsafe fn current_selected_swim_bait(&self) -> i8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CURRENT_SELECTED_SWIM_BAIT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CurrentSelectedSwimBait"]
  pub unsafe fn set_current_selected_swim_bait(&mut self, value: i8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_SELECTED_SWIM_BAIT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: EventHandler"]
  pub const EVENT_HANDLER_OFFSET: usize = 0;
  #[doc = "source-name: EventHandler"]
  pub unsafe fn event_handler(&self) -> crate::native::client::game::event::EventHandler {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVENT_HANDLER_OFFSET).cast())
  }
  #[doc = "source-name: EventHandler"]
  pub unsafe fn set_event_handler(&mut self, value: crate::native::client::game::event::EventHandler) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EVENT_HANDLER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: MoochOpportunityExpirationTime"]
  pub const MOOCH_OPPORTUNITY_EXPIRATION_TIME_OFFSET: usize = 496;
  #[doc = "source-name: MoochOpportunityExpirationTime"]
  pub unsafe fn mooch_opportunity_expiration_time(&self) -> i64 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::MOOCH_OPPORTUNITY_EXPIRATION_TIME_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: MoochOpportunityExpirationTime"]
  pub unsafe fn set_mooch_opportunity_expiration_time(&mut self, value: i64) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MOOCH_OPPORTUNITY_EXPIRATION_TIME_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: State"]
  pub const STATE_OFFSET: usize = 456;
  #[doc = "source-name: State"]
  pub unsafe fn state(&self) -> crate::native::client::game::event::FishingState {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STATE_OFFSET).cast())
  }
  #[doc = "source-name: State"]
  pub unsafe fn set_state(&mut self, value: crate::native::client::game::event::FishingState) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STATE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: Unk220"]
  pub const UNK220_OFFSET: usize = 448;
  #[doc = "source-name: Unk220"]
  pub unsafe fn unk220(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK220_OFFSET).cast())
  }
  #[doc = "source-name: Unk220"]
  pub unsafe fn set_unk220(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK220_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: Unk22C"]
  pub const UNK22C_OFFSET: usize = 460;
  #[doc = "source-name: Unk22C"]
  pub unsafe fn unk22c(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK22C_OFFSET).cast())
  }
  #[doc = "source-name: Unk22C"]
  pub unsafe fn set_unk22c(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK22C_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: Unk237"]
  pub const UNK237_OFFSET: usize = 471;
  #[doc = "source-name: Unk237"]
  pub unsafe fn unk237(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK237_OFFSET).cast())
  }
  #[doc = "source-name: Unk237"]
  pub unsafe fn set_unk237(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK237_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: Unk24C"]
  pub const UNK24C_OFFSET: usize = 492;
  #[doc = "source-name: Unk24C"]
  pub unsafe fn unk24c(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK24C_OFFSET).cast())
  }
  #[doc = "source-name: Unk24C"]
  pub unsafe fn set_unk24c(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK24C_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::event::fishing_event_handler_members::FishingEventHandlerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::event::fishing_event_handler_members::FishingEventHandlerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: _swimBaitItemIds"]
  pub const _SWIM_BAIT_ITEM_IDS_OFFSET: usize = 480;
  #[doc = "source-name: _swimBaitItemIds"]
  pub unsafe fn _swim_bait_item_ids(&self) -> [u32; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_SWIM_BAIT_ITEM_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _swimBaitItemIds"]
  pub unsafe fn set__swim_bait_item_ids(&mut self, value: [u32; 3]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_SWIM_BAIT_ITEM_IDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: EventHandler.CustomDefineSheet"]
  pub const BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_OFFSET: usize = 192;
  #[doc = "source-name: EventHandler.CustomDefineSheet"]
  pub unsafe fn base_event_handler_custom_define_sheet_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: EventHandler.CustomDefineSheetName"]
  pub const BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_NAME_OFFSET: usize = 200;
  #[doc = "source-name: EventHandler.CustomDefineSheetName"]
  pub unsafe fn base_event_handler_custom_define_sheet_name_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_NAME_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: EventHandler.CustomDefineSheetRowCount"]
  pub const BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_ROW_COUNT_OFFSET: usize = 328;
  #[doc = "source-name: EventHandler.CustomDefineSheetRowCount"]
  pub unsafe fn base_event_handler_custom_define_sheet_row_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_ROW_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: EventHandler.CustomDefineSheetWaiter"]
  pub const BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_WAITER_OFFSET: usize = 184;
  #[doc = "source-name: EventHandler.CustomDefineSheetWaiter"]
  pub unsafe fn base_event_handler_custom_define_sheet_waiter_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheetWaiter {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_WAITER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: EventHandler.EventGameObject"]
  pub const BASE_EVENT_HANDLER_EVENT_GAME_OBJECT_OFFSET: usize = 112;
  #[doc = "source-name: EventHandler.EventGameObject"]
  pub unsafe fn base_event_handler_event_game_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_EVENT_GAME_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: EventHandler.EventObjects"]
  pub const BASE_EVENT_HANDLER_EVENT_OBJECTS_OFFSET: usize = 8;
  #[doc = "source-name: EventHandler.EventObjects"]  pub unsafe fn base_event_handler_event_objects_ptr(&self) -> *const crate::native::std::StdSet__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_object_gameobject{
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_EVENT_OBJECTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: EventHandler.EventParam"]
  pub const BASE_EVENT_HANDLER_EVENT_PARAM_OFFSET: usize = 104;
  #[doc = "source-name: EventHandler.EventParam"]
  pub unsafe fn base_event_handler_event_param_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_EVENT_PARAM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: EventHandler.EventSceneModule"]
  pub const BASE_EVENT_HANDLER_EVENT_SCENE_MODULE_OFFSET: usize = 24;
  #[doc = "source-name: EventHandler.EventSceneModule"]
  pub unsafe fn base_event_handler_event_scene_module_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::EventSceneModule {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_EVENT_SCENE_MODULE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: EventHandler.EventType"]
  pub const BASE_EVENT_HANDLER_EVENT_TYPE_OFFSET: usize = 100;
  #[doc = "source-name: EventHandler.EventType"]
  pub unsafe fn base_event_handler_event_type_ptr(&self) -> *const crate::native::client::game::event::EventType {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_EVENT_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: EventHandler.EventUnk20"]
  pub const BASE_EVENT_HANDLER_EVENT_UNK20_OFFSET: usize = 108;
  #[doc = "source-name: EventHandler.EventUnk20"]
  pub unsafe fn base_event_handler_event_unk20_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_EVENT_UNK20_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: EventHandler.IconId"]
  pub const BASE_EVENT_HANDLER_ICON_ID_OFFSET: usize = 92;
  #[doc = "source-name: EventHandler.IconId"]
  pub unsafe fn base_event_handler_icon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_ICON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: EventHandler.Info"]
  pub const BASE_EVENT_HANDLER_INFO_OFFSET: usize = 32;
  #[doc = "source-name: EventHandler.Info"]
  pub unsafe fn base_event_handler_info_ptr(&self) -> *const crate::native::client::game::event::EventHandlerInfo {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_INFO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: EventHandler.LuaStatus"]
  pub const BASE_EVENT_HANDLER_LUA_STATUS_OFFSET: usize = 148;
  #[doc = "source-name: EventHandler.LuaStatus"]
  pub unsafe fn base_event_handler_lua_status_ptr(&self) -> *const crate::native::common::lua::LuaStatus {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_LUA_STATUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: EventHandler.Scene"]
  pub const BASE_EVENT_HANDLER_SCENE_OFFSET: usize = 120;
  #[doc = "source-name: EventHandler.Scene"]
  pub unsafe fn base_event_handler_scene_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_SCENE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: EventHandler.SceneFlags"]
  pub const BASE_EVENT_HANDLER_SCENE_FLAGS_OFFSET: usize = 136;
  #[doc = "source-name: EventHandler.SceneFlags"]
  pub unsafe fn base_event_handler_scene_flags_ptr(&self) -> *const crate::native::client::game::event::SceneFlag {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_SCENE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: EventHandler.SceneGameObject"]
  pub const BASE_EVENT_HANDLER_SCENE_GAME_OBJECT_OFFSET: usize = 128;
  #[doc = "source-name: EventHandler.SceneGameObject"]
  pub unsafe fn base_event_handler_scene_game_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_SCENE_GAME_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: EventHandler.UnkExcelSheet1"]
  pub const BASE_EVENT_HANDLER_UNK_EXCEL_SHEET1_OFFSET: usize = 160;
  #[doc = "source-name: EventHandler.UnkExcelSheet1"]
  pub unsafe fn base_event_handler_unk_excel_sheet1_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_UNK_EXCEL_SHEET1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: EventHandler.UnkExcelSheet2"]
  pub const BASE_EVENT_HANDLER_UNK_EXCEL_SHEET2_OFFSET: usize = 176;
  #[doc = "source-name: EventHandler.UnkExcelSheet2"]
  pub unsafe fn base_event_handler_unk_excel_sheet2_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_UNK_EXCEL_SHEET2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: EventHandler.UnkExcelSheet4"]
  pub const BASE_EVENT_HANDLER_UNK_EXCEL_SHEET4_OFFSET: usize = 352;
  #[doc = "source-name: EventHandler.UnkExcelSheet4"]
  pub unsafe fn base_event_handler_unk_excel_sheet4_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_UNK_EXCEL_SHEET4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: EventHandler.UnkExcelSheetWaiter1"]
  pub const BASE_EVENT_HANDLER_UNK_EXCEL_SHEET_WAITER1_OFFSET: usize = 152;
  #[doc = "source-name: EventHandler.UnkExcelSheetWaiter1"]
  pub unsafe fn base_event_handler_unk_excel_sheet_waiter1_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheetWaiter {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_UNK_EXCEL_SHEET_WAITER1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: EventHandler.UnkExcelSheetWaiter2"]
  pub const BASE_EVENT_HANDLER_UNK_EXCEL_SHEET_WAITER2_OFFSET: usize = 168;
  #[doc = "source-name: EventHandler.UnkExcelSheetWaiter2"]
  pub unsafe fn base_event_handler_unk_excel_sheet_waiter2_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheetWaiter {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_UNK_EXCEL_SHEET_WAITER2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: EventHandler.UnkExcelSheetWaiter4"]
  pub const BASE_EVENT_HANDLER_UNK_EXCEL_SHEET_WAITER4_OFFSET: usize = 344;
  #[doc = "source-name: EventHandler.UnkExcelSheetWaiter4"]
  pub unsafe fn base_event_handler_unk_excel_sheet_waiter4_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheetWaiter {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_UNK_EXCEL_SHEET_WAITER4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: EventHandler.VirtualTable"]
  pub const BASE_EVENT_HANDLER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: EventHandler.VirtualTable"]
  pub unsafe fn base_event_handler_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::event_handler_members::EventHandlerVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingEventHandler {
  #[doc = "source-name: AtkEventInterface.VirtualTable"]
  pub const BASE_ATK_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 440;
  #[doc = "source-name: AtkEventInterface.VirtualTable"]  pub unsafe fn base_atk_event_interface_virtual_table_ptr(&self) -> *const *mut crate::native::component::gui::atk_module_interface_members::atk_event_interface_members::AtkEventInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct FishingHookStrength(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingHookStrength {
  #[doc = "source-name: Legendary"]
  pub const LEGENDARY: Self = Self(294);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingHookStrength {
  #[doc = "source-name: Strong"]
  pub const STRONG: Self = Self(293);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingHookStrength {
  #[doc = "source-name: Weak"]
  pub const WEAK: Self = Self(292);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingHookStrength {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct FishingState(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingState {
  #[doc = "source-name: AmbitiousLure"]
  pub const AMBITIOUS_LURE: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingState {
  #[doc = "source-name: Bite"]
  pub const BITE: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingState {
  #[doc = "source-name: CastingOut"]
  pub const CASTING_OUT: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingState {
  #[doc = "source-name: ConfirmingCollectable"]
  pub const CONFIRMING_COLLECTABLE: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingState {
  #[doc = "source-name: Hooking"]
  pub const HOOKING: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingState {
  #[doc = "source-name: LineInWater"]
  pub const LINE_IN_WATER: Self = Self(12);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingState {
  #[doc = "source-name: ModestLure"]
  pub const MODEST_LURE: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingState {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingState {
  #[doc = "source-name: PoleReady"]
  pub const POLE_READY: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingState {
  #[doc = "source-name: PullingPoleIn"]
  pub const PULLING_POLE_IN: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingState {
  #[doc = "source-name: Quitting"]
  pub const QUITTING: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingState {
  #[doc = "source-name: ReleasingCatch"]
  pub const RELEASING_CATCH: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingState {
  #[doc = "source-name: Unk11"]
  pub const UNK11: Self = Self(11);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingState {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::FishingEventHandler {
  /// source-name: PlayAnimation
  /// Generated native callable for PlayAnimation.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn play_animation_5ec0c11af0<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    chara: *mut crate::native::client::game::character::Character,
    action_timeline_id: u16,
    callback_param: u64
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_5ec0c11af03f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::game::character::Character,
        u16,
        u64
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_adjusted_receiver as *mut Self,
          chara,
          action_timeline_id,
          callback_param
        )
      });
    }
  }
}