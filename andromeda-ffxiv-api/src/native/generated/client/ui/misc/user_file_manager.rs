// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct UserFileManager {
  pub __storage: [u8; 32]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UserFileManager {
  #[doc = "source-name: ResourceEventListener"]
  pub const RESOURCE_EVENT_LISTENER_OFFSET: usize = 0;
  #[doc = "source-name: ResourceEventListener"]
  pub unsafe fn resource_event_listener(&self) -> crate::native::client::system::resource::ResourceEventListener {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RESOURCE_EVENT_LISTENER_OFFSET).cast())
  }
  #[doc = "source-name: ResourceEventListener"]
  pub unsafe fn set_resource_event_listener(
    &mut self,
    value: crate::native::client::system::resource::ResourceEventListener
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RESOURCE_EVENT_LISTENER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UserFileManager {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::misc::user_file_manager_members::UserFileManagerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::misc::user_file_manager_members::UserFileManagerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UserFileManager {
  #[doc = "source-name: ResourceEventListener.VirtualTable"]
  pub const BASE_RESOURCE_EVENT_LISTENER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ResourceEventListener.VirtualTable"]  pub unsafe fn base_resource_event_listener_virtual_table_ptr(&self) -> *const *mut crate::native::client::system::resource::resource_event_listener_members::ResourceEventListenerVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_RESOURCE_EVENT_LISTENER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct UserFileType(pub u16);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UserFileType {
  #[doc = "source-name: ACQ"]
  pub const ACQ: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UserFileType {
  #[doc = "source-name: ADDON"]
  pub const ADDON: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UserFileType {
  #[doc = "source-name: CONTROL"]
  pub const CONTROL: Self = Self(13);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UserFileType {
  #[doc = "source-name: GEARSET"]
  pub const GEARSET: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UserFileType {
  #[doc = "source-name: GS"]
  pub const GS: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UserFileType {
  #[doc = "source-name: HOTBAR"]
  pub const HOTBAR: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UserFileType {
  #[doc = "source-name: ITEMFDR"]
  pub const ITEMFDR: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UserFileType {
  #[doc = "source-name: ITEMODR"]
  pub const ITEMODR: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UserFileType {
  #[doc = "source-name: KEYBIND"]
  pub const KEYBIND: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UserFileType {
  #[doc = "source-name: LOGFLTR"]
  pub const LOGFLTR: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UserFileType {
  #[doc = "source-name: MACRO"]
  pub const MACRO: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UserFileType {
  #[doc = "source-name: UISAVE"]
  pub const UISAVE: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UserFileType {
  pub const fn from_raw(value: u16) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u16 {
    self.0
  }
}
