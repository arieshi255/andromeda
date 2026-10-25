// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ActionCrossSelect(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionCrossSelect {
  #[doc = "source-name: DoubleCrossLeft"]
  pub const DOUBLE_CROSS_LEFT: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionCrossSelect {
  #[doc = "source-name: DoubleCrossRight"]
  pub const DOUBLE_CROSS_RIGHT: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionCrossSelect {
  #[doc = "source-name: LR"]
  pub const LR: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionCrossSelect {
  #[doc = "source-name: Left"]
  pub const LEFT: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionCrossSelect {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionCrossSelect {
  #[doc = "source-name: RL"]
  pub const RL: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionCrossSelect {
  #[doc = "source-name: Right"]
  pub const RIGHT: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionCrossSelect {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AddonActionCross {
  pub __storage: [u8; 1840]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AACRootNode"]
  pub const AAC_ROOT_NODE_OFFSET: usize = 1768;
  #[doc = "source-name: AACRootNode"]
  pub unsafe fn aac_root_node(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AAC_ROOT_NODE_OFFSET).cast())
  }
  #[doc = "source-name: AACRootNode"]
  pub unsafe fn set_aac_root_node(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::AAC_ROOT_NODE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase"]
  pub const ADDON_ACTION_BAR_BASE_OFFSET: usize = 0;
  #[doc = "source-name: AddonActionBarBase"]
  pub unsafe fn addon_action_bar_base(&self) -> crate::native::client::ui::AddonActionBarBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDON_ACTION_BAR_BASE_OFFSET).cast())
  }
  #[doc = "source-name: AddonActionBarBase"]
  pub unsafe fn set_addon_action_bar_base(&mut self, value: crate::native::client::ui::AddonActionBarBase) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ADDON_ACTION_BAR_BASE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AlphaActive"]
  pub const ALPHA_ACTIVE_OFFSET: usize = 1833;
  #[doc = "source-name: AlphaActive"]
  pub unsafe fn alpha_active(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ALPHA_ACTIVE_OFFSET).cast())
  }
  #[doc = "source-name: AlphaActive"]
  pub unsafe fn set_alpha_active(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ALPHA_ACTIVE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AlphaInactive"]
  pub const ALPHA_INACTIVE_OFFSET: usize = 1834;
  #[doc = "source-name: AlphaInactive"]
  pub unsafe fn alpha_inactive(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ALPHA_INACTIVE_OFFSET).cast())
  }
  #[doc = "source-name: AlphaInactive"]
  pub unsafe fn set_alpha_inactive(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ALPHA_INACTIVE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AlphaStandard"]
  pub const ALPHA_STANDARD_OFFSET: usize = 1832;
  #[doc = "source-name: AlphaStandard"]
  pub unsafe fn alpha_standard(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ALPHA_STANDARD_OFFSET).cast())
  }
  #[doc = "source-name: AlphaStandard"]
  pub unsafe fn set_alpha_standard(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ALPHA_STANDARD_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AlternateDisplayType"]
  pub const ALTERNATE_DISPLAY_TYPE_OFFSET: usize = 1830;
  #[doc = "source-name: AlternateDisplayType"]
  pub unsafe fn alternate_display_type(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ALTERNATE_DISPLAY_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: AlternateDisplayType"]
  pub unsafe fn set_alternate_display_type(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ALTERNATE_DISPLAY_TYPE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: ButtonMask"]
  pub const BUTTON_MASK_OFFSET: usize = 1792;
  #[doc = "source-name: ButtonMask"]
  pub unsafe fn button_mask(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BUTTON_MASK_OFFSET).cast())
  }
  #[doc = "source-name: ButtonMask"]
  pub unsafe fn set_button_mask(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BUTTON_MASK_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: ChangeSet"]
  pub const CHANGE_SET_OFFSET: usize = 608;
  #[doc = "source-name: ChangeSet"]
  pub unsafe fn change_set(&self) -> crate::native::client::ui::addon_action_cross_members::ChangeSetUI {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHANGE_SET_OFFSET).cast())
  }
  #[doc = "source-name: ChangeSet"]
  pub unsafe fn set_change_set(&mut self, value: crate::native::client::ui::addon_action_cross_members::ChangeSetUI) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CHANGE_SET_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: ContainerNode"]
  pub const CONTAINER_NODE_OFFSET: usize = 1776;
  #[doc = "source-name: ContainerNode"]
  pub unsafe fn container_node(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTAINER_NODE_OFFSET).cast())
  }
  #[doc = "source-name: ContainerNode"]
  pub unsafe fn set_container_node(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTAINER_NODE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: ControlGuideActionButtons"]
  pub const CONTROL_GUIDE_ACTION_BUTTONS_OFFSET: usize = 1424;
  #[doc = "source-name: ControlGuideActionButtons"]
  pub unsafe fn control_guide_action_buttons(
    &self
  ) -> crate::native::client::ui::addon_action_cross_members::ControlGuide {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONTROL_GUIDE_ACTION_BUTTONS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ControlGuideActionButtons"]
  pub unsafe fn set_control_guide_action_buttons(
    &mut self,
    value: crate::native::client::ui::addon_action_cross_members::ControlGuide
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONTROL_GUIDE_ACTION_BUTTONS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: ControlGuideDpad"]
  pub const CONTROL_GUIDE_DPAD_OFFSET: usize = 1352;
  #[doc = "source-name: ControlGuideDpad"]
  pub unsafe fn control_guide_dpad(&self) -> crate::native::client::ui::addon_action_cross_members::ControlGuide {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTROL_GUIDE_DPAD_OFFSET).cast())
  }
  #[doc = "source-name: ControlGuideDpad"]
  pub unsafe fn set_control_guide_dpad(
    &mut self,
    value: crate::native::client::ui::addon_action_cross_members::ControlGuide
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTROL_GUIDE_DPAD_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: ControlGuideEditComponent"]
  pub const CONTROL_GUIDE_EDIT_COMPONENT_OFFSET: usize = 1504;
  #[doc = "source-name: ControlGuideEditComponent"]
  pub unsafe fn control_guide_edit_component(&self) -> *mut crate::native::component::gui::AtkComponentBase {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONTROL_GUIDE_EDIT_COMPONENT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ControlGuideEditComponent"]
  pub unsafe fn set_control_guide_edit_component(
    &mut self,
    value: *mut crate::native::component::gui::AtkComponentBase
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONTROL_GUIDE_EDIT_COMPONENT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: DisplayChangeSet"]
  pub const DISPLAY_CHANGE_SET_OFFSET: usize = 1827;
  #[doc = "source-name: DisplayChangeSet"]
  pub unsafe fn display_change_set(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DISPLAY_CHANGE_SET_OFFSET).cast())
  }
  #[doc = "source-name: DisplayChangeSet"]
  pub unsafe fn set_display_change_set(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DISPLAY_CHANGE_SET_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: DisplayPetBarCross"]
  pub const DISPLAY_PET_BAR_CROSS_OFFSET: usize = 1828;
  #[doc = "source-name: DisplayPetBarCross"]
  pub unsafe fn display_pet_bar_cross(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DISPLAY_PET_BAR_CROSS_OFFSET).cast())
  }
  #[doc = "source-name: DisplayPetBarCross"]
  pub unsafe fn set_display_pet_bar_cross(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DISPLAY_PET_BAR_CROSS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: ExpandedHoldMapValueLR"]
  pub const EXPANDED_HOLD_MAP_VALUE_LR_OFFSET: usize = 1800;
  #[doc = "source-name: ExpandedHoldMapValueLR"]
  pub unsafe fn expanded_hold_map_value_lr(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::EXPANDED_HOLD_MAP_VALUE_LR_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ExpandedHoldMapValueLR"]
  pub unsafe fn set_expanded_hold_map_value_lr(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EXPANDED_HOLD_MAP_VALUE_LR_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: ExpandedHoldMapValueRL"]
  pub const EXPANDED_HOLD_MAP_VALUE_RL_OFFSET: usize = 1804;
  #[doc = "source-name: ExpandedHoldMapValueRL"]
  pub unsafe fn expanded_hold_map_value_rl(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::EXPANDED_HOLD_MAP_VALUE_RL_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ExpandedHoldMapValueRL"]
  pub unsafe fn set_expanded_hold_map_value_rl(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EXPANDED_HOLD_MAP_VALUE_RL_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: InEditMode"]
  pub const IN_EDIT_MODE_OFFSET: usize = 1824;
  #[doc = "source-name: InEditMode"]
  pub unsafe fn in_edit_mode(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IN_EDIT_MODE_OFFSET).cast())
  }
  #[doc = "source-name: InEditMode"]
  pub unsafe fn set_in_edit_mode(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IN_EDIT_MODE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: OverrideHidden"]
  pub const OVERRIDE_HIDDEN_OFFSET: usize = 1831;
  #[doc = "source-name: OverrideHidden"]
  pub unsafe fn override_hidden(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OVERRIDE_HIDDEN_OFFSET).cast())
  }
  #[doc = "source-name: OverrideHidden"]
  pub unsafe fn set_override_hidden(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::OVERRIDE_HIDDEN_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: PadlockCheckbox"]
  pub const PADLOCK_CHECKBOX_OFFSET: usize = 960;
  #[doc = "source-name: PadlockCheckbox"]
  pub unsafe fn padlock_checkbox(&self) -> *mut crate::native::component::gui::AtkComponentCheckBox {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PADLOCK_CHECKBOX_OFFSET).cast())
  }
  #[doc = "source-name: PadlockCheckbox"]
  pub unsafe fn set_padlock_checkbox(&mut self, value: *mut crate::native::component::gui::AtkComponentCheckBox) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PADLOCK_CHECKBOX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: PadlockNode"]
  pub const PADLOCK_NODE_OFFSET: usize = 952;
  #[doc = "source-name: PadlockNode"]
  pub unsafe fn padlock_node(&self) -> *mut crate::native::component::gui::AtkComponentNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PADLOCK_NODE_OFFSET).cast())
  }
  #[doc = "source-name: PadlockNode"]
  pub unsafe fn set_padlock_node(&mut self, value: *mut crate::native::component::gui::AtkComponentNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PADLOCK_NODE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: SelectedDoubleCrossLeft"]
  pub const SELECTED_DOUBLE_CROSS_LEFT_OFFSET: usize = 1808;
  #[doc = "source-name: SelectedDoubleCrossLeft"]
  pub unsafe fn selected_double_cross_left(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SELECTED_DOUBLE_CROSS_LEFT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SelectedDoubleCrossLeft"]
  pub unsafe fn set_selected_double_cross_left(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECTED_DOUBLE_CROSS_LEFT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: SelectedDoubleCrossRight"]
  pub const SELECTED_DOUBLE_CROSS_RIGHT_OFFSET: usize = 1812;
  #[doc = "source-name: SelectedDoubleCrossRight"]
  pub unsafe fn selected_double_cross_right(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SELECTED_DOUBLE_CROSS_RIGHT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SelectedDoubleCrossRight"]
  pub unsafe fn set_selected_double_cross_right(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECTED_DOUBLE_CROSS_RIGHT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: SelectedLeft"]
  pub const SELECTED_LEFT_OFFSET: usize = 1825;
  #[doc = "source-name: SelectedLeft"]
  pub unsafe fn selected_left(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_LEFT_OFFSET).cast())
  }
  #[doc = "source-name: SelectedLeft"]
  pub unsafe fn set_selected_left(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_LEFT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: SelectedRight"]
  pub const SELECTED_RIGHT_OFFSET: usize = 1826;
  #[doc = "source-name: SelectedRight"]
  pub unsafe fn selected_right(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_RIGHT_OFFSET).cast())
  }
  #[doc = "source-name: SelectedRight"]
  pub unsafe fn set_selected_right(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_RIGHT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: SetNumIconNode"]
  pub const SET_NUM_ICON_NODE_OFFSET: usize = 1496;
  #[doc = "source-name: SetNumIconNode"]
  pub unsafe fn set_num_icon_node(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SET_NUM_ICON_NODE_OFFSET).cast())
  }
  #[doc = "source-name: SetNumIconNode"]
  pub unsafe fn set_set_num_icon_node(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SET_NUM_ICON_NODE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::addon_action_cross_members::AddonActionCrossVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::addon_action_cross_members::AddonActionCrossVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: _slotGroups"]
  pub const _SLOT_GROUPS_OFFSET: usize = 968;
  #[doc = "source-name: _slotGroups"]
  pub unsafe fn _slot_groups(&self) -> [crate::native::client::ui::addon_action_cross_members::SlotGroup; 4] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_SLOT_GROUPS_OFFSET).cast())
  }
  #[doc = "source-name: _slotGroups"]
  pub unsafe fn set__slot_groups(
    &mut self,
    value: [crate::native::client::ui::addon_action_cross_members::SlotGroup; 4]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_SLOT_GROUPS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.ActionBarSlotVector"]
  pub const BASE_ADDON_ACTION_BAR_BASE_ACTION_BAR_SLOT_VECTOR_OFFSET: usize = 568;
  #[doc = "source-name: AddonActionBarBase.ActionBarSlotVector"]
  pub unsafe fn base_addon_action_bar_base_action_bar_slot_vector_ptr(
    &self
  ) -> *const crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_actionbarslot {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_ACTION_BAR_SLOT_VECTOR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.Alpha"]
  pub const BASE_ADDON_ACTION_BAR_BASE_ALPHA_OFFSET: usize = 493;
  #[doc = "source-name: AddonActionBarBase.Alpha"]
  pub unsafe fn base_addon_action_bar_base_alpha_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_ALPHA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.AtkUnitBase"]
  pub const BASE_ADDON_ACTION_BAR_BASE_ATK_UNIT_BASE_OFFSET: usize = 0;
  #[doc = "source-name: AddonActionBarBase.AtkUnitBase"]
  pub unsafe fn base_addon_action_bar_base_atk_unit_base_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkUnitBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_ATK_UNIT_BASE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.AtkValues"]
  pub const BASE_ADDON_ACTION_BAR_BASE_ATK_VALUES_OFFSET: usize = 376;
  #[doc = "source-name: AddonActionBarBase.AtkValues"]
  pub unsafe fn base_addon_action_bar_base_atk_values_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkValue {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_ATK_VALUES_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.AtkValuesCount"]
  pub const BASE_ADDON_ACTION_BAR_BASE_ATK_VALUES_COUNT_OFFSET: usize = 482;
  #[doc = "source-name: AddonActionBarBase.AtkValuesCount"]
  pub unsafe fn base_addon_action_bar_base_atk_values_count_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_ATK_VALUES_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.BlockedParentId"]
  pub const BASE_ADDON_ACTION_BAR_BASE_BLOCKED_PARENT_ID_OFFSET: usize = 490;
  #[doc = "source-name: AddonActionBarBase.BlockedParentId"]
  pub unsafe fn base_addon_action_bar_base_blocked_parent_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_BLOCKED_PARENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.CachedAtkValueStrings"]
  pub const BASE_ADDON_ACTION_BAR_BASE_CACHED_ATK_VALUE_STRINGS_OFFSET: usize = 384;
  #[doc = "source-name: AddonActionBarBase.CachedAtkValueStrings"]
  pub unsafe fn base_addon_action_bar_base_cached_atk_value_strings_ptr(
    &self
  ) -> *const crate::native::std::StdVector__interopgenerator_runtime_cstringpointer {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_CACHED_ATK_VALUE_STRINGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.CollisionNodeList"]
  pub const BASE_ADDON_ACTION_BAR_BASE_COLLISION_NODE_LIST_OFFSET: usize = 496;
  #[doc = "source-name: AddonActionBarBase.CollisionNodeList"]
  pub unsafe fn base_addon_action_bar_base_collision_node_list_ptr(
    &self
  ) -> *const *mut *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_COLLISION_NODE_LIST_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.CollisionNodeListCount"]
  pub const BASE_ADDON_ACTION_BAR_BASE_COLLISION_NODE_LIST_COUNT_OFFSET: usize = 504;
  #[doc = "source-name: AddonActionBarBase.CollisionNodeListCount"]
  pub unsafe fn base_addon_action_bar_base_collision_node_list_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_COLLISION_NODE_LIST_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.ComponentFocusNode"]
  pub const BASE_ADDON_ACTION_BAR_BASE_COMPONENT_FOCUS_NODE_OFFSET: usize = 256;
  #[doc = "source-name: AddonActionBarBase.ComponentFocusNode"]
  pub unsafe fn base_addon_action_bar_base_component_focus_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_COMPONENT_FOCUS_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.CurrentDropDownOwnerNode"]
  pub const BASE_ADDON_ACTION_BAR_BASE_CURRENT_DROP_DOWN_OWNER_NODE_OFFSET: usize = 280;
  #[doc = "source-name: AddonActionBarBase.CurrentDropDownOwnerNode"]
  pub unsafe fn base_addon_action_bar_base_current_drop_down_owner_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkComponentNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_CURRENT_DROP_DOWN_OWNER_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.CurrentPulsingSlots"]
  pub const BASE_ADDON_ACTION_BAR_BASE_CURRENT_PULSING_SLOTS_OFFSET: usize = 592;
  #[doc = "source-name: AddonActionBarBase.CurrentPulsingSlots"]
  pub unsafe fn base_addon_action_bar_base_current_pulsing_slots_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_CURRENT_PULSING_SLOTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.CursorNavigationOwnIndex"]
  pub const BASE_ADDON_ACTION_BAR_BASE_CURSOR_NAVIGATION_OWN_INDEX_OFFSET: usize = 492;
  #[doc = "source-name: AddonActionBarBase.CursorNavigationOwnIndex"]
  pub unsafe fn base_addon_action_bar_base_cursor_navigation_own_index_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_CURSOR_NAVIGATION_OWN_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.CursorTarget"]
  pub const BASE_ADDON_ACTION_BAR_BASE_CURSOR_TARGET_OFFSET: usize = 240;
  #[doc = "source-name: AddonActionBarBase.CursorTarget"]
  pub unsafe fn base_addon_action_bar_base_cursor_target_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_CURSOR_TARGET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.DisplayPetBar"]
  pub const BASE_ADDON_ACTION_BAR_BASE_DISPLAY_PET_BAR_OFFSET: usize = 605;
  #[doc = "source-name: AddonActionBarBase.DisplayPetBar"]
  pub unsafe fn base_addon_action_bar_base_display_pet_bar_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_DISPLAY_PET_BAR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.DragDropInProgress"]
  pub const BASE_ADDON_ACTION_BAR_BASE_DRAG_DROP_IN_PROGRESS_OFFSET: usize = 603;
  #[doc = "source-name: AddonActionBarBase.DragDropInProgress"]
  pub unsafe fn base_addon_action_bar_base_drag_drop_in_progress_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_DRAG_DROP_IN_PROGRESS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.DrawOrderIndex"]
  pub const BASE_ADDON_ACTION_BAR_BASE_DRAW_ORDER_INDEX_OFFSET: usize = 464;
  #[doc = "source-name: AddonActionBarBase.DrawOrderIndex"]
  pub unsafe fn base_addon_action_bar_base_draw_order_index_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_DRAW_ORDER_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.Flags198"]
  pub const BASE_ADDON_ACTION_BAR_BASE_FLAGS198_OFFSET: usize = 408;
  #[doc = "source-name: AddonActionBarBase.Flags198"]
  pub unsafe fn base_addon_action_bar_base_flags198_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_FLAGS198_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.Flags1A0"]
  pub const BASE_ADDON_ACTION_BAR_BASE_FLAGS1A0_OFFSET: usize = 416;
  #[doc = "source-name: AddonActionBarBase.Flags1A0"]
  pub unsafe fn base_addon_action_bar_base_flags1a0_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_FLAGS1A0_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.Flags1A1"]
  pub const BASE_ADDON_ACTION_BAR_BASE_FLAGS1A1_OFFSET: usize = 417;
  #[doc = "source-name: AddonActionBarBase.Flags1A1"]
  pub unsafe fn base_addon_action_bar_base_flags1a1_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_FLAGS1A1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.Flags1A2"]
  pub const BASE_ADDON_ACTION_BAR_BASE_FLAGS1A2_OFFSET: usize = 418;
  #[doc = "source-name: AddonActionBarBase.Flags1A2"]
  pub unsafe fn base_addon_action_bar_base_flags1a2_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_FLAGS1A2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.Flags1A3"]
  pub const BASE_ADDON_ACTION_BAR_BASE_FLAGS1A3_OFFSET: usize = 419;
  #[doc = "source-name: AddonActionBarBase.Flags1A3"]
  pub unsafe fn base_addon_action_bar_base_flags1a3_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_FLAGS1A3_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.Flags1A4"]
  pub const BASE_ADDON_ACTION_BAR_BASE_FLAGS1A4_OFFSET: usize = 420;
  #[doc = "source-name: AddonActionBarBase.Flags1A4"]
  pub unsafe fn base_addon_action_bar_base_flags1a4_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_FLAGS1A4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.Flags1A5"]
  pub const BASE_ADDON_ACTION_BAR_BASE_FLAGS1A5_OFFSET: usize = 421;
  #[doc = "source-name: AddonActionBarBase.Flags1A5"]
  pub unsafe fn base_addon_action_bar_base_flags1a5_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_FLAGS1A5_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.Flags1B4"]
  pub const BASE_ADDON_ACTION_BAR_BASE_FLAGS1B4_OFFSET: usize = 436;
  #[doc = "source-name: AddonActionBarBase.Flags1B4"]
  pub unsafe fn base_addon_action_bar_base_flags1b4_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_FLAGS1B4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.Flags1C8"]
  pub const BASE_ADDON_ACTION_BAR_BASE_FLAGS1C8_OFFSET: usize = 456;
  #[doc = "source-name: AddonActionBarBase.Flags1C8"]
  pub unsafe fn base_addon_action_bar_base_flags1c8_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_FLAGS1C8_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.FocusNode"]
  pub const BASE_ADDON_ACTION_BAR_BASE_FOCUS_NODE_OFFSET: usize = 248;
  #[doc = "source-name: AddonActionBarBase.FocusNode"]
  pub unsafe fn base_addon_action_bar_base_focus_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_FOCUS_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.HUDScaleTableIndex"]
  pub const BASE_ADDON_ACTION_BAR_BASE_HUD_SCALE_TABLE_INDEX_OFFSET: usize = 461;
  #[doc = "source-name: AddonActionBarBase.HUDScaleTableIndex"]
  pub unsafe fn base_addon_action_bar_base_hud_scale_table_index_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_HUD_SCALE_TABLE_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.HideTransitionDuration"]
  pub const BASE_ADDON_ACTION_BAR_BASE_HIDE_TRANSITION_DURATION_OFFSET: usize = 432;
  #[doc = "source-name: AddonActionBarBase.HideTransitionDuration"]
  pub unsafe fn base_addon_action_bar_base_hide_transition_duration_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_HIDE_TRANSITION_DURATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.HideTransitionOffsetX"]
  pub const BASE_ADDON_ACTION_BAR_BASE_HIDE_TRANSITION_OFFSET_X_OFFSET: usize = 476;
  #[doc = "source-name: AddonActionBarBase.HideTransitionOffsetX"]
  pub unsafe fn base_addon_action_bar_base_hide_transition_offset_x_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_HIDE_TRANSITION_OFFSET_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.HideTransitionOffsetY"]
  pub const BASE_ADDON_ACTION_BAR_BASE_HIDE_TRANSITION_OFFSET_Y_OFFSET: usize = 478;
  #[doc = "source-name: AddonActionBarBase.HideTransitionOffsetY"]
  pub unsafe fn base_addon_action_bar_base_hide_transition_offset_y_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_HIDE_TRANSITION_OFFSET_Y_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.HideTransitionScale"]
  pub const BASE_ADDON_ACTION_BAR_BASE_HIDE_TRANSITION_SCALE_OFFSET: usize = 448;
  #[doc = "source-name: AddonActionBarBase.HideTransitionScale"]
  pub unsafe fn base_addon_action_bar_base_hide_transition_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_HIDE_TRANSITION_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.HostId"]
  pub const BASE_ADDON_ACTION_BAR_BASE_HOST_ID_OFFSET: usize = 488;
  #[doc = "source-name: AddonActionBarBase.HostId"]
  pub unsafe fn base_addon_action_bar_base_host_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_HOST_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.HudAnchoringInfoIndex"]
  pub const BASE_ADDON_ACTION_BAR_BASE_HUD_ANCHORING_INFO_INDEX_OFFSET: usize = 466;
  #[doc = "source-name: AddonActionBarBase.HudAnchoringInfoIndex"]
  pub unsafe fn base_addon_action_bar_base_hud_anchoring_info_index_ptr(&self) -> *const i8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_HUD_ANCHORING_INFO_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.Id"]
  pub const BASE_ADDON_ACTION_BAR_BASE_ID_OFFSET: usize = 484;
  #[doc = "source-name: AddonActionBarBase.Id"]
  pub unsafe fn base_addon_action_bar_base_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.IsCrossHotbar"]
  pub const BASE_ADDON_ACTION_BAR_BASE_IS_CROSS_HOTBAR_OFFSET: usize = 602;
  #[doc = "source-name: AddonActionBarBase.IsCrossHotbar"]
  pub unsafe fn base_addon_action_bar_base_is_cross_hotbar_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_IS_CROSS_HOTBAR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.IsLocked"]
  pub const BASE_ADDON_ACTION_BAR_BASE_IS_LOCKED_OFFSET: usize = 599;
  #[doc = "source-name: AddonActionBarBase.IsLocked"]
  pub unsafe fn base_addon_action_bar_base_is_locked_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_IS_LOCKED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.IsSharedHotbar"]
  pub const BASE_ADDON_ACTION_BAR_BASE_IS_SHARED_HOTBAR_OFFSET: usize = 600;
  #[doc = "source-name: AddonActionBarBase.IsSharedHotbar"]
  pub unsafe fn base_addon_action_bar_base_is_shared_hotbar_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_IS_SHARED_HOTBAR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.NumBlockingAddons"]
  pub const BASE_ADDON_ACTION_BAR_BASE_NUM_BLOCKING_ADDONS_OFFSET: usize = 441;
  #[doc = "source-name: AddonActionBarBase.NumBlockingAddons"]
  pub unsafe fn base_addon_action_bar_base_num_blocking_addons_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_NUM_BLOCKING_ADDONS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.Param"]
  pub const BASE_ADDON_ACTION_BAR_BASE_PARAM_OFFSET: usize = 424;
  #[doc = "source-name: AddonActionBarBase.Param"]
  pub unsafe fn base_addon_action_bar_base_param_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_PARAM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.ParentId"]
  pub const BASE_ADDON_ACTION_BAR_BASE_PARENT_ID_OFFSET: usize = 486;
  #[doc = "source-name: AddonActionBarBase.ParentId"]
  pub unsafe fn base_addon_action_bar_base_parent_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_PARENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.RaptureHotbarId"]
  pub const BASE_ADDON_ACTION_BAR_BASE_RAPTURE_HOTBAR_ID_OFFSET: usize = 596;
  #[doc = "source-name: AddonActionBarBase.RaptureHotbarId"]
  pub unsafe fn base_addon_action_bar_base_rapture_hotbar_id_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_RAPTURE_HOTBAR_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.RootNode"]
  pub const BASE_ADDON_ACTION_BAR_BASE_ROOT_NODE_OFFSET: usize = 200;
  #[doc = "source-name: AddonActionBarBase.RootNode"]
  pub unsafe fn base_addon_action_bar_base_root_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_ROOT_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.RootNodeTween"]
  pub const BASE_ADDON_ACTION_BAR_BASE_ROOT_NODE_TWEEN_OFFSET: usize = 296;
  #[doc = "source-name: AddonActionBarBase.RootNodeTween"]
  pub unsafe fn base_addon_action_bar_base_root_node_tween_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkSimpleTween {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_ROOT_NODE_TWEEN_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.Scale"]
  pub const BASE_ADDON_ACTION_BAR_BASE_SCALE_OFFSET: usize = 452;
  #[doc = "source-name: AddonActionBarBase.Scale"]
  pub unsafe fn base_addon_action_bar_base_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.ScdResourceIndex"]
  pub const BASE_ADDON_ACTION_BAR_BASE_SCD_RESOURCE_INDEX_OFFSET: usize = 460;
  #[doc = "source-name: AddonActionBarBase.ScdResourceIndex"]
  pub unsafe fn base_addon_action_bar_base_scd_resource_index_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_SCD_RESOURCE_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.ShowHideFlags"]
  pub const BASE_ADDON_ACTION_BAR_BASE_SHOW_HIDE_FLAGS_OFFSET: usize = 494;
  #[doc = "source-name: AddonActionBarBase.ShowHideFlags"]
  pub unsafe fn base_addon_action_bar_base_show_hide_flags_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_SHOW_HIDE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.ShowSoundEffectId"]
  pub const BASE_ADDON_ACTION_BAR_BASE_SHOW_SOUND_EFFECT_ID_OFFSET: usize = 480;
  #[doc = "source-name: AddonActionBarBase.ShowSoundEffectId"]
  pub unsafe fn base_addon_action_bar_base_show_sound_effect_id_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_SHOW_SOUND_EFFECT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.ShowTransitionDuration"]
  pub const BASE_ADDON_ACTION_BAR_BASE_SHOW_TRANSITION_DURATION_OFFSET: usize = 428;
  #[doc = "source-name: AddonActionBarBase.ShowTransitionDuration"]
  pub unsafe fn base_addon_action_bar_base_show_transition_duration_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_SHOW_TRANSITION_DURATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.ShowTransitionOffsetX"]
  pub const BASE_ADDON_ACTION_BAR_BASE_SHOW_TRANSITION_OFFSET_X_OFFSET: usize = 472;
  #[doc = "source-name: AddonActionBarBase.ShowTransitionOffsetX"]
  pub unsafe fn base_addon_action_bar_base_show_transition_offset_x_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_SHOW_TRANSITION_OFFSET_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.ShowTransitionOffsetY"]
  pub const BASE_ADDON_ACTION_BAR_BASE_SHOW_TRANSITION_OFFSET_Y_OFFSET: usize = 474;
  #[doc = "source-name: AddonActionBarBase.ShowTransitionOffsetY"]
  pub unsafe fn base_addon_action_bar_base_show_transition_offset_y_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_SHOW_TRANSITION_OFFSET_Y_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.ShowTransitionScale"]
  pub const BASE_ADDON_ACTION_BAR_BASE_SHOW_TRANSITION_SCALE_OFFSET: usize = 444;
  #[doc = "source-name: AddonActionBarBase.ShowTransitionScale"]
  pub unsafe fn base_addon_action_bar_base_show_transition_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_SHOW_TRANSITION_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.SlotCount"]
  pub const BASE_ADDON_ACTION_BAR_BASE_SLOT_COUNT_OFFSET: usize = 598;
  #[doc = "source-name: AddonActionBarBase.SlotCount"]
  pub unsafe fn base_addon_action_bar_base_slot_count_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_SLOT_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.UiFlagsHideCount"]
  pub const BASE_ADDON_ACTION_BAR_BASE_UI_FLAGS_HIDE_COUNT_OFFSET: usize = 442;
  #[doc = "source-name: AddonActionBarBase.UiFlagsHideCount"]
  pub unsafe fn base_addon_action_bar_base_ui_flags_hide_count_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_UI_FLAGS_HIDE_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.UldManager"]
  pub const BASE_ADDON_ACTION_BAR_BASE_ULD_MANAGER_OFFSET: usize = 40;
  #[doc = "source-name: AddonActionBarBase.UldManager"]
  pub unsafe fn base_addon_action_bar_base_uld_manager_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkUldManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_ULD_MANAGER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.VirtualTable"]
  pub const BASE_ADDON_ACTION_BAR_BASE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AddonActionBarBase.VirtualTable"]
  pub unsafe fn base_addon_action_bar_base_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::addon_action_bar_base_members::AddonActionBarBaseVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.VisibilityFlags"]
  pub const BASE_ADDON_ACTION_BAR_BASE_VISIBILITY_FLAGS_OFFSET: usize = 462;
  #[doc = "source-name: AddonActionBarBase.VisibilityFlags"]
  pub unsafe fn base_addon_action_bar_base_visibility_flags_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_VISIBILITY_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.WidgetAlignment"]
  pub const BASE_ADDON_ACTION_BAR_BASE_WIDGET_ALIGNMENT_OFFSET: usize = 184;
  #[doc = "source-name: AddonActionBarBase.WidgetAlignment"]
  pub unsafe fn base_addon_action_bar_base_widget_alignment_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkWidgetAlignment {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_WIDGET_ALIGNMENT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.WindowCollisionNode"]
  pub const BASE_ADDON_ACTION_BAR_BASE_WINDOW_COLLISION_NODE_OFFSET: usize = 208;
  #[doc = "source-name: AddonActionBarBase.WindowCollisionNode"]
  pub unsafe fn base_addon_action_bar_base_window_collision_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkCollisionNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_WINDOW_COLLISION_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.WindowHeaderCollisionNode"]
  pub const BASE_ADDON_ACTION_BAR_BASE_WINDOW_HEADER_COLLISION_NODE_OFFSET: usize = 216;
  #[doc = "source-name: AddonActionBarBase.WindowHeaderCollisionNode"]
  pub unsafe fn base_addon_action_bar_base_window_header_collision_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkCollisionNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_WINDOW_HEADER_COLLISION_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.WindowNode"]
  pub const BASE_ADDON_ACTION_BAR_BASE_WINDOW_NODE_OFFSET: usize = 288;
  #[doc = "source-name: AddonActionBarBase.WindowNode"]
  pub unsafe fn base_addon_action_bar_base_window_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkComponentNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_WINDOW_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.X"]
  pub const BASE_ADDON_ACTION_BAR_BASE_X_OFFSET: usize = 468;
  #[doc = "source-name: AddonActionBarBase.X"]
  pub unsafe fn base_addon_action_bar_base_x_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionCross {
  #[doc = "source-name: AddonActionBarBase.Y"]
  pub const BASE_ADDON_ACTION_BAR_BASE_Y_OFFSET: usize = 470;
  #[doc = "source-name: AddonActionBarBase.Y"]
  pub unsafe fn base_addon_action_bar_base_y_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_Y_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::AddonActionCross {
  /// source-name: GetBarTarget
  /// Generated native callable for GetBarTarget.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_bar_target_ccb17e8940<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    map_value: u32,
    use_left_side: *mut u8
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ccb17e8940b3>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(u32, *mut u8) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(map_value, use_left_side) });
    }
  }
}