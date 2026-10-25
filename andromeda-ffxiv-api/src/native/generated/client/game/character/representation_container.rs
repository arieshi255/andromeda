// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RepresentationContainer {
  pub __storage: [u8; 48]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RepresentationContainer {
  #[doc = "source-name: ContainerInterface"]
  pub const CONTAINER_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: ContainerInterface"]
  pub unsafe fn container_interface(&self) -> crate::native::client::game::character::ContainerInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTAINER_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: ContainerInterface"]
  pub unsafe fn set_container_interface(&mut self, value: crate::native::client::game::character::ContainerInterface) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTAINER_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RepresentationContainer {
  #[doc = "source-name: NameOverride"]
  pub const NAME_OVERRIDE_OFFSET: usize = 24;
  #[doc = "source-name: NameOverride"]
  pub unsafe fn name_override(&self) -> *mut crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NAME_OVERRIDE_OFFSET).cast())
  }
  #[doc = "source-name: NameOverride"]
  pub unsafe fn set_name_override(&mut self, value: *mut crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NAME_OVERRIDE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RepresentationContainer {
  #[doc = "source-name: NameType"]
  pub const NAME_TYPE_OFFSET: usize = 16;
  #[doc = "source-name: NameType"]
  pub unsafe fn name_type(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NAME_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: NameType"]
  pub unsafe fn set_name_type(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NAME_TYPE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RepresentationContainer {
  #[doc = "source-name: Unk24"]
  pub const UNK24_OFFSET: usize = 36;
  #[doc = "source-name: Unk24"]
  pub unsafe fn unk24(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK24_OFFSET).cast())
  }
  #[doc = "source-name: Unk24"]
  pub unsafe fn set_unk24(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK24_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RepresentationContainer {
  #[doc = "source-name: Unk25"]
  pub const UNK25_OFFSET: usize = 37;
  #[doc = "source-name: Unk25"]
  pub unsafe fn unk25(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK25_OFFSET).cast())
  }
  #[doc = "source-name: Unk25"]
  pub unsafe fn set_unk25(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK25_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RepresentationContainer {
  #[doc = "source-name: Unk28"]
  pub const UNK28_OFFSET: usize = 40;
  #[doc = "source-name: Unk28"]
  pub unsafe fn unk28(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK28_OFFSET).cast())
  }
  #[doc = "source-name: Unk28"]
  pub unsafe fn set_unk28(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK28_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RepresentationContainer {
  #[doc = "source-name: UpdateTimer"]
  pub const UPDATE_TIMER_OFFSET: usize = 32;
  #[doc = "source-name: UpdateTimer"]
  pub unsafe fn update_timer(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UPDATE_TIMER_OFFSET).cast())
  }
  #[doc = "source-name: UpdateTimer"]
  pub unsafe fn set_update_timer(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UPDATE_TIMER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RepresentationContainer {
  #[doc = "source-name: ContainerInterface.OwnerObject"]
  pub const BASE_CONTAINER_INTERFACE_OWNER_OBJECT_OFFSET: usize = 8;
  #[doc = "source-name: ContainerInterface.OwnerObject"]
  pub unsafe fn base_container_interface_owner_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::character::Character {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTAINER_INTERFACE_OWNER_OBJECT_OFFSET)
      .cast()
  }
}
