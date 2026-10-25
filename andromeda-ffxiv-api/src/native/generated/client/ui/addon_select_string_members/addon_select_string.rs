// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PopupMenuDerive {
  pub __storage: [u8; 112]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PopupMenuDerive {
  #[doc = "source-name: PopupMenu"]
  pub const POPUP_MENU_OFFSET: usize = 0;
  #[doc = "source-name: PopupMenu"]
  pub unsafe fn popup_menu(&self) -> crate::native::client::ui::PopupMenu {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::POPUP_MENU_OFFSET).cast())
  }
  #[doc = "source-name: PopupMenu"]
  pub unsafe fn set_popup_menu(&mut self, value: crate::native::client::ui::PopupMenu) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::POPUP_MENU_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PopupMenuDerive {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::addon_select_string_members::popup_menu_derive_members::PopupMenuDeriveVirtualTable
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::addon_select_string_members::popup_menu_derive_members::PopupMenuDeriveVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PopupMenuDerive {
  #[doc = "source-name: PopupMenu.AtkEventListener"]
  pub const BASE_POPUP_MENU_ATK_EVENT_LISTENER_OFFSET: usize = 0;
  #[doc = "source-name: PopupMenu.AtkEventListener"]
  pub unsafe fn base_popup_menu_atk_event_listener_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkEventListener {
    (self as *const Self as *const u8)
      .add(Self::BASE_POPUP_MENU_ATK_EVENT_LISTENER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PopupMenuDerive {
  #[doc = "source-name: PopupMenu.AtkStage"]
  pub const BASE_POPUP_MENU_ATK_STAGE_OFFSET: usize = 8;
  #[doc = "source-name: PopupMenu.AtkStage"]
  pub unsafe fn base_popup_menu_atk_stage_ptr(&self) -> *const *mut crate::native::component::gui::AtkStage {
    (self as *const Self as *const u8)
      .add(Self::BASE_POPUP_MENU_ATK_STAGE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PopupMenuDerive {
  #[doc = "source-name: PopupMenu.EntryCount"]
  pub const BASE_POPUP_MENU_ENTRY_COUNT_OFFSET: usize = 76;
  #[doc = "source-name: PopupMenu.EntryCount"]
  pub unsafe fn base_popup_menu_entry_count_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_POPUP_MENU_ENTRY_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PopupMenuDerive {
  #[doc = "source-name: PopupMenu.EntryNames"]
  pub const BASE_POPUP_MENU_ENTRY_NAMES_OFFSET: usize = 16;
  #[doc = "source-name: PopupMenu.EntryNames"]
  pub unsafe fn base_popup_menu_entry_names_ptr(&self) -> *const *mut *const core::ffi::c_char {
    (self as *const Self as *const u8)
      .add(Self::BASE_POPUP_MENU_ENTRY_NAMES_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PopupMenuDerive {
  #[doc = "source-name: PopupMenu.List"]
  pub const BASE_POPUP_MENU_LIST_OFFSET: usize = 56;
  #[doc = "source-name: PopupMenu.List"]
  pub unsafe fn base_popup_menu_list_ptr(&self) -> *const *mut crate::native::component::gui::AtkComponentList {
    (self as *const Self as *const u8)
      .add(Self::BASE_POPUP_MENU_LIST_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PopupMenuDerive {
  #[doc = "source-name: PopupMenu.Owner"]
  pub const BASE_POPUP_MENU_OWNER_OFFSET: usize = 64;
  #[doc = "source-name: PopupMenu.Owner"]
  pub unsafe fn base_popup_menu_owner_ptr(&self) -> *const *mut crate::native::component::gui::AtkUnitBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_POPUP_MENU_OWNER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PopupMenuDerive {
  #[doc = "source-name: PopupMenu.VirtualTable"]
  pub const BASE_POPUP_MENU_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: PopupMenu.VirtualTable"]
  pub unsafe fn base_popup_menu_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::popup_menu_members::PopupMenuVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_POPUP_MENU_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PopupMenuDerive {
  #[doc = "source-name: PopupMenu.Window"]
  pub const BASE_POPUP_MENU_WINDOW_OFFSET: usize = 48;
  #[doc = "source-name: PopupMenu.Window"]
  pub unsafe fn base_popup_menu_window_ptr(&self) -> *const *mut crate::native::component::gui::AtkComponentWindow {
    (self as *const Self as *const u8)
      .add(Self::BASE_POPUP_MENU_WINDOW_OFFSET)
      .cast()
  }
}
