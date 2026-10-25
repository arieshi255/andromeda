// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CharacterLookAtTargetParam {
  pub __storage: [u8; 40]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterLookAtTargetParam {
  #[doc = "source-name: TargetId"]
  pub const TARGET_ID_OFFSET: usize = 16;
  #[doc = "source-name: TargetId"]
  pub unsafe fn target_id(&self) -> crate::native::client::game::object::GameObjectId {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_ID_OFFSET).cast())
  }
  #[doc = "source-name: TargetId"]
  pub unsafe fn set_target_id(&mut self, value: crate::native::client::game::object::GameObjectId) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TARGET_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterLookAtTargetParam {
  #[doc = "source-name: Type"]
  pub const TYPE__OFFSET: usize = 8;
  #[doc = "source-name: Type"]
  pub unsafe fn type_(
    &self
  ) -> crate::native::client::game::control::character_look_at_target_param_members::TargetInfoType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TYPE__OFFSET).cast())
  }
  #[doc = "source-name: Type"]
  pub unsafe fn set_type_(
    &mut self,
    value: crate::native::client::game::control::character_look_at_target_param_members::TargetInfoType
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TYPE__OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterLookAtTargetParam {
  #[doc = "source-name: Unk10"]
  pub const UNK10_OFFSET: usize = 16;
  #[doc = "source-name: Unk10"]
  pub unsafe fn unk10(&self) -> crate::native::common::math::Vector3 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK10_OFFSET).cast())
  }
  #[doc = "source-name: Unk10"]
  pub unsafe fn set_unk10(&mut self, value: crate::native::common::math::Vector3) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK10_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterLookAtTargetParam {
  #[doc = "source-name: Unk20"]
  pub const UNK20_OFFSET: usize = 32;
  #[doc = "source-name: Unk20"]
  pub unsafe fn unk20(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK20_OFFSET).cast())
  }
  #[doc = "source-name: Unk20"]
  pub unsafe fn set_unk20(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK20_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterLookAtTargetParam {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::game::control::character_look_at_target_param_members::CharacterLookAtTargetParamVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::control::character_look_at_target_param_members::CharacterLookAtTargetParamVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
