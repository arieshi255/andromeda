// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PaintStacksStandard {
  pub __pad_0: [u8; 16],
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: _stacks"]
  pub _stacks: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase; 5],
  pub __tail: [u8; 24]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PaletteBarStandard {
  pub __pad_0: [u8; 16],
  #[doc = "source-name: ValueText"]
  pub value_text: *mut crate::native::component::gui::AtkTextNode,
  #[doc = "source-name: ValueDisplay"]
  pub value_display: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: GaugeBarContainer"]
  pub gauge_bar_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: CanSpend"]
  pub can_spend: u8,
  pub __pad_1: [u8; 7],
  #[doc = "source-name: MainFillNode"]
  pub main_fill_node: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: IncreaseFillNode"]
  pub increase_fill_node: *mut crate::native::component::gui::AtkImageNode,
  #[doc = "source-name: DecreaseFillNode"]
  pub decrease_fill_node: *mut crate::native::component::gui::AtkImageNode,
  pub __tail: [u8; 24]
}
