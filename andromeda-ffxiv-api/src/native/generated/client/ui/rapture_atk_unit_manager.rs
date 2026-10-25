// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RaptureAtkUnitManager {
  pub __storage: [u8; 40240]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager"]
  pub const ATK_UNIT_MANAGER_OFFSET: usize = 0;
  #[doc = "source-name: AtkUnitManager"]
  pub unsafe fn atk_unit_manager(&self) -> crate::native::component::gui::AtkUnitManager {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_UNIT_MANAGER_OFFSET).cast())
  }
  #[doc = "source-name: AtkUnitManager"]
  pub unsafe fn set_atk_unit_manager(&mut self, value: crate::native::component::gui::AtkUnitManager) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_UNIT_MANAGER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: EffectiveUiHighScale"]
  pub const EFFECTIVE_UI_HIGH_SCALE_OFFSET: usize = 40224;
  #[doc = "source-name: EffectiveUiHighScale"]
  pub unsafe fn effective_ui_high_scale(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EFFECTIVE_UI_HIGH_SCALE_OFFSET).cast())
  }
  #[doc = "source-name: EffectiveUiHighScale"]
  pub unsafe fn set_effective_ui_high_scale(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EFFECTIVE_UI_HIGH_SCALE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: IsEditingHudLayout"]
  pub const IS_EDITING_HUD_LAYOUT_OFFSET: usize = 40225;
  #[doc = "source-name: IsEditingHudLayout"]
  pub unsafe fn is_editing_hud_layout(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_EDITING_HUD_LAYOUT_OFFSET).cast())
  }
  #[doc = "source-name: IsEditingHudLayout"]
  pub unsafe fn set_is_editing_hud_layout(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_EDITING_HUD_LAYOUT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: IsUiFading"]
  pub const IS_UI_FADING_OFFSET: usize = 40228;
  #[doc = "source-name: IsUiFading"]
  pub unsafe fn is_ui_fading(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_UI_FADING_OFFSET).cast())
  }
  #[doc = "source-name: IsUiFading"]
  pub unsafe fn set_is_ui_fading(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IS_UI_FADING_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: UiFlags"]
  pub const UI_FLAGS_OFFSET: usize = 40208;
  #[doc = "source-name: UiFlags"]
  pub unsafe fn ui_flags(&self) -> crate::native::client::ui::UiFlags {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UI_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: UiFlags"]
  pub unsafe fn set_ui_flags(&mut self, value: crate::native::client::ui::UiFlags) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UI_FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::rapture_atk_unit_manager_members::RaptureAtkUnitManagerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::rapture_atk_unit_manager_members::RaptureAtkUnitManagerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: WindowContextMenuHandler"]
  pub const WINDOW_CONTEXT_MENU_HANDLER_OFFSET: usize = 40096;
  #[doc = "source-name: WindowContextMenuHandler"]
  pub unsafe fn window_context_menu_handler(
    &self
  ) -> crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::WINDOW_CONTEXT_MENU_HANDLER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: WindowContextMenuHandler"]
  pub unsafe fn set_window_context_menu_handler(
    &mut self,
    value: crate::native::component::gui::atk_module_interface_members::AtkEventInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::WINDOW_CONTEXT_MENU_HANDLER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.AddonCursor"]
  pub const BASE_ATK_UNIT_MANAGER_ADDON_CURSOR_OFFSET: usize = 37216;
  #[doc = "source-name: AtkUnitManager.AddonCursor"]
  pub unsafe fn base_atk_unit_manager_addon_cursor_ptr(&self) -> *const *mut crate::native::client::ui::AddonCursor {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_ADDON_CURSOR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.AddonDragDrop"]
  pub const BASE_ATK_UNIT_MANAGER_ADDON_DRAG_DROP_OFFSET: usize = 37248;
  #[doc = "source-name: AtkUnitManager.AddonDragDrop"]
  pub unsafe fn base_atk_unit_manager_addon_drag_drop_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::AddonDragDrop {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_ADDON_DRAG_DROP_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.AddonFilter"]
  pub const BASE_ATK_UNIT_MANAGER_ADDON_FILTER_OFFSET: usize = 37232;
  #[doc = "source-name: AtkUnitManager.AddonFilter"]
  pub unsafe fn base_atk_unit_manager_addon_filter_ptr(&self) -> *const *mut crate::native::client::ui::AddonFilter {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_ADDON_FILTER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.AddonFilterSystem"]
  pub const BASE_ATK_UNIT_MANAGER_ADDON_FILTER_SYSTEM_OFFSET: usize = 37240;
  #[doc = "source-name: AtkUnitManager.AddonFilterSystem"]
  pub unsafe fn base_atk_unit_manager_addon_filter_system_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::AddonFilter {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_ADDON_FILTER_SYSTEM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.AddonOperationGuide"]
  pub const BASE_ATK_UNIT_MANAGER_ADDON_OPERATION_GUIDE_OFFSET: usize = 37224;
  #[doc = "source-name: AtkUnitManager.AddonOperationGuide"]
  pub unsafe fn base_atk_unit_manager_addon_operation_guide_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::AddonOperationGuide {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_ADDON_OPERATION_GUIDE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.AllLoadedUnitsList"]
  pub const BASE_ATK_UNIT_MANAGER_ALL_LOADED_UNITS_LIST_OFFSET: usize = 26880;
  #[doc = "source-name: AtkUnitManager.AllLoadedUnitsList"]
  pub unsafe fn base_atk_unit_manager_all_loaded_units_list_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkUnitList {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_ALL_LOADED_UNITS_LIST_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.AtkEventListener"]
  pub const BASE_ATK_UNIT_MANAGER_ATK_EVENT_LISTENER_OFFSET: usize = 0;
  #[doc = "source-name: AtkUnitManager.AtkEventListener"]
  pub unsafe fn base_atk_unit_manager_atk_event_listener_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkEventListener {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_ATK_EVENT_LISTENER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.ChatLogFocusNode"]
  pub const BASE_ATK_UNIT_MANAGER_CHAT_LOG_FOCUS_NODE_OFFSET: usize = 37264;
  #[doc = "source-name: AtkUnitManager.ChatLogFocusNode"]
  pub unsafe fn base_atk_unit_manager_chat_log_focus_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_CHAT_LOG_FOCUS_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.CursorFocusNode"]
  pub const BASE_ATK_UNIT_MANAGER_CURSOR_FOCUS_NODE_OFFSET: usize = 37272;
  #[doc = "source-name: AtkUnitManager.CursorFocusNode"]
  pub unsafe fn base_atk_unit_manager_cursor_focus_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_CURSOR_FOCUS_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.DepthLayerEightList"]
  pub const BASE_ATK_UNIT_MANAGER_DEPTH_LAYER_EIGHT_LIST_OFFSET: usize = 14496;
  #[doc = "source-name: AtkUnitManager.DepthLayerEightList"]
  pub unsafe fn base_atk_unit_manager_depth_layer_eight_list_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkUnitList {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_DEPTH_LAYER_EIGHT_LIST_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.DepthLayerElevenList"]
  pub const BASE_ATK_UNIT_MANAGER_DEPTH_LAYER_ELEVEN_LIST_OFFSET: usize = 20688;
  #[doc = "source-name: AtkUnitManager.DepthLayerElevenList"]
  pub unsafe fn base_atk_unit_manager_depth_layer_eleven_list_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkUnitList {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_DEPTH_LAYER_ELEVEN_LIST_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.DepthLayerFiveList"]
  pub const BASE_ATK_UNIT_MANAGER_DEPTH_LAYER_FIVE_LIST_OFFSET: usize = 8304;
  #[doc = "source-name: AtkUnitManager.DepthLayerFiveList"]
  pub unsafe fn base_atk_unit_manager_depth_layer_five_list_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkUnitList {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_DEPTH_LAYER_FIVE_LIST_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.DepthLayerFourList"]
  pub const BASE_ATK_UNIT_MANAGER_DEPTH_LAYER_FOUR_LIST_OFFSET: usize = 6240;
  #[doc = "source-name: AtkUnitManager.DepthLayerFourList"]
  pub unsafe fn base_atk_unit_manager_depth_layer_four_list_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkUnitList {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_DEPTH_LAYER_FOUR_LIST_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.DepthLayerNineList"]
  pub const BASE_ATK_UNIT_MANAGER_DEPTH_LAYER_NINE_LIST_OFFSET: usize = 16560;
  #[doc = "source-name: AtkUnitManager.DepthLayerNineList"]
  pub unsafe fn base_atk_unit_manager_depth_layer_nine_list_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkUnitList {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_DEPTH_LAYER_NINE_LIST_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.DepthLayerOneList"]
  pub const BASE_ATK_UNIT_MANAGER_DEPTH_LAYER_ONE_LIST_OFFSET: usize = 48;
  #[doc = "source-name: AtkUnitManager.DepthLayerOneList"]
  pub unsafe fn base_atk_unit_manager_depth_layer_one_list_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkUnitList {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_DEPTH_LAYER_ONE_LIST_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.DepthLayerSevenList"]
  pub const BASE_ATK_UNIT_MANAGER_DEPTH_LAYER_SEVEN_LIST_OFFSET: usize = 12432;
  #[doc = "source-name: AtkUnitManager.DepthLayerSevenList"]
  pub unsafe fn base_atk_unit_manager_depth_layer_seven_list_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkUnitList {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_DEPTH_LAYER_SEVEN_LIST_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.DepthLayerSixList"]
  pub const BASE_ATK_UNIT_MANAGER_DEPTH_LAYER_SIX_LIST_OFFSET: usize = 10368;
  #[doc = "source-name: AtkUnitManager.DepthLayerSixList"]
  pub unsafe fn base_atk_unit_manager_depth_layer_six_list_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkUnitList {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_DEPTH_LAYER_SIX_LIST_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.DepthLayerTenList"]
  pub const BASE_ATK_UNIT_MANAGER_DEPTH_LAYER_TEN_LIST_OFFSET: usize = 18624;
  #[doc = "source-name: AtkUnitManager.DepthLayerTenList"]
  pub unsafe fn base_atk_unit_manager_depth_layer_ten_list_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkUnitList {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_DEPTH_LAYER_TEN_LIST_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.DepthLayerThirteenList"]
  pub const BASE_ATK_UNIT_MANAGER_DEPTH_LAYER_THIRTEEN_LIST_OFFSET: usize = 24816;
  #[doc = "source-name: AtkUnitManager.DepthLayerThirteenList"]
  pub unsafe fn base_atk_unit_manager_depth_layer_thirteen_list_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkUnitList {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_DEPTH_LAYER_THIRTEEN_LIST_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.DepthLayerThreeList"]
  pub const BASE_ATK_UNIT_MANAGER_DEPTH_LAYER_THREE_LIST_OFFSET: usize = 4176;
  #[doc = "source-name: AtkUnitManager.DepthLayerThreeList"]
  pub unsafe fn base_atk_unit_manager_depth_layer_three_list_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkUnitList {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_DEPTH_LAYER_THREE_LIST_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.DepthLayerTwelveList"]
  pub const BASE_ATK_UNIT_MANAGER_DEPTH_LAYER_TWELVE_LIST_OFFSET: usize = 22752;
  #[doc = "source-name: AtkUnitManager.DepthLayerTwelveList"]
  pub unsafe fn base_atk_unit_manager_depth_layer_twelve_list_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkUnitList {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_DEPTH_LAYER_TWELVE_LIST_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.DepthLayerTwoList"]
  pub const BASE_ATK_UNIT_MANAGER_DEPTH_LAYER_TWO_LIST_OFFSET: usize = 2112;
  #[doc = "source-name: AtkUnitManager.DepthLayerTwoList"]
  pub unsafe fn base_atk_unit_manager_depth_layer_two_list_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkUnitList {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_DEPTH_LAYER_TWO_LIST_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.Flags"]
  pub const BASE_ATK_UNIT_MANAGER_FLAGS_OFFSET: usize = 40088;
  #[doc = "source-name: AtkUnitManager.Flags"]
  pub unsafe fn base_atk_unit_manager_flags_ptr(&self) -> *const crate::native::component::gui::AtkUnitManagerFlags {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.Flags2"]
  pub const BASE_ATK_UNIT_MANAGER_FLAGS2_OFFSET: usize = 40089;
  #[doc = "source-name: AtkUnitManager.Flags2"]
  pub unsafe fn base_atk_unit_manager_flags2_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_FLAGS2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.FocusedAddon"]
  pub const BASE_ATK_UNIT_MANAGER_FOCUSED_ADDON_OFFSET: usize = 37200;
  #[doc = "source-name: AtkUnitManager.FocusedAddon"]
  pub unsafe fn base_atk_unit_manager_focused_addon_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkUnitBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_FOCUSED_ADDON_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.FocusedAddon2"]
  pub const BASE_ATK_UNIT_MANAGER_FOCUSED_ADDON2_OFFSET: usize = 37208;
  #[doc = "source-name: AtkUnitManager.FocusedAddon2"]
  pub unsafe fn base_atk_unit_manager_focused_addon2_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkUnitBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_FOCUSED_ADDON2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.FocusedUnitsList"]
  pub const BASE_ATK_UNIT_MANAGER_FOCUSED_UNITS_LIST_OFFSET: usize = 28944;
  #[doc = "source-name: AtkUnitManager.FocusedUnitsList"]
  pub unsafe fn base_atk_unit_manager_focused_units_list_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkUnitList {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_FOCUSED_UNITS_LIST_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.HUDScaleDefault"]
  pub const BASE_ATK_UNIT_MANAGER_HUD_SCALE_DEFAULT_OFFSET: usize = 37740;
  #[doc = "source-name: AtkUnitManager.HUDScaleDefault"]
  pub unsafe fn base_atk_unit_manager_hud_scale_default_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_HUD_SCALE_DEFAULT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.LastScreenSize"]
  pub const BASE_ATK_UNIT_MANAGER_LAST_SCREEN_SIZE_OFFSET: usize = 37728;
  #[doc = "source-name: AtkUnitManager.LastScreenSize"]
  pub unsafe fn base_atk_unit_manager_last_screen_size_ptr(&self) -> *const crate::native::common::math::Size {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_LAST_SCREEN_SIZE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.LastScreenSizeScale"]
  pub const BASE_ATK_UNIT_MANAGER_LAST_SCREEN_SIZE_SCALE_OFFSET: usize = 37736;
  #[doc = "source-name: AtkUnitManager.LastScreenSizeScale"]
  pub unsafe fn base_atk_unit_manager_last_screen_size_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_LAST_SCREEN_SIZE_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.ManagedScreenFrame"]
  pub const BASE_ATK_UNIT_MANAGER_MANAGED_SCREEN_FRAME_OFFSET: usize = 37256;
  #[doc = "source-name: AtkUnitManager.ManagedScreenFrame"]
  pub unsafe fn base_atk_unit_manager_managed_screen_frame_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkManagedInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_MANAGED_SCREEN_FRAME_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.NumHudInitAddonIds"]
  pub const BASE_ATK_UNIT_MANAGER_NUM_HUD_INIT_ADDON_IDS_OFFSET: usize = 37778;
  #[doc = "source-name: AtkUnitManager.NumHudInitAddonIds"]
  pub unsafe fn base_atk_unit_manager_num_hud_init_addon_ids_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_NUM_HUD_INIT_ADDON_IDS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.ScreenTextBaseScale"]
  pub const BASE_ATK_UNIT_MANAGER_SCREEN_TEXT_BASE_SCALE_OFFSET: usize = 37748;
  #[doc = "source-name: AtkUnitManager.ScreenTextBaseScale"]
  pub unsafe fn base_atk_unit_manager_screen_text_base_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_SCREEN_TEXT_BASE_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.UiBaseScale"]
  pub const BASE_ATK_UNIT_MANAGER_UI_BASE_SCALE_OFFSET: usize = 37744;
  #[doc = "source-name: AtkUnitManager.UiBaseScale"]
  pub unsafe fn base_atk_unit_manager_ui_base_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_UI_BASE_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.UnitList16"]
  pub const BASE_ATK_UNIT_MANAGER_UNIT_LIST16_OFFSET: usize = 31008;
  #[doc = "source-name: AtkUnitManager.UnitList16"]
  pub unsafe fn base_atk_unit_manager_unit_list16_ptr(&self) -> *const crate::native::component::gui::AtkUnitList {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_UNIT_LIST16_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.UnitList17"]
  pub const BASE_ATK_UNIT_MANAGER_UNIT_LIST17_OFFSET: usize = 33072;
  #[doc = "source-name: AtkUnitManager.UnitList17"]
  pub unsafe fn base_atk_unit_manager_unit_list17_ptr(&self) -> *const crate::native::component::gui::AtkUnitList {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_UNIT_LIST17_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.UnitList18"]
  pub const BASE_ATK_UNIT_MANAGER_UNIT_LIST18_OFFSET: usize = 35136;
  #[doc = "source-name: AtkUnitManager.UnitList18"]
  pub unsafe fn base_atk_unit_manager_unit_list18_ptr(&self) -> *const crate::native::component::gui::AtkUnitList {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_UNIT_LIST18_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.Unk92A0"]
  pub const BASE_ATK_UNIT_MANAGER_UNK92A0_OFFSET: usize = 37536;
  #[doc = "source-name: AtkUnitManager.Unk92A0"]
  pub unsafe fn base_atk_unit_manager_unk92a0_ptr(&self) -> *const crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_UNK92A0_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager.VirtualTable"]
  pub const BASE_ATK_UNIT_MANAGER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AtkUnitManager.VirtualTable"]
  pub unsafe fn base_atk_unit_manager_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_unit_manager_members::AtkUnitManagerVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager._depthLayers"]
  pub const BASE_ATK_UNIT_MANAGER__DEPTH_LAYERS_OFFSET: usize = 48;
  #[doc = "source-name: AtkUnitManager._depthLayers"]
  pub unsafe fn base_atk_unit_manager__depth_layers_ptr(
    &self
  ) -> *const [crate::native::component::gui::AtkUnitList; 13] {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER__DEPTH_LAYERS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager._hudAnchoringTable"]
  pub const BASE_ATK_UNIT_MANAGER__HUD_ANCHORING_TABLE_OFFSET: usize = 37784;
  #[doc = "source-name: AtkUnitManager._hudAnchoringTable"]
  pub unsafe fn base_atk_unit_manager__hud_anchoring_table_ptr(
    &self
  ) -> *const [crate::native::component::gui::atk_unit_manager_members::HudAnchoringInfo; 48] {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER__HUD_ANCHORING_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager._hudInitAddonIds"]
  pub const BASE_ATK_UNIT_MANAGER__HUD_INIT_ADDON_IDS_OFFSET: usize = 37280;
  #[doc = "source-name: AtkUnitManager._hudInitAddonIds"]
  pub unsafe fn base_atk_unit_manager__hud_init_addon_ids_ptr(&self) -> *const [u16; 128] {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER__HUD_INIT_ADDON_IDS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureAtkUnitManager {
  #[doc = "source-name: AtkUnitManager._nextDrawOrderIndexes"]
  pub const BASE_ATK_UNIT_MANAGER__NEXT_DRAW_ORDER_INDEXES_OFFSET: usize = 37752;
  #[doc = "source-name: AtkUnitManager._nextDrawOrderIndexes"]
  pub unsafe fn base_atk_unit_manager__next_draw_order_indexes_ptr(&self) -> *const [u16; 13] {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_MANAGER__NEXT_DRAW_ORDER_INDEXES_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::RaptureAtkUnitManager {
  /// source-name: GetAddonByNameHash
  /// Generated native callable for GetAddonByNameHash.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_addon_by_name_hash_426b8f3bdb<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    addon_name_hash: u32
  ) -> Result<*mut crate::native::component::gui::AtkUnitBase, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_426b8f3bdbb9>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32
      ) -> *mut crate::native::component::gui::AtkUnitBase = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, addon_name_hash) });
    }
  }
}