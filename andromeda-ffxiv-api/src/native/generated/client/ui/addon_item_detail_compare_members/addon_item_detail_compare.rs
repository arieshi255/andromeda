// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkValuesArray {
  #[doc = "source-name: SelectedItem"]
  pub selected_item:
    crate::native::client::ui::addon_item_detail_compare_members::atk_values_array_members::ComparedItem,
  #[doc = "source-name: SelectedItemOtherQuality"]
  pub selected_item_other_quality:
    crate::native::client::ui::addon_item_detail_compare_members::atk_values_array_members::ComparedItem,
  #[doc = "source-name: EquippedItem"]
  pub equipped_item:
    crate::native::client::ui::addon_item_detail_compare_members::atk_values_array_members::ComparedItem,
  #[doc = "source-name: LeftRing"]
  pub left_ring: crate::native::client::ui::addon_item_detail_compare_members::atk_values_array_members::ComparedItem,
  #[doc = "source-name: SlotName"]
  pub slot_name: crate::native::component::gui::AtkValue,
  #[doc = "source-name: QualityToggleHelpText"]
  pub quality_toggle_help_text: crate::native::component::gui::AtkValue,
  #[doc = "source-name: ShowRingSlotToggle"]
  pub show_ring_slot_toggle: crate::native::component::gui::AtkValue,
  #[doc = "source-name: RingSlotState"]
  pub ring_slot_state: crate::native::component::gui::AtkValue,
  #[doc = "source-name: CtrlHeld"]
  pub ctrl_held: crate::native::component::gui::AtkValue
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Glamour {
  #[doc = "source-name: ItemName"]
  pub item_name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: GlamourName"]
  pub glamour_name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: ShowGlamour"]
  pub show_glamour: u8,
  pub __tail: [u8; 7]
}
