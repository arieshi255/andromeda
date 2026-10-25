// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MacroHistoryEvent {
  #[doc = "source-name: OldMacro"]
  pub old_macro: crate::native::client::ui::misc::rapture_macro_module_members::Macro,
  #[doc = "source-name: NewMacro"]
  pub new_macro: crate::native::client::ui::misc::rapture_macro_module_members::Macro,
  #[doc = "source-name: EventKind"]
  pub event_kind: u32,
  #[doc = "source-name: Set"]
  pub set: u32,
  #[doc = "source-name: Index"]
  pub index: u32,
  #[doc = "source-name: IsValid"]
  pub is_valid: u8,
  pub __tail: [u8; 3]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TextCommandEntry {
  #[doc = "source-name: Command"]
  pub command: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: TextCommandId"]
  pub text_command_id: u16,
  pub __tail: [u8; 6]
}
