// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct ActiveSet {
  #[doc = "source-name: _activeActions"]
  pub _active_actions: [u32; 24],
  #[doc = "source-name: _customName"]
  pub _custom_name: [u8; 61],
  #[doc = "source-name: _standardHotBars"]
  pub _standard_hot_bars: [crate::native::client::ui::misc::aoz_note_module_members::AozHotBar; 10],
  #[doc = "source-name: _crossHotBars"]
  pub _cross_hot_bars: [crate::native::client::ui::misc::aoz_note_module_members::AozCrossHotBar; 8],
  #[doc = "source-name: _standardHotBarMacroFlags"]
  pub _standard_hot_bar_macro_flags: [crate::native::client::ui::misc::aoz_note_module_members::AozHotBarMacroFlag; 10],
  #[doc = "source-name: _crossHotBarMacroFlags"]
  pub _cross_hot_bar_macro_flags:
    [crate::native::client::ui::misc::aoz_note_module_members::AozCrossHotBarMacroFlag; 8],
  pub __tail: [u8; 3]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct AozCrossHotBar {
  #[doc = "source-name: _aozActionIds"]
  pub _aoz_action_ids: [u8; 16]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct AozCrossHotBarMacroFlag {
  #[doc = "source-name: _macroFlags"]
  pub _macro_flags: [u8; 16]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct AozHotBar {
  #[doc = "source-name: _aozActionIds"]
  pub _aoz_action_ids: [u8; 12]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct AozHotBarMacroFlag {
  #[doc = "source-name: _macroFlags"]
  pub _macro_flags: [u8; 12]
}
