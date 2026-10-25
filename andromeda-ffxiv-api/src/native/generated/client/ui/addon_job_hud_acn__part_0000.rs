// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AddonJobHudACN0 {
  pub __storage: [u8; 856]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud"]
  pub const ADDON_JOB_HUD_OFFSET: usize = 0;
  #[doc = "source-name: AddonJobHud"]
  pub unsafe fn addon_job_hud(&self) -> crate::native::client::ui::AddonJobHud {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDON_JOB_HUD_OFFSET).cast())
  }
  #[doc = "source-name: AddonJobHud"]
  pub unsafe fn set_addon_job_hud(&mut self, value: crate::native::client::ui::AddonJobHud) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ADDON_JOB_HUD_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: DataCurrent"]
  pub const DATA_CURRENT_OFFSET: usize = 648;
  #[doc = "source-name: DataCurrent"]
  pub unsafe fn data_current(&self) -> crate::native::client::ui::addon_job_hud_acn0_members::AetherflowACNGaugeData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DATA_CURRENT_OFFSET).cast())
  }
  #[doc = "source-name: DataCurrent"]
  pub unsafe fn set_data_current(
    &mut self,
    value: crate::native::client::ui::addon_job_hud_acn0_members::AetherflowACNGaugeData
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DATA_CURRENT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: DataPrevious"]
  pub const DATA_PREVIOUS_OFFSET: usize = 632;
  #[doc = "source-name: DataPrevious"]
  pub unsafe fn data_previous(&self) -> crate::native::client::ui::addon_job_hud_acn0_members::AetherflowACNGaugeData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DATA_PREVIOUS_OFFSET).cast())
  }
  #[doc = "source-name: DataPrevious"]
  pub unsafe fn set_data_previous(
    &mut self,
    value: crate::native::client::ui::addon_job_hud_acn0_members::AetherflowACNGaugeData
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DATA_PREVIOUS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: GaugeSimple"]
  pub const GAUGE_SIMPLE_OFFSET: usize = 760;
  #[doc = "source-name: GaugeSimple"]
  pub unsafe fn gauge_simple(&self) -> crate::native::client::ui::addon_job_hud_acn0_members::AetherflowACNGaugeSimple {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GAUGE_SIMPLE_OFFSET).cast())
  }
  #[doc = "source-name: GaugeSimple"]
  pub unsafe fn set_gauge_simple(
    &mut self,
    value: crate::native::client::ui::addon_job_hud_acn0_members::AetherflowACNGaugeSimple
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::GAUGE_SIMPLE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: GaugeStandard"]
  pub const GAUGE_STANDARD_OFFSET: usize = 664;
  #[doc = "source-name: GaugeStandard"]
  pub unsafe fn gauge_standard(&self) -> crate::native::client::ui::addon_job_hud_acn0_members::AetherflowACNGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GAUGE_STANDARD_OFFSET).cast())
  }
  #[doc = "source-name: GaugeStandard"]
  pub unsafe fn set_gauge_standard(
    &mut self,
    value: crate::native::client::ui::addon_job_hud_acn0_members::AetherflowACNGauge
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GAUGE_STANDARD_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::addon_job_hud_acn0_members::AddonJobHudACN0VirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::addon_job_hud_acn0_members::AddonJobHudACN0VirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.Alpha"]
  pub const BASE_ADDON_JOB_HUD_ALPHA_OFFSET: usize = 493;
  #[doc = "source-name: AddonJobHud.Alpha"]
  pub unsafe fn base_addon_job_hud_alpha_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_ALPHA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.AtkUnitBase"]
  pub const BASE_ADDON_JOB_HUD_ATK_UNIT_BASE_OFFSET: usize = 0;
  #[doc = "source-name: AddonJobHud.AtkUnitBase"]
  pub unsafe fn base_addon_job_hud_atk_unit_base_ptr(&self) -> *const crate::native::component::gui::AtkUnitBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_ATK_UNIT_BASE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.AtkValues"]
  pub const BASE_ADDON_JOB_HUD_ATK_VALUES_OFFSET: usize = 376;
  #[doc = "source-name: AddonJobHud.AtkValues"]
  pub unsafe fn base_addon_job_hud_atk_values_ptr(&self) -> *const *mut crate::native::component::gui::AtkValue {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_ATK_VALUES_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.AtkValuesCount"]
  pub const BASE_ADDON_JOB_HUD_ATK_VALUES_COUNT_OFFSET: usize = 482;
  #[doc = "source-name: AddonJobHud.AtkValuesCount"]
  pub unsafe fn base_addon_job_hud_atk_values_count_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_ATK_VALUES_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.BlockedParentId"]
  pub const BASE_ADDON_JOB_HUD_BLOCKED_PARENT_ID_OFFSET: usize = 490;
  #[doc = "source-name: AddonJobHud.BlockedParentId"]
  pub unsafe fn base_addon_job_hud_blocked_parent_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_BLOCKED_PARENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.CachedAtkValueStrings"]
  pub const BASE_ADDON_JOB_HUD_CACHED_ATK_VALUE_STRINGS_OFFSET: usize = 384;
  #[doc = "source-name: AddonJobHud.CachedAtkValueStrings"]
  pub unsafe fn base_addon_job_hud_cached_atk_value_strings_ptr(
    &self
  ) -> *const crate::native::std::StdVector__interopgenerator_runtime_cstringpointer {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_CACHED_ATK_VALUE_STRINGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.CollisionNodeList"]
  pub const BASE_ADDON_JOB_HUD_COLLISION_NODE_LIST_OFFSET: usize = 496;
  #[doc = "source-name: AddonJobHud.CollisionNodeList"]
  pub unsafe fn base_addon_job_hud_collision_node_list_ptr(
    &self
  ) -> *const *mut *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_COLLISION_NODE_LIST_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.CollisionNodeListCount"]
  pub const BASE_ADDON_JOB_HUD_COLLISION_NODE_LIST_COUNT_OFFSET: usize = 504;
  #[doc = "source-name: AddonJobHud.CollisionNodeListCount"]
  pub unsafe fn base_addon_job_hud_collision_node_list_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_COLLISION_NODE_LIST_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.ComponentFocusNode"]
  pub const BASE_ADDON_JOB_HUD_COMPONENT_FOCUS_NODE_OFFSET: usize = 256;
  #[doc = "source-name: AddonJobHud.ComponentFocusNode"]
  pub unsafe fn base_addon_job_hud_component_focus_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_COMPONENT_FOCUS_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.CurrentDropDownOwnerNode"]
  pub const BASE_ADDON_JOB_HUD_CURRENT_DROP_DOWN_OWNER_NODE_OFFSET: usize = 280;
  #[doc = "source-name: AddonJobHud.CurrentDropDownOwnerNode"]
  pub unsafe fn base_addon_job_hud_current_drop_down_owner_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkComponentNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_CURRENT_DROP_DOWN_OWNER_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.CursorNavigationOwnIndex"]
  pub const BASE_ADDON_JOB_HUD_CURSOR_NAVIGATION_OWN_INDEX_OFFSET: usize = 492;
  #[doc = "source-name: AddonJobHud.CursorNavigationOwnIndex"]
  pub unsafe fn base_addon_job_hud_cursor_navigation_own_index_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_CURSOR_NAVIGATION_OWN_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.CursorTarget"]
  pub const BASE_ADDON_JOB_HUD_CURSOR_TARGET_OFFSET: usize = 240;
  #[doc = "source-name: AddonJobHud.CursorTarget"]
  pub unsafe fn base_addon_job_hud_cursor_target_ptr(&self) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_CURSOR_TARGET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.DataCurrentPointer"]
  pub const BASE_ADDON_JOB_HUD_DATA_CURRENT_POINTER_OFFSET: usize = 600;
  #[doc = "source-name: AddonJobHud.DataCurrentPointer"]
  pub unsafe fn base_addon_job_hud_data_current_pointer_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::addon_job_hud_members::AddonJobHudGaugeData {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_DATA_CURRENT_POINTER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.DataPreviousPointer"]
  pub const BASE_ADDON_JOB_HUD_DATA_PREVIOUS_POINTER_OFFSET: usize = 592;
  #[doc = "source-name: AddonJobHud.DataPreviousPointer"]
  pub unsafe fn base_addon_job_hud_data_previous_pointer_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::addon_job_hud_members::AddonJobHudGaugeData {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_DATA_PREVIOUS_POINTER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.DrawOrderIndex"]
  pub const BASE_ADDON_JOB_HUD_DRAW_ORDER_INDEX_OFFSET: usize = 464;
  #[doc = "source-name: AddonJobHud.DrawOrderIndex"]
  pub unsafe fn base_addon_job_hud_draw_order_index_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_DRAW_ORDER_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.Flags198"]
  pub const BASE_ADDON_JOB_HUD_FLAGS198_OFFSET: usize = 408;
  #[doc = "source-name: AddonJobHud.Flags198"]
  pub unsafe fn base_addon_job_hud_flags198_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_FLAGS198_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.Flags1A0"]
  pub const BASE_ADDON_JOB_HUD_FLAGS1A0_OFFSET: usize = 416;
  #[doc = "source-name: AddonJobHud.Flags1A0"]
  pub unsafe fn base_addon_job_hud_flags1a0_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_FLAGS1A0_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.Flags1A1"]
  pub const BASE_ADDON_JOB_HUD_FLAGS1A1_OFFSET: usize = 417;
  #[doc = "source-name: AddonJobHud.Flags1A1"]
  pub unsafe fn base_addon_job_hud_flags1a1_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_FLAGS1A1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.Flags1A2"]
  pub const BASE_ADDON_JOB_HUD_FLAGS1A2_OFFSET: usize = 418;
  #[doc = "source-name: AddonJobHud.Flags1A2"]
  pub unsafe fn base_addon_job_hud_flags1a2_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_FLAGS1A2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.Flags1A3"]
  pub const BASE_ADDON_JOB_HUD_FLAGS1A3_OFFSET: usize = 419;
  #[doc = "source-name: AddonJobHud.Flags1A3"]
  pub unsafe fn base_addon_job_hud_flags1a3_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_FLAGS1A3_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.Flags1A4"]
  pub const BASE_ADDON_JOB_HUD_FLAGS1A4_OFFSET: usize = 420;
  #[doc = "source-name: AddonJobHud.Flags1A4"]
  pub unsafe fn base_addon_job_hud_flags1a4_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_FLAGS1A4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.Flags1A5"]
  pub const BASE_ADDON_JOB_HUD_FLAGS1A5_OFFSET: usize = 421;
  #[doc = "source-name: AddonJobHud.Flags1A5"]
  pub unsafe fn base_addon_job_hud_flags1a5_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_FLAGS1A5_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.Flags1B4"]
  pub const BASE_ADDON_JOB_HUD_FLAGS1B4_OFFSET: usize = 436;
  #[doc = "source-name: AddonJobHud.Flags1B4"]
  pub unsafe fn base_addon_job_hud_flags1b4_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_FLAGS1B4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.Flags1C8"]
  pub const BASE_ADDON_JOB_HUD_FLAGS1C8_OFFSET: usize = 456;
  #[doc = "source-name: AddonJobHud.Flags1C8"]
  pub unsafe fn base_addon_job_hud_flags1c8_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_FLAGS1C8_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.FocusNode"]
  pub const BASE_ADDON_JOB_HUD_FOCUS_NODE_OFFSET: usize = 248;
  #[doc = "source-name: AddonJobHud.FocusNode"]
  pub unsafe fn base_addon_job_hud_focus_node_ptr(&self) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_FOCUS_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.GaugeSimplePointer"]
  pub const BASE_ADDON_JOB_HUD_GAUGE_SIMPLE_POINTER_OFFSET: usize = 584;
  #[doc = "source-name: AddonJobHud.GaugeSimplePointer"]
  pub unsafe fn base_addon_job_hud_gauge_simple_pointer_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_GAUGE_SIMPLE_POINTER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.GaugeStandardPointer"]
  pub const BASE_ADDON_JOB_HUD_GAUGE_STANDARD_POINTER_OFFSET: usize = 576;
  #[doc = "source-name: AddonJobHud.GaugeStandardPointer"]
  pub unsafe fn base_addon_job_hud_gauge_standard_pointer_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_GAUGE_STANDARD_POINTER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.HUDScaleTableIndex"]
  pub const BASE_ADDON_JOB_HUD_HUD_SCALE_TABLE_INDEX_OFFSET: usize = 461;
  #[doc = "source-name: AddonJobHud.HUDScaleTableIndex"]
  pub unsafe fn base_addon_job_hud_hud_scale_table_index_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_HUD_SCALE_TABLE_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.HideTransitionDuration"]
  pub const BASE_ADDON_JOB_HUD_HIDE_TRANSITION_DURATION_OFFSET: usize = 432;
  #[doc = "source-name: AddonJobHud.HideTransitionDuration"]
  pub unsafe fn base_addon_job_hud_hide_transition_duration_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_HIDE_TRANSITION_DURATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.HideTransitionOffsetX"]
  pub const BASE_ADDON_JOB_HUD_HIDE_TRANSITION_OFFSET_X_OFFSET: usize = 476;
  #[doc = "source-name: AddonJobHud.HideTransitionOffsetX"]
  pub unsafe fn base_addon_job_hud_hide_transition_offset_x_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_HIDE_TRANSITION_OFFSET_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.HideTransitionOffsetY"]
  pub const BASE_ADDON_JOB_HUD_HIDE_TRANSITION_OFFSET_Y_OFFSET: usize = 478;
  #[doc = "source-name: AddonJobHud.HideTransitionOffsetY"]
  pub unsafe fn base_addon_job_hud_hide_transition_offset_y_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_HIDE_TRANSITION_OFFSET_Y_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.HideTransitionScale"]
  pub const BASE_ADDON_JOB_HUD_HIDE_TRANSITION_SCALE_OFFSET: usize = 448;
  #[doc = "source-name: AddonJobHud.HideTransitionScale"]
  pub unsafe fn base_addon_job_hud_hide_transition_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_HIDE_TRANSITION_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.HostId"]
  pub const BASE_ADDON_JOB_HUD_HOST_ID_OFFSET: usize = 488;
  #[doc = "source-name: AddonJobHud.HostId"]
  pub unsafe fn base_addon_job_hud_host_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_HOST_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.HudAnchoringInfoIndex"]
  pub const BASE_ADDON_JOB_HUD_HUD_ANCHORING_INFO_INDEX_OFFSET: usize = 466;
  #[doc = "source-name: AddonJobHud.HudAnchoringInfoIndex"]
  pub unsafe fn base_addon_job_hud_hud_anchoring_info_index_ptr(&self) -> *const i8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_HUD_ANCHORING_INFO_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.Id"]
  pub const BASE_ADDON_JOB_HUD_ID_OFFSET: usize = 484;
  #[doc = "source-name: AddonJobHud.Id"]
  pub unsafe fn base_addon_job_hud_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.IsConfigLoaded"]
  pub const BASE_ADDON_JOB_HUD_IS_CONFIG_LOADED_OFFSET: usize = 570;
  #[doc = "source-name: AddonJobHud.IsConfigLoaded"]
  pub unsafe fn base_addon_job_hud_is_config_loaded_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_IS_CONFIG_LOADED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.IsGaugeInitialized"]
  pub const BASE_ADDON_JOB_HUD_IS_GAUGE_INITIALIZED_OFFSET: usize = 568;
  #[doc = "source-name: AddonJobHud.IsGaugeInitialized"]
  pub unsafe fn base_addon_job_hud_is_gauge_initialized_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_IS_GAUGE_INITIALIZED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.IsSecondaryGauge"]
  pub const BASE_ADDON_JOB_HUD_IS_SECONDARY_GAUGE_OFFSET: usize = 624;
  #[doc = "source-name: AddonJobHud.IsSecondaryGauge"]
  pub unsafe fn base_addon_job_hud_is_secondary_gauge_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_IS_SECONDARY_GAUGE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.JobHudRootNode"]
  pub const BASE_ADDON_JOB_HUD_JOB_HUD_ROOT_NODE_OFFSET: usize = 608;
  #[doc = "source-name: AddonJobHud.JobHudRootNode"]
  pub unsafe fn base_addon_job_hud_job_hud_root_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_JOB_HUD_ROOT_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.NumBlockingAddons"]
  pub const BASE_ADDON_JOB_HUD_NUM_BLOCKING_ADDONS_OFFSET: usize = 441;
  #[doc = "source-name: AddonJobHud.NumBlockingAddons"]
  pub unsafe fn base_addon_job_hud_num_blocking_addons_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_NUM_BLOCKING_ADDONS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.Param"]
  pub const BASE_ADDON_JOB_HUD_PARAM_OFFSET: usize = 424;
  #[doc = "source-name: AddonJobHud.Param"]
  pub unsafe fn base_addon_job_hud_param_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_PARAM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.ParentId"]
  pub const BASE_ADDON_JOB_HUD_PARENT_ID_OFFSET: usize = 486;
  #[doc = "source-name: AddonJobHud.ParentId"]
  pub unsafe fn base_addon_job_hud_parent_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_PARENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.RootNode"]
  pub const BASE_ADDON_JOB_HUD_ROOT_NODE_OFFSET: usize = 200;
  #[doc = "source-name: AddonJobHud.RootNode"]
  pub unsafe fn base_addon_job_hud_root_node_ptr(&self) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_ROOT_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.RootNodeTween"]
  pub const BASE_ADDON_JOB_HUD_ROOT_NODE_TWEEN_OFFSET: usize = 296;
  #[doc = "source-name: AddonJobHud.RootNodeTween"]
  pub unsafe fn base_addon_job_hud_root_node_tween_ptr(&self) -> *const crate::native::component::gui::AtkSimpleTween {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_ROOT_NODE_TWEEN_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.Scale"]
  pub const BASE_ADDON_JOB_HUD_SCALE_OFFSET: usize = 452;
  #[doc = "source-name: AddonJobHud.Scale"]
  pub unsafe fn base_addon_job_hud_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.ScdResourceIndex"]
  pub const BASE_ADDON_JOB_HUD_SCD_RESOURCE_INDEX_OFFSET: usize = 460;
  #[doc = "source-name: AddonJobHud.ScdResourceIndex"]
  pub unsafe fn base_addon_job_hud_scd_resource_index_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_SCD_RESOURCE_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.ShowHideFlags"]
  pub const BASE_ADDON_JOB_HUD_SHOW_HIDE_FLAGS_OFFSET: usize = 494;
  #[doc = "source-name: AddonJobHud.ShowHideFlags"]
  pub unsafe fn base_addon_job_hud_show_hide_flags_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_SHOW_HIDE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.ShowSoundEffectId"]
  pub const BASE_ADDON_JOB_HUD_SHOW_SOUND_EFFECT_ID_OFFSET: usize = 480;
  #[doc = "source-name: AddonJobHud.ShowSoundEffectId"]
  pub unsafe fn base_addon_job_hud_show_sound_effect_id_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_SHOW_SOUND_EFFECT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.ShowTransitionDuration"]
  pub const BASE_ADDON_JOB_HUD_SHOW_TRANSITION_DURATION_OFFSET: usize = 428;
  #[doc = "source-name: AddonJobHud.ShowTransitionDuration"]
  pub unsafe fn base_addon_job_hud_show_transition_duration_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_SHOW_TRANSITION_DURATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.ShowTransitionOffsetX"]
  pub const BASE_ADDON_JOB_HUD_SHOW_TRANSITION_OFFSET_X_OFFSET: usize = 472;
  #[doc = "source-name: AddonJobHud.ShowTransitionOffsetX"]
  pub unsafe fn base_addon_job_hud_show_transition_offset_x_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_SHOW_TRANSITION_OFFSET_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.ShowTransitionOffsetY"]
  pub const BASE_ADDON_JOB_HUD_SHOW_TRANSITION_OFFSET_Y_OFFSET: usize = 474;
  #[doc = "source-name: AddonJobHud.ShowTransitionOffsetY"]
  pub unsafe fn base_addon_job_hud_show_transition_offset_y_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_SHOW_TRANSITION_OFFSET_Y_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.ShowTransitionScale"]
  pub const BASE_ADDON_JOB_HUD_SHOW_TRANSITION_SCALE_OFFSET: usize = 444;
  #[doc = "source-name: AddonJobHud.ShowTransitionScale"]
  pub unsafe fn base_addon_job_hud_show_transition_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_SHOW_TRANSITION_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.TimelineLabelSimple"]
  pub const BASE_ADDON_JOB_HUD_TIMELINE_LABEL_SIMPLE_OFFSET: usize = 620;
  #[doc = "source-name: AddonJobHud.TimelineLabelSimple"]
  pub unsafe fn base_addon_job_hud_timeline_label_simple_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_TIMELINE_LABEL_SIMPLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.TimelineLabelStandard"]
  pub const BASE_ADDON_JOB_HUD_TIMELINE_LABEL_STANDARD_OFFSET: usize = 616;
  #[doc = "source-name: AddonJobHud.TimelineLabelStandard"]
  pub unsafe fn base_addon_job_hud_timeline_label_standard_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_TIMELINE_LABEL_STANDARD_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.UiFlagsHideCount"]
  pub const BASE_ADDON_JOB_HUD_UI_FLAGS_HIDE_COUNT_OFFSET: usize = 442;
  #[doc = "source-name: AddonJobHud.UiFlagsHideCount"]
  pub unsafe fn base_addon_job_hud_ui_flags_hide_count_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_UI_FLAGS_HIDE_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.UldManager"]
  pub const BASE_ADDON_JOB_HUD_ULD_MANAGER_OFFSET: usize = 40;
  #[doc = "source-name: AddonJobHud.UldManager"]
  pub unsafe fn base_addon_job_hud_uld_manager_ptr(&self) -> *const crate::native::component::gui::AtkUldManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_ULD_MANAGER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.UseSimpleGauge"]
  pub const BASE_ADDON_JOB_HUD_USE_SIMPLE_GAUGE_OFFSET: usize = 569;
  #[doc = "source-name: AddonJobHud.UseSimpleGauge"]
  pub unsafe fn base_addon_job_hud_use_simple_gauge_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_USE_SIMPLE_GAUGE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.VirtualTable"]
  pub const BASE_ADDON_JOB_HUD_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AddonJobHud.VirtualTable"]
  pub unsafe fn base_addon_job_hud_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::addon_job_hud_members::AddonJobHudVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.VisibilityFlags"]
  pub const BASE_ADDON_JOB_HUD_VISIBILITY_FLAGS_OFFSET: usize = 462;
  #[doc = "source-name: AddonJobHud.VisibilityFlags"]
  pub unsafe fn base_addon_job_hud_visibility_flags_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_VISIBILITY_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.WidgetAlignment"]
  pub const BASE_ADDON_JOB_HUD_WIDGET_ALIGNMENT_OFFSET: usize = 184;
  #[doc = "source-name: AddonJobHud.WidgetAlignment"]
  pub unsafe fn base_addon_job_hud_widget_alignment_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkWidgetAlignment {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_WIDGET_ALIGNMENT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.WindowCollisionNode"]
  pub const BASE_ADDON_JOB_HUD_WINDOW_COLLISION_NODE_OFFSET: usize = 208;
  #[doc = "source-name: AddonJobHud.WindowCollisionNode"]
  pub unsafe fn base_addon_job_hud_window_collision_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkCollisionNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_WINDOW_COLLISION_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.WindowHeaderCollisionNode"]
  pub const BASE_ADDON_JOB_HUD_WINDOW_HEADER_COLLISION_NODE_OFFSET: usize = 216;
  #[doc = "source-name: AddonJobHud.WindowHeaderCollisionNode"]
  pub unsafe fn base_addon_job_hud_window_header_collision_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkCollisionNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_WINDOW_HEADER_COLLISION_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.WindowNode"]
  pub const BASE_ADDON_JOB_HUD_WINDOW_NODE_OFFSET: usize = 288;
  #[doc = "source-name: AddonJobHud.WindowNode"]
  pub unsafe fn base_addon_job_hud_window_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkComponentNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_WINDOW_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.X"]
  pub const BASE_ADDON_JOB_HUD_X_OFFSET: usize = 468;
  #[doc = "source-name: AddonJobHud.X"]
  pub unsafe fn base_addon_job_hud_x_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudACN0 {
  #[doc = "source-name: AddonJobHud.Y"]
  pub const BASE_ADDON_JOB_HUD_Y_OFFSET: usize = 470;
  #[doc = "source-name: AddonJobHud.Y"]
  pub unsafe fn base_addon_job_hud_y_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_Y_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AddonJobHudSCH0 {
  pub __storage: [u8; 928]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud"]
  pub const ADDON_JOB_HUD_OFFSET: usize = 0;
  #[doc = "source-name: AddonJobHud"]
  pub unsafe fn addon_job_hud(&self) -> crate::native::client::ui::AddonJobHud {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDON_JOB_HUD_OFFSET).cast())
  }
  #[doc = "source-name: AddonJobHud"]
  pub unsafe fn set_addon_job_hud(&mut self, value: crate::native::client::ui::AddonJobHud) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ADDON_JOB_HUD_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: DataCurrent"]
  pub const DATA_CURRENT_OFFSET: usize = 664;
  #[doc = "source-name: DataCurrent"]
  pub unsafe fn data_current(&self) -> crate::native::client::ui::addon_job_hud_sch0_members::FaerieGaugeData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DATA_CURRENT_OFFSET).cast())
  }
  #[doc = "source-name: DataCurrent"]
  pub unsafe fn set_data_current(
    &mut self,
    value: crate::native::client::ui::addon_job_hud_sch0_members::FaerieGaugeData
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DATA_CURRENT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: DataPrevious"]
  pub const DATA_PREVIOUS_OFFSET: usize = 632;
  #[doc = "source-name: DataPrevious"]
  pub unsafe fn data_previous(&self) -> crate::native::client::ui::addon_job_hud_sch0_members::FaerieGaugeData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DATA_PREVIOUS_OFFSET).cast())
  }
  #[doc = "source-name: DataPrevious"]
  pub unsafe fn set_data_previous(
    &mut self,
    value: crate::native::client::ui::addon_job_hud_sch0_members::FaerieGaugeData
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DATA_PREVIOUS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: GaugeSimple"]
  pub const GAUGE_SIMPLE_OFFSET: usize = 840;
  #[doc = "source-name: GaugeSimple"]
  pub unsafe fn gauge_simple(&self) -> crate::native::client::ui::addon_job_hud_sch0_members::FaerieGaugeSimple {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GAUGE_SIMPLE_OFFSET).cast())
  }
  #[doc = "source-name: GaugeSimple"]
  pub unsafe fn set_gauge_simple(
    &mut self,
    value: crate::native::client::ui::addon_job_hud_sch0_members::FaerieGaugeSimple
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::GAUGE_SIMPLE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: GaugeStandard"]
  pub const GAUGE_STANDARD_OFFSET: usize = 696;
  #[doc = "source-name: GaugeStandard"]
  pub unsafe fn gauge_standard(&self) -> crate::native::client::ui::addon_job_hud_sch0_members::FaerieGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GAUGE_STANDARD_OFFSET).cast())
  }
  #[doc = "source-name: GaugeStandard"]
  pub unsafe fn set_gauge_standard(
    &mut self,
    value: crate::native::client::ui::addon_job_hud_sch0_members::FaerieGauge
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GAUGE_STANDARD_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::addon_job_hud_sch0_members::AddonJobHudSCH0VirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::addon_job_hud_sch0_members::AddonJobHudSCH0VirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.Alpha"]
  pub const BASE_ADDON_JOB_HUD_ALPHA_OFFSET: usize = 493;
  #[doc = "source-name: AddonJobHud.Alpha"]
  pub unsafe fn base_addon_job_hud_alpha_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_ALPHA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.AtkUnitBase"]
  pub const BASE_ADDON_JOB_HUD_ATK_UNIT_BASE_OFFSET: usize = 0;
  #[doc = "source-name: AddonJobHud.AtkUnitBase"]
  pub unsafe fn base_addon_job_hud_atk_unit_base_ptr(&self) -> *const crate::native::component::gui::AtkUnitBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_ATK_UNIT_BASE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.AtkValues"]
  pub const BASE_ADDON_JOB_HUD_ATK_VALUES_OFFSET: usize = 376;
  #[doc = "source-name: AddonJobHud.AtkValues"]
  pub unsafe fn base_addon_job_hud_atk_values_ptr(&self) -> *const *mut crate::native::component::gui::AtkValue {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_ATK_VALUES_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.AtkValuesCount"]
  pub const BASE_ADDON_JOB_HUD_ATK_VALUES_COUNT_OFFSET: usize = 482;
  #[doc = "source-name: AddonJobHud.AtkValuesCount"]
  pub unsafe fn base_addon_job_hud_atk_values_count_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_ATK_VALUES_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.BlockedParentId"]
  pub const BASE_ADDON_JOB_HUD_BLOCKED_PARENT_ID_OFFSET: usize = 490;
  #[doc = "source-name: AddonJobHud.BlockedParentId"]
  pub unsafe fn base_addon_job_hud_blocked_parent_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_BLOCKED_PARENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.CachedAtkValueStrings"]
  pub const BASE_ADDON_JOB_HUD_CACHED_ATK_VALUE_STRINGS_OFFSET: usize = 384;
  #[doc = "source-name: AddonJobHud.CachedAtkValueStrings"]
  pub unsafe fn base_addon_job_hud_cached_atk_value_strings_ptr(
    &self
  ) -> *const crate::native::std::StdVector__interopgenerator_runtime_cstringpointer {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_CACHED_ATK_VALUE_STRINGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.CollisionNodeList"]
  pub const BASE_ADDON_JOB_HUD_COLLISION_NODE_LIST_OFFSET: usize = 496;
  #[doc = "source-name: AddonJobHud.CollisionNodeList"]
  pub unsafe fn base_addon_job_hud_collision_node_list_ptr(
    &self
  ) -> *const *mut *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_COLLISION_NODE_LIST_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.CollisionNodeListCount"]
  pub const BASE_ADDON_JOB_HUD_COLLISION_NODE_LIST_COUNT_OFFSET: usize = 504;
  #[doc = "source-name: AddonJobHud.CollisionNodeListCount"]
  pub unsafe fn base_addon_job_hud_collision_node_list_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_COLLISION_NODE_LIST_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.ComponentFocusNode"]
  pub const BASE_ADDON_JOB_HUD_COMPONENT_FOCUS_NODE_OFFSET: usize = 256;
  #[doc = "source-name: AddonJobHud.ComponentFocusNode"]
  pub unsafe fn base_addon_job_hud_component_focus_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_COMPONENT_FOCUS_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.CurrentDropDownOwnerNode"]
  pub const BASE_ADDON_JOB_HUD_CURRENT_DROP_DOWN_OWNER_NODE_OFFSET: usize = 280;
  #[doc = "source-name: AddonJobHud.CurrentDropDownOwnerNode"]
  pub unsafe fn base_addon_job_hud_current_drop_down_owner_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkComponentNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_CURRENT_DROP_DOWN_OWNER_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.CursorNavigationOwnIndex"]
  pub const BASE_ADDON_JOB_HUD_CURSOR_NAVIGATION_OWN_INDEX_OFFSET: usize = 492;
  #[doc = "source-name: AddonJobHud.CursorNavigationOwnIndex"]
  pub unsafe fn base_addon_job_hud_cursor_navigation_own_index_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_CURSOR_NAVIGATION_OWN_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.CursorTarget"]
  pub const BASE_ADDON_JOB_HUD_CURSOR_TARGET_OFFSET: usize = 240;
  #[doc = "source-name: AddonJobHud.CursorTarget"]
  pub unsafe fn base_addon_job_hud_cursor_target_ptr(&self) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_CURSOR_TARGET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.DataCurrentPointer"]
  pub const BASE_ADDON_JOB_HUD_DATA_CURRENT_POINTER_OFFSET: usize = 600;
  #[doc = "source-name: AddonJobHud.DataCurrentPointer"]
  pub unsafe fn base_addon_job_hud_data_current_pointer_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::addon_job_hud_members::AddonJobHudGaugeData {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_DATA_CURRENT_POINTER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.DataPreviousPointer"]
  pub const BASE_ADDON_JOB_HUD_DATA_PREVIOUS_POINTER_OFFSET: usize = 592;
  #[doc = "source-name: AddonJobHud.DataPreviousPointer"]
  pub unsafe fn base_addon_job_hud_data_previous_pointer_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::addon_job_hud_members::AddonJobHudGaugeData {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_DATA_PREVIOUS_POINTER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.DrawOrderIndex"]
  pub const BASE_ADDON_JOB_HUD_DRAW_ORDER_INDEX_OFFSET: usize = 464;
  #[doc = "source-name: AddonJobHud.DrawOrderIndex"]
  pub unsafe fn base_addon_job_hud_draw_order_index_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_DRAW_ORDER_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.Flags198"]
  pub const BASE_ADDON_JOB_HUD_FLAGS198_OFFSET: usize = 408;
  #[doc = "source-name: AddonJobHud.Flags198"]
  pub unsafe fn base_addon_job_hud_flags198_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_FLAGS198_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.Flags1A0"]
  pub const BASE_ADDON_JOB_HUD_FLAGS1A0_OFFSET: usize = 416;
  #[doc = "source-name: AddonJobHud.Flags1A0"]
  pub unsafe fn base_addon_job_hud_flags1a0_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_FLAGS1A0_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.Flags1A1"]
  pub const BASE_ADDON_JOB_HUD_FLAGS1A1_OFFSET: usize = 417;
  #[doc = "source-name: AddonJobHud.Flags1A1"]
  pub unsafe fn base_addon_job_hud_flags1a1_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_FLAGS1A1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.Flags1A2"]
  pub const BASE_ADDON_JOB_HUD_FLAGS1A2_OFFSET: usize = 418;
  #[doc = "source-name: AddonJobHud.Flags1A2"]
  pub unsafe fn base_addon_job_hud_flags1a2_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_FLAGS1A2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.Flags1A3"]
  pub const BASE_ADDON_JOB_HUD_FLAGS1A3_OFFSET: usize = 419;
  #[doc = "source-name: AddonJobHud.Flags1A3"]
  pub unsafe fn base_addon_job_hud_flags1a3_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_FLAGS1A3_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.Flags1A4"]
  pub const BASE_ADDON_JOB_HUD_FLAGS1A4_OFFSET: usize = 420;
  #[doc = "source-name: AddonJobHud.Flags1A4"]
  pub unsafe fn base_addon_job_hud_flags1a4_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_FLAGS1A4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.Flags1A5"]
  pub const BASE_ADDON_JOB_HUD_FLAGS1A5_OFFSET: usize = 421;
  #[doc = "source-name: AddonJobHud.Flags1A5"]
  pub unsafe fn base_addon_job_hud_flags1a5_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_FLAGS1A5_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.Flags1B4"]
  pub const BASE_ADDON_JOB_HUD_FLAGS1B4_OFFSET: usize = 436;
  #[doc = "source-name: AddonJobHud.Flags1B4"]
  pub unsafe fn base_addon_job_hud_flags1b4_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_FLAGS1B4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.Flags1C8"]
  pub const BASE_ADDON_JOB_HUD_FLAGS1C8_OFFSET: usize = 456;
  #[doc = "source-name: AddonJobHud.Flags1C8"]
  pub unsafe fn base_addon_job_hud_flags1c8_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_FLAGS1C8_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.FocusNode"]
  pub const BASE_ADDON_JOB_HUD_FOCUS_NODE_OFFSET: usize = 248;
  #[doc = "source-name: AddonJobHud.FocusNode"]
  pub unsafe fn base_addon_job_hud_focus_node_ptr(&self) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_FOCUS_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.GaugeSimplePointer"]
  pub const BASE_ADDON_JOB_HUD_GAUGE_SIMPLE_POINTER_OFFSET: usize = 584;
  #[doc = "source-name: AddonJobHud.GaugeSimplePointer"]
  pub unsafe fn base_addon_job_hud_gauge_simple_pointer_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_GAUGE_SIMPLE_POINTER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.GaugeStandardPointer"]
  pub const BASE_ADDON_JOB_HUD_GAUGE_STANDARD_POINTER_OFFSET: usize = 576;
  #[doc = "source-name: AddonJobHud.GaugeStandardPointer"]
  pub unsafe fn base_addon_job_hud_gauge_standard_pointer_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_GAUGE_STANDARD_POINTER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.HUDScaleTableIndex"]
  pub const BASE_ADDON_JOB_HUD_HUD_SCALE_TABLE_INDEX_OFFSET: usize = 461;
  #[doc = "source-name: AddonJobHud.HUDScaleTableIndex"]
  pub unsafe fn base_addon_job_hud_hud_scale_table_index_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_HUD_SCALE_TABLE_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.HideTransitionDuration"]
  pub const BASE_ADDON_JOB_HUD_HIDE_TRANSITION_DURATION_OFFSET: usize = 432;
  #[doc = "source-name: AddonJobHud.HideTransitionDuration"]
  pub unsafe fn base_addon_job_hud_hide_transition_duration_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_HIDE_TRANSITION_DURATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.HideTransitionOffsetX"]
  pub const BASE_ADDON_JOB_HUD_HIDE_TRANSITION_OFFSET_X_OFFSET: usize = 476;
  #[doc = "source-name: AddonJobHud.HideTransitionOffsetX"]
  pub unsafe fn base_addon_job_hud_hide_transition_offset_x_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_HIDE_TRANSITION_OFFSET_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.HideTransitionOffsetY"]
  pub const BASE_ADDON_JOB_HUD_HIDE_TRANSITION_OFFSET_Y_OFFSET: usize = 478;
  #[doc = "source-name: AddonJobHud.HideTransitionOffsetY"]
  pub unsafe fn base_addon_job_hud_hide_transition_offset_y_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_HIDE_TRANSITION_OFFSET_Y_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.HideTransitionScale"]
  pub const BASE_ADDON_JOB_HUD_HIDE_TRANSITION_SCALE_OFFSET: usize = 448;
  #[doc = "source-name: AddonJobHud.HideTransitionScale"]
  pub unsafe fn base_addon_job_hud_hide_transition_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_HIDE_TRANSITION_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.HostId"]
  pub const BASE_ADDON_JOB_HUD_HOST_ID_OFFSET: usize = 488;
  #[doc = "source-name: AddonJobHud.HostId"]
  pub unsafe fn base_addon_job_hud_host_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_HOST_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.HudAnchoringInfoIndex"]
  pub const BASE_ADDON_JOB_HUD_HUD_ANCHORING_INFO_INDEX_OFFSET: usize = 466;
  #[doc = "source-name: AddonJobHud.HudAnchoringInfoIndex"]
  pub unsafe fn base_addon_job_hud_hud_anchoring_info_index_ptr(&self) -> *const i8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_HUD_ANCHORING_INFO_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.Id"]
  pub const BASE_ADDON_JOB_HUD_ID_OFFSET: usize = 484;
  #[doc = "source-name: AddonJobHud.Id"]
  pub unsafe fn base_addon_job_hud_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.IsConfigLoaded"]
  pub const BASE_ADDON_JOB_HUD_IS_CONFIG_LOADED_OFFSET: usize = 570;
  #[doc = "source-name: AddonJobHud.IsConfigLoaded"]
  pub unsafe fn base_addon_job_hud_is_config_loaded_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_IS_CONFIG_LOADED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.IsGaugeInitialized"]
  pub const BASE_ADDON_JOB_HUD_IS_GAUGE_INITIALIZED_OFFSET: usize = 568;
  #[doc = "source-name: AddonJobHud.IsGaugeInitialized"]
  pub unsafe fn base_addon_job_hud_is_gauge_initialized_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_IS_GAUGE_INITIALIZED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.IsSecondaryGauge"]
  pub const BASE_ADDON_JOB_HUD_IS_SECONDARY_GAUGE_OFFSET: usize = 624;
  #[doc = "source-name: AddonJobHud.IsSecondaryGauge"]
  pub unsafe fn base_addon_job_hud_is_secondary_gauge_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_IS_SECONDARY_GAUGE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.JobHudRootNode"]
  pub const BASE_ADDON_JOB_HUD_JOB_HUD_ROOT_NODE_OFFSET: usize = 608;
  #[doc = "source-name: AddonJobHud.JobHudRootNode"]
  pub unsafe fn base_addon_job_hud_job_hud_root_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_JOB_HUD_ROOT_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.NumBlockingAddons"]
  pub const BASE_ADDON_JOB_HUD_NUM_BLOCKING_ADDONS_OFFSET: usize = 441;
  #[doc = "source-name: AddonJobHud.NumBlockingAddons"]
  pub unsafe fn base_addon_job_hud_num_blocking_addons_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_NUM_BLOCKING_ADDONS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.Param"]
  pub const BASE_ADDON_JOB_HUD_PARAM_OFFSET: usize = 424;
  #[doc = "source-name: AddonJobHud.Param"]
  pub unsafe fn base_addon_job_hud_param_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_PARAM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.ParentId"]
  pub const BASE_ADDON_JOB_HUD_PARENT_ID_OFFSET: usize = 486;
  #[doc = "source-name: AddonJobHud.ParentId"]
  pub unsafe fn base_addon_job_hud_parent_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_PARENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.RootNode"]
  pub const BASE_ADDON_JOB_HUD_ROOT_NODE_OFFSET: usize = 200;
  #[doc = "source-name: AddonJobHud.RootNode"]
  pub unsafe fn base_addon_job_hud_root_node_ptr(&self) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_ROOT_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.RootNodeTween"]
  pub const BASE_ADDON_JOB_HUD_ROOT_NODE_TWEEN_OFFSET: usize = 296;
  #[doc = "source-name: AddonJobHud.RootNodeTween"]
  pub unsafe fn base_addon_job_hud_root_node_tween_ptr(&self) -> *const crate::native::component::gui::AtkSimpleTween {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_ROOT_NODE_TWEEN_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.Scale"]
  pub const BASE_ADDON_JOB_HUD_SCALE_OFFSET: usize = 452;
  #[doc = "source-name: AddonJobHud.Scale"]
  pub unsafe fn base_addon_job_hud_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.ScdResourceIndex"]
  pub const BASE_ADDON_JOB_HUD_SCD_RESOURCE_INDEX_OFFSET: usize = 460;
  #[doc = "source-name: AddonJobHud.ScdResourceIndex"]
  pub unsafe fn base_addon_job_hud_scd_resource_index_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_SCD_RESOURCE_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.ShowHideFlags"]
  pub const BASE_ADDON_JOB_HUD_SHOW_HIDE_FLAGS_OFFSET: usize = 494;
  #[doc = "source-name: AddonJobHud.ShowHideFlags"]
  pub unsafe fn base_addon_job_hud_show_hide_flags_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_SHOW_HIDE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.ShowSoundEffectId"]
  pub const BASE_ADDON_JOB_HUD_SHOW_SOUND_EFFECT_ID_OFFSET: usize = 480;
  #[doc = "source-name: AddonJobHud.ShowSoundEffectId"]
  pub unsafe fn base_addon_job_hud_show_sound_effect_id_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_SHOW_SOUND_EFFECT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.ShowTransitionDuration"]
  pub const BASE_ADDON_JOB_HUD_SHOW_TRANSITION_DURATION_OFFSET: usize = 428;
  #[doc = "source-name: AddonJobHud.ShowTransitionDuration"]
  pub unsafe fn base_addon_job_hud_show_transition_duration_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_SHOW_TRANSITION_DURATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.ShowTransitionOffsetX"]
  pub const BASE_ADDON_JOB_HUD_SHOW_TRANSITION_OFFSET_X_OFFSET: usize = 472;
  #[doc = "source-name: AddonJobHud.ShowTransitionOffsetX"]
  pub unsafe fn base_addon_job_hud_show_transition_offset_x_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_SHOW_TRANSITION_OFFSET_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.ShowTransitionOffsetY"]
  pub const BASE_ADDON_JOB_HUD_SHOW_TRANSITION_OFFSET_Y_OFFSET: usize = 474;
  #[doc = "source-name: AddonJobHud.ShowTransitionOffsetY"]
  pub unsafe fn base_addon_job_hud_show_transition_offset_y_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_SHOW_TRANSITION_OFFSET_Y_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.ShowTransitionScale"]
  pub const BASE_ADDON_JOB_HUD_SHOW_TRANSITION_SCALE_OFFSET: usize = 444;
  #[doc = "source-name: AddonJobHud.ShowTransitionScale"]
  pub unsafe fn base_addon_job_hud_show_transition_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_SHOW_TRANSITION_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.TimelineLabelSimple"]
  pub const BASE_ADDON_JOB_HUD_TIMELINE_LABEL_SIMPLE_OFFSET: usize = 620;
  #[doc = "source-name: AddonJobHud.TimelineLabelSimple"]
  pub unsafe fn base_addon_job_hud_timeline_label_simple_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_TIMELINE_LABEL_SIMPLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.TimelineLabelStandard"]
  pub const BASE_ADDON_JOB_HUD_TIMELINE_LABEL_STANDARD_OFFSET: usize = 616;
  #[doc = "source-name: AddonJobHud.TimelineLabelStandard"]
  pub unsafe fn base_addon_job_hud_timeline_label_standard_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_TIMELINE_LABEL_STANDARD_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.UiFlagsHideCount"]
  pub const BASE_ADDON_JOB_HUD_UI_FLAGS_HIDE_COUNT_OFFSET: usize = 442;
  #[doc = "source-name: AddonJobHud.UiFlagsHideCount"]
  pub unsafe fn base_addon_job_hud_ui_flags_hide_count_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_UI_FLAGS_HIDE_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.UldManager"]
  pub const BASE_ADDON_JOB_HUD_ULD_MANAGER_OFFSET: usize = 40;
  #[doc = "source-name: AddonJobHud.UldManager"]
  pub unsafe fn base_addon_job_hud_uld_manager_ptr(&self) -> *const crate::native::component::gui::AtkUldManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_ULD_MANAGER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.UseSimpleGauge"]
  pub const BASE_ADDON_JOB_HUD_USE_SIMPLE_GAUGE_OFFSET: usize = 569;
  #[doc = "source-name: AddonJobHud.UseSimpleGauge"]
  pub unsafe fn base_addon_job_hud_use_simple_gauge_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_USE_SIMPLE_GAUGE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.VirtualTable"]
  pub const BASE_ADDON_JOB_HUD_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AddonJobHud.VirtualTable"]
  pub unsafe fn base_addon_job_hud_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::addon_job_hud_members::AddonJobHudVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.VisibilityFlags"]
  pub const BASE_ADDON_JOB_HUD_VISIBILITY_FLAGS_OFFSET: usize = 462;
  #[doc = "source-name: AddonJobHud.VisibilityFlags"]
  pub unsafe fn base_addon_job_hud_visibility_flags_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_VISIBILITY_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.WidgetAlignment"]
  pub const BASE_ADDON_JOB_HUD_WIDGET_ALIGNMENT_OFFSET: usize = 184;
  #[doc = "source-name: AddonJobHud.WidgetAlignment"]
  pub unsafe fn base_addon_job_hud_widget_alignment_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkWidgetAlignment {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_WIDGET_ALIGNMENT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.WindowCollisionNode"]
  pub const BASE_ADDON_JOB_HUD_WINDOW_COLLISION_NODE_OFFSET: usize = 208;
  #[doc = "source-name: AddonJobHud.WindowCollisionNode"]
  pub unsafe fn base_addon_job_hud_window_collision_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkCollisionNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_WINDOW_COLLISION_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.WindowHeaderCollisionNode"]
  pub const BASE_ADDON_JOB_HUD_WINDOW_HEADER_COLLISION_NODE_OFFSET: usize = 216;
  #[doc = "source-name: AddonJobHud.WindowHeaderCollisionNode"]
  pub unsafe fn base_addon_job_hud_window_header_collision_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkCollisionNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_WINDOW_HEADER_COLLISION_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.WindowNode"]
  pub const BASE_ADDON_JOB_HUD_WINDOW_NODE_OFFSET: usize = 288;
  #[doc = "source-name: AddonJobHud.WindowNode"]
  pub unsafe fn base_addon_job_hud_window_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkComponentNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_WINDOW_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.X"]
  pub const BASE_ADDON_JOB_HUD_X_OFFSET: usize = 468;
  #[doc = "source-name: AddonJobHud.X"]
  pub unsafe fn base_addon_job_hud_x_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSCH0 {
  #[doc = "source-name: AddonJobHud.Y"]
  pub const BASE_ADDON_JOB_HUD_Y_OFFSET: usize = 470;
  #[doc = "source-name: AddonJobHud.Y"]
  pub unsafe fn base_addon_job_hud_y_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_Y_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AddonJobHudSMN0 {
  pub __storage: [u8; 776]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSMN0 {
  #[doc = "source-name: AddonJobHud"]
  pub const ADDON_JOB_HUD_OFFSET: usize = 0;
  #[doc = "source-name: AddonJobHud"]
  pub unsafe fn addon_job_hud(&self) -> crate::native::client::ui::AddonJobHud {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDON_JOB_HUD_OFFSET).cast())
  }
  #[doc = "source-name: AddonJobHud"]
  pub unsafe fn set_addon_job_hud(&mut self, value: crate::native::client::ui::AddonJobHud) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ADDON_JOB_HUD_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSMN0 {
  #[doc = "source-name: DataCurrent"]
  pub const DATA_CURRENT_OFFSET: usize = 648;
  #[doc = "source-name: DataCurrent"]
  pub unsafe fn data_current(&self) -> crate::native::client::ui::addon_job_hud_smn0_members::AetherflowSMNGaugeData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DATA_CURRENT_OFFSET).cast())
  }
  #[doc = "source-name: DataCurrent"]
  pub unsafe fn set_data_current(
    &mut self,
    value: crate::native::client::ui::addon_job_hud_smn0_members::AetherflowSMNGaugeData
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DATA_CURRENT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSMN0 {
  #[doc = "source-name: DataPrevious"]
  pub const DATA_PREVIOUS_OFFSET: usize = 632;
  #[doc = "source-name: DataPrevious"]
  pub unsafe fn data_previous(&self) -> crate::native::client::ui::addon_job_hud_smn0_members::AetherflowSMNGaugeData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DATA_PREVIOUS_OFFSET).cast())
  }
  #[doc = "source-name: DataPrevious"]
  pub unsafe fn set_data_previous(
    &mut self,
    value: crate::native::client::ui::addon_job_hud_smn0_members::AetherflowSMNGaugeData
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DATA_PREVIOUS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSMN0 {
  #[doc = "source-name: GaugeSimple"]
  pub const GAUGE_SIMPLE_OFFSET: usize = 720;
  #[doc = "source-name: GaugeSimple"]
  pub unsafe fn gauge_simple(&self) -> crate::native::client::ui::addon_job_hud_smn0_members::AetherflowSMNGaugeSimple {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GAUGE_SIMPLE_OFFSET).cast())
  }
  #[doc = "source-name: GaugeSimple"]
  pub unsafe fn set_gauge_simple(
    &mut self,
    value: crate::native::client::ui::addon_job_hud_smn0_members::AetherflowSMNGaugeSimple
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::GAUGE_SIMPLE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSMN0 {
  #[doc = "source-name: GaugeStandard"]
  pub const GAUGE_STANDARD_OFFSET: usize = 664;
  #[doc = "source-name: GaugeStandard"]
  pub unsafe fn gauge_standard(&self) -> crate::native::client::ui::addon_job_hud_smn0_members::AetherflowSMNGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GAUGE_STANDARD_OFFSET).cast())
  }
  #[doc = "source-name: GaugeStandard"]
  pub unsafe fn set_gauge_standard(
    &mut self,
    value: crate::native::client::ui::addon_job_hud_smn0_members::AetherflowSMNGauge
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GAUGE_STANDARD_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSMN0 {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::addon_job_hud_smn0_members::AddonJobHudSMN0VirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::addon_job_hud_smn0_members::AddonJobHudSMN0VirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSMN0 {
  #[doc = "source-name: AddonJobHud.Alpha"]
  pub const BASE_ADDON_JOB_HUD_ALPHA_OFFSET: usize = 493;
  #[doc = "source-name: AddonJobHud.Alpha"]
  pub unsafe fn base_addon_job_hud_alpha_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_ALPHA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSMN0 {
  #[doc = "source-name: AddonJobHud.AtkUnitBase"]
  pub const BASE_ADDON_JOB_HUD_ATK_UNIT_BASE_OFFSET: usize = 0;
  #[doc = "source-name: AddonJobHud.AtkUnitBase"]
  pub unsafe fn base_addon_job_hud_atk_unit_base_ptr(&self) -> *const crate::native::component::gui::AtkUnitBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_ATK_UNIT_BASE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSMN0 {
  #[doc = "source-name: AddonJobHud.AtkValues"]
  pub const BASE_ADDON_JOB_HUD_ATK_VALUES_OFFSET: usize = 376;
  #[doc = "source-name: AddonJobHud.AtkValues"]
  pub unsafe fn base_addon_job_hud_atk_values_ptr(&self) -> *const *mut crate::native::component::gui::AtkValue {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_ATK_VALUES_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSMN0 {
  #[doc = "source-name: AddonJobHud.AtkValuesCount"]
  pub const BASE_ADDON_JOB_HUD_ATK_VALUES_COUNT_OFFSET: usize = 482;
  #[doc = "source-name: AddonJobHud.AtkValuesCount"]
  pub unsafe fn base_addon_job_hud_atk_values_count_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_ATK_VALUES_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSMN0 {
  #[doc = "source-name: AddonJobHud.BlockedParentId"]
  pub const BASE_ADDON_JOB_HUD_BLOCKED_PARENT_ID_OFFSET: usize = 490;
  #[doc = "source-name: AddonJobHud.BlockedParentId"]
  pub unsafe fn base_addon_job_hud_blocked_parent_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_BLOCKED_PARENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonJobHudSMN0 {
  #[doc = "source-name: AddonJobHud.CachedAtkValueStrings"]
  pub const BASE_ADDON_JOB_HUD_CACHED_ATK_VALUE_STRINGS_OFFSET: usize = 384;
  #[doc = "source-name: AddonJobHud.CachedAtkValueStrings"]
  pub unsafe fn base_addon_job_hud_cached_atk_value_strings_ptr(
    &self
  ) -> *const crate::native::std::StdVector__interopgenerator_runtime_cstringpointer {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_CACHED_ATK_VALUE_STRINGS_OFFSET)
      .cast()
  }
}
