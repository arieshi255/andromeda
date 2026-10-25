// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct ObjectArrays {
  pub __storage: [u8; 19664]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectArrays {
  #[doc = "source-name: EntityIdSortedCount"]
  pub const ENTITY_ID_SORTED_COUNT_OFFSET: usize = 19660;
  #[doc = "source-name: EntityIdSortedCount"]
  pub unsafe fn entity_id_sorted_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENTITY_ID_SORTED_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: EntityIdSortedCount"]
  pub unsafe fn set_entity_id_sorted_count(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ENTITY_ID_SORTED_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectArrays {
  #[doc = "source-name: GameObjectIdSortedCount"]
  pub const GAME_OBJECT_ID_SORTED_COUNT_OFFSET: usize = 19656;
  #[doc = "source-name: GameObjectIdSortedCount"]
  pub unsafe fn game_object_id_sorted_count(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::GAME_OBJECT_ID_SORTED_COUNT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: GameObjectIdSortedCount"]
  pub unsafe fn set_game_object_id_sorted_count(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::GAME_OBJECT_ID_SORTED_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectArrays {
  #[doc = "source-name: _entityIdSorted"]
  pub const _ENTITY_ID_SORTED_OFFSET: usize = 13104;
  #[doc = "source-name: _entityIdSorted"]
  pub unsafe fn _entity_id_sorted(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_object_gameobject; 819] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ENTITY_ID_SORTED_OFFSET).cast())
  }
  #[doc = "source-name: _entityIdSorted"]
  pub unsafe fn set__entity_id_sorted(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_object_gameobject; 819]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_ENTITY_ID_SORTED_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectArrays {
  #[doc = "source-name: _gameObjectIdSorted"]
  pub const _GAME_OBJECT_ID_SORTED_OFFSET: usize = 6552;
  #[doc = "source-name: _gameObjectIdSorted"]
  pub unsafe fn _game_object_id_sorted(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_object_gameobject; 819] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_GAME_OBJECT_ID_SORTED_OFFSET).cast())
  }
  #[doc = "source-name: _gameObjectIdSorted"]
  pub unsafe fn set__game_object_id_sorted(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_object_gameobject; 819]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_GAME_OBJECT_ID_SORTED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectArrays {
  #[doc = "source-name: _indexSorted"]
  pub const _INDEX_SORTED_OFFSET: usize = 0;
  #[doc = "source-name: _indexSorted"]
  pub unsafe fn _index_sorted(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_object_gameobject; 819] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_INDEX_SORTED_OFFSET).cast())
  }
  #[doc = "source-name: _indexSorted"]
  pub unsafe fn set__index_sorted(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_object_gameobject; 819]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_INDEX_SORTED_OFFSET).cast(),
      value
    );
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::object::game_object_manager_members::ObjectArrays {
  /// source-name: GetObjectByEntityId
  /// Generated native callable for GetObjectByEntityId.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_object_by_entity_id_53af02e9a7<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    entity_id: u32
  ) -> Result<*mut crate::native::client::game::object::GameObject, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_53af02e9a7e3>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32
      )
        -> *mut crate::native::client::game::object::GameObject =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, entity_id) });
    }
  }
}