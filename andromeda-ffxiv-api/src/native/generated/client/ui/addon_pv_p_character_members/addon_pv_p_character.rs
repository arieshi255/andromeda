// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ClassDataEntry {
  #[doc = "source-name: Level"]
  pub level: i32,
  #[doc = "source-name: CurrentXP"]
  pub current_xp: i32,
  #[doc = "source-name: NeededXP"]
  pub needed_xp: i32,
  #[doc = "source-name: IsMaxLevel"]
  pub is_max_level: u8,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: TooltipText"]
  pub tooltip_text: *const core::ffi::c_char
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ClassEntry {
  #[doc = "source-name: Base"]
  pub base: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: Name"]
  pub name: *mut crate::native::component::gui::AtkTextNode,
  #[doc = "source-name: Level"]
  pub level: *mut crate::native::component::gui::AtkTextNode,
  #[doc = "source-name: Icon"]
  pub icon: *mut crate::native::component::gui::AtkImageNode,
  #[doc = "source-name: UnkImage"]
  pub unk_image: *mut crate::native::component::gui::AtkImageNode
}
