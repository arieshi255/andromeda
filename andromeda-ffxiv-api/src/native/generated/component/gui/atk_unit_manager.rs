// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AddonCollision {
  #[doc = "source-name: UnitBase"]
  pub unit_base: *mut crate::native::component::gui::AtkUnitBase,
  #[doc = "source-name: CollisionNode"]
  pub collision_node: *mut crate::native::component::gui::AtkCollisionNode
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct AddonStatus(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonStatus {
  #[doc = "source-name: Hidden"]
  pub const HIDDEN: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonStatus {
  #[doc = "source-name: NotLoaded"]
  pub const NOT_LOADED: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonStatus {
  #[doc = "source-name: Shown"]
  pub const SHOWN: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonStatus {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkUnitManager {
  pub __storage: [u8; 40096]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: AddonCursor"]
  pub const ADDON_CURSOR_OFFSET: usize = 37216;
  #[doc = "source-name: AddonCursor"]
  pub unsafe fn addon_cursor(&self) -> *mut crate::native::client::ui::AddonCursor {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDON_CURSOR_OFFSET).cast())
  }
  #[doc = "source-name: AddonCursor"]
  pub unsafe fn set_addon_cursor(&mut self, value: *mut crate::native::client::ui::AddonCursor) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ADDON_CURSOR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: AddonDragDrop"]
  pub const ADDON_DRAG_DROP_OFFSET: usize = 37248;
  #[doc = "source-name: AddonDragDrop"]
  pub unsafe fn addon_drag_drop(&self) -> *mut crate::native::client::ui::AddonDragDrop {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDON_DRAG_DROP_OFFSET).cast())
  }
  #[doc = "source-name: AddonDragDrop"]
  pub unsafe fn set_addon_drag_drop(&mut self, value: *mut crate::native::client::ui::AddonDragDrop) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ADDON_DRAG_DROP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: AddonFilter"]
  pub const ADDON_FILTER_OFFSET: usize = 37232;
  #[doc = "source-name: AddonFilter"]
  pub unsafe fn addon_filter(&self) -> *mut crate::native::client::ui::AddonFilter {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDON_FILTER_OFFSET).cast())
  }
  #[doc = "source-name: AddonFilter"]
  pub unsafe fn set_addon_filter(&mut self, value: *mut crate::native::client::ui::AddonFilter) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ADDON_FILTER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: AddonFilterSystem"]
  pub const ADDON_FILTER_SYSTEM_OFFSET: usize = 37240;
  #[doc = "source-name: AddonFilterSystem"]
  pub unsafe fn addon_filter_system(&self) -> *mut crate::native::client::ui::AddonFilter {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDON_FILTER_SYSTEM_OFFSET).cast())
  }
  #[doc = "source-name: AddonFilterSystem"]
  pub unsafe fn set_addon_filter_system(&mut self, value: *mut crate::native::client::ui::AddonFilter) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ADDON_FILTER_SYSTEM_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: AddonOperationGuide"]
  pub const ADDON_OPERATION_GUIDE_OFFSET: usize = 37224;
  #[doc = "source-name: AddonOperationGuide"]
  pub unsafe fn addon_operation_guide(&self) -> *mut crate::native::client::ui::AddonOperationGuide {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDON_OPERATION_GUIDE_OFFSET).cast())
  }
  #[doc = "source-name: AddonOperationGuide"]
  pub unsafe fn set_addon_operation_guide(&mut self, value: *mut crate::native::client::ui::AddonOperationGuide) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ADDON_OPERATION_GUIDE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: AllLoadedUnitsList"]
  pub const ALL_LOADED_UNITS_LIST_OFFSET: usize = 26880;
  #[doc = "source-name: AllLoadedUnitsList"]
  pub unsafe fn all_loaded_units_list(&self) -> crate::native::component::gui::AtkUnitList {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ALL_LOADED_UNITS_LIST_OFFSET).cast())
  }
  #[doc = "source-name: AllLoadedUnitsList"]
  pub unsafe fn set_all_loaded_units_list(&mut self, value: crate::native::component::gui::AtkUnitList) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ALL_LOADED_UNITS_LIST_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: AtkEventListener"]
  pub const ATK_EVENT_LISTENER_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventListener"]
  pub unsafe fn atk_event_listener(&self) -> crate::native::component::gui::AtkEventListener {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_EVENT_LISTENER_OFFSET).cast())
  }
  #[doc = "source-name: AtkEventListener"]
  pub unsafe fn set_atk_event_listener(&mut self, value: crate::native::component::gui::AtkEventListener) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_EVENT_LISTENER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: ChatLogFocusNode"]
  pub const CHAT_LOG_FOCUS_NODE_OFFSET: usize = 37264;
  #[doc = "source-name: ChatLogFocusNode"]
  pub unsafe fn chat_log_focus_node(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHAT_LOG_FOCUS_NODE_OFFSET).cast())
  }
  #[doc = "source-name: ChatLogFocusNode"]
  pub unsafe fn set_chat_log_focus_node(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CHAT_LOG_FOCUS_NODE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: CursorFocusNode"]
  pub const CURSOR_FOCUS_NODE_OFFSET: usize = 37272;
  #[doc = "source-name: CursorFocusNode"]
  pub unsafe fn cursor_focus_node(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURSOR_FOCUS_NODE_OFFSET).cast())
  }
  #[doc = "source-name: CursorFocusNode"]
  pub unsafe fn set_cursor_focus_node(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURSOR_FOCUS_NODE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: DepthLayerEightList"]
  pub const DEPTH_LAYER_EIGHT_LIST_OFFSET: usize = 14496;
  #[doc = "source-name: DepthLayerEightList"]
  pub unsafe fn depth_layer_eight_list(&self) -> crate::native::component::gui::AtkUnitList {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEPTH_LAYER_EIGHT_LIST_OFFSET).cast())
  }
  #[doc = "source-name: DepthLayerEightList"]
  pub unsafe fn set_depth_layer_eight_list(&mut self, value: crate::native::component::gui::AtkUnitList) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DEPTH_LAYER_EIGHT_LIST_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: DepthLayerElevenList"]
  pub const DEPTH_LAYER_ELEVEN_LIST_OFFSET: usize = 20688;
  #[doc = "source-name: DepthLayerElevenList"]
  pub unsafe fn depth_layer_eleven_list(&self) -> crate::native::component::gui::AtkUnitList {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEPTH_LAYER_ELEVEN_LIST_OFFSET).cast())
  }
  #[doc = "source-name: DepthLayerElevenList"]
  pub unsafe fn set_depth_layer_eleven_list(&mut self, value: crate::native::component::gui::AtkUnitList) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DEPTH_LAYER_ELEVEN_LIST_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: DepthLayerFiveList"]
  pub const DEPTH_LAYER_FIVE_LIST_OFFSET: usize = 8304;
  #[doc = "source-name: DepthLayerFiveList"]
  pub unsafe fn depth_layer_five_list(&self) -> crate::native::component::gui::AtkUnitList {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEPTH_LAYER_FIVE_LIST_OFFSET).cast())
  }
  #[doc = "source-name: DepthLayerFiveList"]
  pub unsafe fn set_depth_layer_five_list(&mut self, value: crate::native::component::gui::AtkUnitList) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DEPTH_LAYER_FIVE_LIST_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: DepthLayerFourList"]
  pub const DEPTH_LAYER_FOUR_LIST_OFFSET: usize = 6240;
  #[doc = "source-name: DepthLayerFourList"]
  pub unsafe fn depth_layer_four_list(&self) -> crate::native::component::gui::AtkUnitList {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEPTH_LAYER_FOUR_LIST_OFFSET).cast())
  }
  #[doc = "source-name: DepthLayerFourList"]
  pub unsafe fn set_depth_layer_four_list(&mut self, value: crate::native::component::gui::AtkUnitList) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DEPTH_LAYER_FOUR_LIST_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: DepthLayerNineList"]
  pub const DEPTH_LAYER_NINE_LIST_OFFSET: usize = 16560;
  #[doc = "source-name: DepthLayerNineList"]
  pub unsafe fn depth_layer_nine_list(&self) -> crate::native::component::gui::AtkUnitList {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEPTH_LAYER_NINE_LIST_OFFSET).cast())
  }
  #[doc = "source-name: DepthLayerNineList"]
  pub unsafe fn set_depth_layer_nine_list(&mut self, value: crate::native::component::gui::AtkUnitList) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DEPTH_LAYER_NINE_LIST_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: DepthLayerOneList"]
  pub const DEPTH_LAYER_ONE_LIST_OFFSET: usize = 48;
  #[doc = "source-name: DepthLayerOneList"]
  pub unsafe fn depth_layer_one_list(&self) -> crate::native::component::gui::AtkUnitList {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEPTH_LAYER_ONE_LIST_OFFSET).cast())
  }
  #[doc = "source-name: DepthLayerOneList"]
  pub unsafe fn set_depth_layer_one_list(&mut self, value: crate::native::component::gui::AtkUnitList) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DEPTH_LAYER_ONE_LIST_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: DepthLayerSevenList"]
  pub const DEPTH_LAYER_SEVEN_LIST_OFFSET: usize = 12432;
  #[doc = "source-name: DepthLayerSevenList"]
  pub unsafe fn depth_layer_seven_list(&self) -> crate::native::component::gui::AtkUnitList {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEPTH_LAYER_SEVEN_LIST_OFFSET).cast())
  }
  #[doc = "source-name: DepthLayerSevenList"]
  pub unsafe fn set_depth_layer_seven_list(&mut self, value: crate::native::component::gui::AtkUnitList) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DEPTH_LAYER_SEVEN_LIST_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: DepthLayerSixList"]
  pub const DEPTH_LAYER_SIX_LIST_OFFSET: usize = 10368;
  #[doc = "source-name: DepthLayerSixList"]
  pub unsafe fn depth_layer_six_list(&self) -> crate::native::component::gui::AtkUnitList {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEPTH_LAYER_SIX_LIST_OFFSET).cast())
  }
  #[doc = "source-name: DepthLayerSixList"]
  pub unsafe fn set_depth_layer_six_list(&mut self, value: crate::native::component::gui::AtkUnitList) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DEPTH_LAYER_SIX_LIST_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: DepthLayerTenList"]
  pub const DEPTH_LAYER_TEN_LIST_OFFSET: usize = 18624;
  #[doc = "source-name: DepthLayerTenList"]
  pub unsafe fn depth_layer_ten_list(&self) -> crate::native::component::gui::AtkUnitList {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEPTH_LAYER_TEN_LIST_OFFSET).cast())
  }
  #[doc = "source-name: DepthLayerTenList"]
  pub unsafe fn set_depth_layer_ten_list(&mut self, value: crate::native::component::gui::AtkUnitList) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DEPTH_LAYER_TEN_LIST_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: DepthLayerThirteenList"]
  pub const DEPTH_LAYER_THIRTEEN_LIST_OFFSET: usize = 24816;
  #[doc = "source-name: DepthLayerThirteenList"]
  pub unsafe fn depth_layer_thirteen_list(&self) -> crate::native::component::gui::AtkUnitList {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::DEPTH_LAYER_THIRTEEN_LIST_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: DepthLayerThirteenList"]
  pub unsafe fn set_depth_layer_thirteen_list(&mut self, value: crate::native::component::gui::AtkUnitList) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DEPTH_LAYER_THIRTEEN_LIST_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: DepthLayerThreeList"]
  pub const DEPTH_LAYER_THREE_LIST_OFFSET: usize = 4176;
  #[doc = "source-name: DepthLayerThreeList"]
  pub unsafe fn depth_layer_three_list(&self) -> crate::native::component::gui::AtkUnitList {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEPTH_LAYER_THREE_LIST_OFFSET).cast())
  }
  #[doc = "source-name: DepthLayerThreeList"]
  pub unsafe fn set_depth_layer_three_list(&mut self, value: crate::native::component::gui::AtkUnitList) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DEPTH_LAYER_THREE_LIST_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: DepthLayerTwelveList"]
  pub const DEPTH_LAYER_TWELVE_LIST_OFFSET: usize = 22752;
  #[doc = "source-name: DepthLayerTwelveList"]
  pub unsafe fn depth_layer_twelve_list(&self) -> crate::native::component::gui::AtkUnitList {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEPTH_LAYER_TWELVE_LIST_OFFSET).cast())
  }
  #[doc = "source-name: DepthLayerTwelveList"]
  pub unsafe fn set_depth_layer_twelve_list(&mut self, value: crate::native::component::gui::AtkUnitList) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DEPTH_LAYER_TWELVE_LIST_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: DepthLayerTwoList"]
  pub const DEPTH_LAYER_TWO_LIST_OFFSET: usize = 2112;
  #[doc = "source-name: DepthLayerTwoList"]
  pub unsafe fn depth_layer_two_list(&self) -> crate::native::component::gui::AtkUnitList {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEPTH_LAYER_TWO_LIST_OFFSET).cast())
  }
  #[doc = "source-name: DepthLayerTwoList"]
  pub unsafe fn set_depth_layer_two_list(&mut self, value: crate::native::component::gui::AtkUnitList) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DEPTH_LAYER_TWO_LIST_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: Flags"]
  pub const FLAGS_OFFSET: usize = 40088;
  #[doc = "source-name: Flags"]
  pub unsafe fn flags(&self) -> crate::native::component::gui::AtkUnitManagerFlags {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: Flags"]
  pub unsafe fn set_flags(&mut self, value: crate::native::component::gui::AtkUnitManagerFlags) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: Flags2"]
  pub const FLAGS2_OFFSET: usize = 40089;
  #[doc = "source-name: Flags2"]
  pub unsafe fn flags2(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS2_OFFSET).cast())
  }
  #[doc = "source-name: Flags2"]
  pub unsafe fn set_flags2(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: FocusedAddon"]
  pub const FOCUSED_ADDON_OFFSET: usize = 37200;
  #[doc = "source-name: FocusedAddon"]
  pub unsafe fn focused_addon(&self) -> *mut crate::native::component::gui::AtkUnitBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FOCUSED_ADDON_OFFSET).cast())
  }
  #[doc = "source-name: FocusedAddon"]
  pub unsafe fn set_focused_addon(&mut self, value: *mut crate::native::component::gui::AtkUnitBase) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FOCUSED_ADDON_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: FocusedAddon2"]
  pub const FOCUSED_ADDON2_OFFSET: usize = 37208;
  #[doc = "source-name: FocusedAddon2"]
  pub unsafe fn focused_addon2(&self) -> *mut crate::native::component::gui::AtkUnitBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FOCUSED_ADDON2_OFFSET).cast())
  }
  #[doc = "source-name: FocusedAddon2"]
  pub unsafe fn set_focused_addon2(&mut self, value: *mut crate::native::component::gui::AtkUnitBase) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FOCUSED_ADDON2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: FocusedUnitsList"]
  pub const FOCUSED_UNITS_LIST_OFFSET: usize = 28944;
  #[doc = "source-name: FocusedUnitsList"]
  pub unsafe fn focused_units_list(&self) -> crate::native::component::gui::AtkUnitList {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FOCUSED_UNITS_LIST_OFFSET).cast())
  }
  #[doc = "source-name: FocusedUnitsList"]
  pub unsafe fn set_focused_units_list(&mut self, value: crate::native::component::gui::AtkUnitList) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FOCUSED_UNITS_LIST_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: HUDScaleDefault"]
  pub const HUD_SCALE_DEFAULT_OFFSET: usize = 37740;
  #[doc = "source-name: HUDScaleDefault"]
  pub unsafe fn hud_scale_default(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HUD_SCALE_DEFAULT_OFFSET).cast())
  }
  #[doc = "source-name: HUDScaleDefault"]
  pub unsafe fn set_hud_scale_default(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HUD_SCALE_DEFAULT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: LastScreenSize"]
  pub const LAST_SCREEN_SIZE_OFFSET: usize = 37728;
  #[doc = "source-name: LastScreenSize"]
  pub unsafe fn last_screen_size(&self) -> crate::native::common::math::Size {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LAST_SCREEN_SIZE_OFFSET).cast())
  }
  #[doc = "source-name: LastScreenSize"]
  pub unsafe fn set_last_screen_size(&mut self, value: crate::native::common::math::Size) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LAST_SCREEN_SIZE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: LastScreenSizeScale"]
  pub const LAST_SCREEN_SIZE_SCALE_OFFSET: usize = 37736;
  #[doc = "source-name: LastScreenSizeScale"]
  pub unsafe fn last_screen_size_scale(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LAST_SCREEN_SIZE_SCALE_OFFSET).cast())
  }
  #[doc = "source-name: LastScreenSizeScale"]
  pub unsafe fn set_last_screen_size_scale(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LAST_SCREEN_SIZE_SCALE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: ManagedScreenFrame"]
  pub const MANAGED_SCREEN_FRAME_OFFSET: usize = 37256;
  #[doc = "source-name: ManagedScreenFrame"]
  pub unsafe fn managed_screen_frame(&self) -> *mut crate::native::component::gui::AtkManagedInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MANAGED_SCREEN_FRAME_OFFSET).cast())
  }
  #[doc = "source-name: ManagedScreenFrame"]
  pub unsafe fn set_managed_screen_frame(&mut self, value: *mut crate::native::component::gui::AtkManagedInterface) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MANAGED_SCREEN_FRAME_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: NumHudInitAddonIds"]
  pub const NUM_HUD_INIT_ADDON_IDS_OFFSET: usize = 37778;
  #[doc = "source-name: NumHudInitAddonIds"]
  pub unsafe fn num_hud_init_addon_ids(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUM_HUD_INIT_ADDON_IDS_OFFSET).cast())
  }
  #[doc = "source-name: NumHudInitAddonIds"]
  pub unsafe fn set_num_hud_init_addon_ids(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::NUM_HUD_INIT_ADDON_IDS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: ScreenTextBaseScale"]
  pub const SCREEN_TEXT_BASE_SCALE_OFFSET: usize = 37748;
  #[doc = "source-name: ScreenTextBaseScale"]
  pub unsafe fn screen_text_base_scale(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCREEN_TEXT_BASE_SCALE_OFFSET).cast())
  }
  #[doc = "source-name: ScreenTextBaseScale"]
  pub unsafe fn set_screen_text_base_scale(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SCREEN_TEXT_BASE_SCALE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: UiBaseScale"]
  pub const UI_BASE_SCALE_OFFSET: usize = 37744;
  #[doc = "source-name: UiBaseScale"]
  pub unsafe fn ui_base_scale(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UI_BASE_SCALE_OFFSET).cast())
  }
  #[doc = "source-name: UiBaseScale"]
  pub unsafe fn set_ui_base_scale(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UI_BASE_SCALE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: UnitList16"]
  pub const UNIT_LIST16_OFFSET: usize = 31008;
  #[doc = "source-name: UnitList16"]
  pub unsafe fn unit_list16(&self) -> crate::native::component::gui::AtkUnitList {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNIT_LIST16_OFFSET).cast())
  }
  #[doc = "source-name: UnitList16"]
  pub unsafe fn set_unit_list16(&mut self, value: crate::native::component::gui::AtkUnitList) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNIT_LIST16_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: UnitList17"]
  pub const UNIT_LIST17_OFFSET: usize = 33072;
  #[doc = "source-name: UnitList17"]
  pub unsafe fn unit_list17(&self) -> crate::native::component::gui::AtkUnitList {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNIT_LIST17_OFFSET).cast())
  }
  #[doc = "source-name: UnitList17"]
  pub unsafe fn set_unit_list17(&mut self, value: crate::native::component::gui::AtkUnitList) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNIT_LIST17_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: UnitList18"]
  pub const UNIT_LIST18_OFFSET: usize = 35136;
  #[doc = "source-name: UnitList18"]
  pub unsafe fn unit_list18(&self) -> crate::native::component::gui::AtkUnitList {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNIT_LIST18_OFFSET).cast())
  }
  #[doc = "source-name: UnitList18"]
  pub unsafe fn set_unit_list18(&mut self, value: crate::native::component::gui::AtkUnitList) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNIT_LIST18_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: Unk92A0"]
  pub const UNK92A0_OFFSET: usize = 37536;
  #[doc = "source-name: Unk92A0"]
  pub unsafe fn unk92a0(&self) -> crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK92A0_OFFSET).cast())
  }
  #[doc = "source-name: Unk92A0"]
  pub unsafe fn set_unk92a0(&mut self, value: crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK92A0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::component::gui::atk_unit_manager_members::AtkUnitManagerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::gui::atk_unit_manager_members::AtkUnitManagerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: _depthLayers"]
  pub const _DEPTH_LAYERS_OFFSET: usize = 48;
  #[doc = "source-name: _depthLayers"]
  pub unsafe fn _depth_layers(&self) -> [crate::native::component::gui::AtkUnitList; 13] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DEPTH_LAYERS_OFFSET).cast())
  }
  #[doc = "source-name: _depthLayers"]
  pub unsafe fn set__depth_layers(&mut self, value: [crate::native::component::gui::AtkUnitList; 13]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_DEPTH_LAYERS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: _hudAnchoringTable"]
  pub const _HUD_ANCHORING_TABLE_OFFSET: usize = 37784;
  #[doc = "source-name: _hudAnchoringTable"]
  pub unsafe fn _hud_anchoring_table(
    &self
  ) -> [crate::native::component::gui::atk_unit_manager_members::HudAnchoringInfo; 48] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_HUD_ANCHORING_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: _hudAnchoringTable"]
  pub unsafe fn set__hud_anchoring_table(
    &mut self,
    value: [crate::native::component::gui::atk_unit_manager_members::HudAnchoringInfo; 48]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_HUD_ANCHORING_TABLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: _hudInitAddonIds"]
  pub const _HUD_INIT_ADDON_IDS_OFFSET: usize = 37280;
  #[doc = "source-name: _hudInitAddonIds"]
  pub unsafe fn _hud_init_addon_ids(&self) -> [u16; 128] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_HUD_INIT_ADDON_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _hudInitAddonIds"]
  pub unsafe fn set__hud_init_addon_ids(&mut self, value: [u16; 128]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_HUD_INIT_ADDON_IDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: _nextDrawOrderIndexes"]
  pub const _NEXT_DRAW_ORDER_INDEXES_OFFSET: usize = 37752;
  #[doc = "source-name: _nextDrawOrderIndexes"]
  pub unsafe fn _next_draw_order_indexes(&self) -> [u16; 13] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_NEXT_DRAW_ORDER_INDEXES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _nextDrawOrderIndexes"]
  pub unsafe fn set__next_draw_order_indexes(&mut self, value: [u16; 13]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_NEXT_DRAW_ORDER_INDEXES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManager {
  #[doc = "source-name: AtkEventListener.VirtualTable"]
  pub const BASE_ATK_EVENT_LISTENER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventListener.VirtualTable"]
  pub unsafe fn base_atk_event_listener_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_event_listener_members::AtkEventListenerVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_EVENT_LISTENER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct AtkUnitManagerFlags(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManagerFlags {
  #[doc = "source-name: InGame"]
  pub const IN_GAME: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManagerFlags {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManagerFlags {
  #[doc = "source-name: UiHidden"]
  pub const UI_HIDDEN: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManagerFlags {
  #[doc = "source-name: UnitListsChanged"]
  pub const UNIT_LISTS_CHANGED: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManagerFlags {
  #[doc = "source-name: Unk02"]
  pub const UNK02: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManagerFlags {
  #[doc = "source-name: Unk08"]
  pub const UNK08: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManagerFlags {
  #[doc = "source-name: Unk10"]
  pub const UNK10: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManagerFlags {
  #[doc = "source-name: Unk40"]
  pub const UNK40: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManagerFlags {
  #[doc = "source-name: Unk80"]
  pub const UNK80: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitManagerFlags {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUnitManager {
  /// source-name: AddonRequestUpdateById
  /// Generated native callable for AddonRequestUpdateById.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn addon_request_update_by_id_7372997d96<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    addon_id: u16,
    number_array_data: *mut *mut crate::native::component::gui::NumberArrayData,
    string_array_data: *mut *mut crate::native::component::gui::StringArrayData,
    forced: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7372997d9667>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u16,
        *mut *mut crate::native::component::gui::NumberArrayData,
        *mut *mut crate::native::component::gui::StringArrayData,
        u8
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_adjusted_receiver as *mut Self,
          addon_id,
          number_array_data,
          string_array_data,
          forced
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUnitManager {
  /// source-name: GetAddonById
  /// Generated native callable for GetAddonById.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_addon_by_id_67252051c1<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    id: u16
  ) -> Result<*mut crate::native::component::gui::AtkUnitBase, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_67252051c198>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u16
      ) -> *mut crate::native::component::gui::AtkUnitBase = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUnitManager {
  /// source-name: GetAddonByNode
  /// Generated native callable for GetAddonByNode.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_addon_by_node_3151eb11ed<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    node: *mut crate::native::component::gui::AtkResNode
  ) -> Result<*mut crate::native::component::gui::AtkUnitBase, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_3151eb11ed0b>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkResNode
      ) -> *mut crate::native::component::gui::AtkUnitBase = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, node) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUnitManager {
  /// source-name: GetAddonCollision
  /// Generated native callable for GetAddonCollision.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_addon_collision_e963c4cf4b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    collision_info: *mut crate::native::component::gui::AddonCollision,
    x: i16,
    y: i16
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e963c4cf4bfd>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AddonCollision,
        i16,
        i16
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, collision_info, x, y) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUnitManager {
  /// source-name: RefreshAddon
  /// Generated native callable for RefreshAddon.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn refresh_addon_9050f3def7<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    addon: *mut crate::native::component::gui::AtkUnitBase,
    value_count: u32,
    values: *mut crate::native::component::gui::AtkValue
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_9050f3def796>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkUnitBase,
        u32,
        *mut crate::native::component::gui::AtkValue
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(__andromeda_adjusted_receiver as *mut Self, addon, value_count, values)
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUnitManager {
  /// source-name: SetAddonDepthLayer
  /// Generated native callable for SetAddonDepthLayer.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_addon_depth_layer_ec0ea78ea9<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    id: u16,
    depth_layer_index: u32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ec0ea78ea97f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u16, u32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, id, depth_layer_index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUnitManager {
  /// source-name: SetAddonDepthLayerAndOrder
  /// Generated native callable for SetAddonDepthLayerAndOrder.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_addon_depth_layer_and_order_aa8ddcd3e4<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    addon: *mut crate::native::component::gui::AtkUnitBase,
    depth_layer_index: u32,
    previous_addon_id: u16,
    next_addon_id: u16
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_aa8ddcd3e477>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkUnitBase,
        u32,
        u16,
        u16
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          addon,
          depth_layer_index,
          previous_addon_id,
          next_addon_id
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUnitManager {
  /// source-name: SetAddonOrderAfter
  /// Generated native callable for SetAddonOrderAfter.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_addon_order_after_c1534cd446<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    reference_addon: *mut crate::native::component::gui::AtkUnitBase,
    addon: *mut crate::native::component::gui::AtkUnitBase,
    insert_immediately: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c1534cd446a0>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkUnitBase,
        *mut crate::native::component::gui::AtkUnitBase,
        u8
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, reference_addon, addon, insert_immediately) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUnitManager {
  /// source-name: SetAddonVisibility
  /// Generated native callable for SetAddonVisibility.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_addon_visibility_c48073bc28<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    addon_id: u16,
    visible: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c48073bc28be>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u16, u8) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, addon_id, visible) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUnitManager {
  /// source-name: ShouldApplyScreenTextBaseScale
  /// Generated native callable for ShouldApplyScreenTextBaseScale.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn should_apply_screen_text_base_scale_db1d7081a1<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    addon: *mut crate::native::component::gui::AtkUnitBase
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_db1d7081a14f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkUnitBase
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, addon) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUnitManager {
  /// source-name: ShouldApplyUiBaseScale
  /// Generated native callable for ShouldApplyUiBaseScale.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn should_apply_ui_base_scale_a633b34b76<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    addon: *mut crate::native::component::gui::AtkUnitBase
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a633b34b7656>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkUnitBase
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, addon) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUnitManager {
  /// source-name: UpdateCursor
  /// Generated native callable for UpdateCursor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_cursor_1f3b38d5ed<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_1f3b38d5edbc>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUnitManager {
  /// source-name: UpdateDrawOrderIndexes
  /// Generated native callable for UpdateDrawOrderIndexes.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_draw_order_indexes_95e9e4f771<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_95e9e4f77136>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}