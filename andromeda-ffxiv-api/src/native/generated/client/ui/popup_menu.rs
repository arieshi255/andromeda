// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PopupMenu {
  pub __storage: [u8; 104]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PopupMenu {
  #[doc = "source-name: AtkEventListener"]
  pub const ATK_EVENT_LISTENER_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventListener"]
  pub unsafe fn atk_event_listener(&self) -> crate::native::component::gui::AtkEventListener {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_EVENT_LISTENER_OFFSET).cast())
  }
  #[doc = "source-name: AtkEventListener"]
  pub unsafe fn set_atk_event_listener(&mut self, value: crate::native::component::gui::AtkEventListener) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_EVENT_LISTENER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PopupMenu {
  #[doc = "source-name: AtkStage"]
  pub const ATK_STAGE_OFFSET: usize = 8;
  #[doc = "source-name: AtkStage"]
  pub unsafe fn atk_stage(&self) -> *mut crate::native::component::gui::AtkStage {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_STAGE_OFFSET).cast())
  }
  #[doc = "source-name: AtkStage"]
  pub unsafe fn set_atk_stage(&mut self, value: *mut crate::native::component::gui::AtkStage) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ATK_STAGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PopupMenu {
  #[doc = "source-name: EntryCount"]
  pub const ENTRY_COUNT_OFFSET: usize = 76;
  #[doc = "source-name: EntryCount"]
  pub unsafe fn entry_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENTRY_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: EntryCount"]
  pub unsafe fn set_entry_count(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ENTRY_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PopupMenu {
  #[doc = "source-name: EntryNames"]
  pub const ENTRY_NAMES_OFFSET: usize = 16;
  #[doc = "source-name: EntryNames"]
  pub unsafe fn entry_names(&self) -> *mut *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENTRY_NAMES_OFFSET).cast())
  }
  #[doc = "source-name: EntryNames"]
  pub unsafe fn set_entry_names(&mut self, value: *mut *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ENTRY_NAMES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PopupMenu {
  #[doc = "source-name: List"]
  pub const LIST_OFFSET: usize = 56;
  #[doc = "source-name: List"]
  pub unsafe fn list(&self) -> *mut crate::native::component::gui::AtkComponentList {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LIST_OFFSET).cast())
  }
  #[doc = "source-name: List"]
  pub unsafe fn set_list(&mut self, value: *mut crate::native::component::gui::AtkComponentList) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LIST_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PopupMenu {
  #[doc = "source-name: Owner"]
  pub const OWNER_OFFSET: usize = 64;
  #[doc = "source-name: Owner"]
  pub unsafe fn owner(&self) -> *mut crate::native::component::gui::AtkUnitBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OWNER_OFFSET).cast())
  }
  #[doc = "source-name: Owner"]
  pub unsafe fn set_owner(&mut self, value: *mut crate::native::component::gui::AtkUnitBase) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OWNER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PopupMenu {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::ui::popup_menu_members::PopupMenuVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::popup_menu_members::PopupMenuVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PopupMenu {
  #[doc = "source-name: Window"]
  pub const WINDOW_OFFSET: usize = 48;
  #[doc = "source-name: Window"]
  pub unsafe fn window(&self) -> *mut crate::native::component::gui::AtkComponentWindow {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WINDOW_OFFSET).cast())
  }
  #[doc = "source-name: Window"]
  pub unsafe fn set_window(&mut self, value: *mut crate::native::component::gui::AtkComponentWindow) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::WINDOW_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PopupMenu {
  #[doc = "source-name: AtkEventListener.VirtualTable"]
  pub const BASE_ATK_EVENT_LISTENER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventListener.VirtualTable"]
  pub unsafe fn base_atk_event_listener_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_event_listener_members::AtkEventListenerVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_EVENT_LISTENER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
