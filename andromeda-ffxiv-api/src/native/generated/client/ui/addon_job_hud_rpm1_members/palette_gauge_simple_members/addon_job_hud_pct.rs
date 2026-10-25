// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PaintStacksSimple {
  pub __pad_0: [u8; 16],
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: _stacks"]
  pub _stacks: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase; 5],
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PaletteBarSimple {
  pub __pad_0: [u8; 16],
  #[doc = "source-name: BarTextNode"]
  pub bar_text_node: *mut crate::native::component::gui::AtkTextNode,
  #[doc = "source-name: ValueDisplay"]
  pub value_display: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: GaugeBarComponent"]
  pub gauge_bar_component: *mut crate::native::component::gui::AtkComponentGaugeBar,
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  pub __tail: [u8; 16]
}
