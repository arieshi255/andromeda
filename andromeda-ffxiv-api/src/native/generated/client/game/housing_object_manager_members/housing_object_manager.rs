// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct HousingObjectArray {
  #[doc = "source-name: ObjectMemory"]
  pub object_memory: *mut crate::native::client::game::object::GameObject,
  #[doc = "source-name: _objects"]
  pub _objects: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_object_gameobject; 600],
  #[doc = "source-name: TempObject"]
  pub temp_object: *mut crate::native::client::game::object::GameObject,
  #[doc = "source-name: ObjectCount"]
  pub object_count: u16,
  pub __tail: [u8; 6]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct HousingObjectData {
  pub __storage: [u8; 48]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingObjectData {
  #[doc = "source-name: _valueSets"]
  pub const _VALUE_SETS_OFFSET: usize = 0;
  #[doc = "source-name: _valueSets"]
  pub unsafe fn _value_sets(&self) -> [crate::native::client::game::housing_object_manager_members::housing_object_data_members::HousingObjectDataValueSet; 8]{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_VALUE_SETS_OFFSET).cast())
  }
  #[doc = "source-name: _valueSets"]
  pub unsafe fn set__value_sets(
    &mut self,
    value: [crate::native::client::game::housing_object_manager_members::housing_object_data_members::HousingObjectDataValueSet; 8]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_VALUE_SETS_OFFSET).cast(), value);
  }
}
