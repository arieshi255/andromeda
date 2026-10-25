// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CharacterManager {
  pub __storage: [u8; 936]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterManager {
  #[doc = "source-name: BattleCharaMemory"]
  pub const BATTLE_CHARA_MEMORY_OFFSET: usize = 880;
  #[doc = "source-name: BattleCharaMemory"]
  pub unsafe fn battle_chara_memory(&self) -> *mut crate::native::client::game::character::BattleChara {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BATTLE_CHARA_MEMORY_OFFSET).cast())
  }
  #[doc = "source-name: BattleCharaMemory"]
  pub unsafe fn set_battle_chara_memory(&mut self, value: *mut crate::native::client::game::character::BattleChara) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BATTLE_CHARA_MEMORY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterManager {
  #[doc = "source-name: CharacterManagerInterface"]
  pub const CHARACTER_MANAGER_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: CharacterManagerInterface"]
  pub unsafe fn character_manager_interface(
    &self
  ) -> crate::native::client::game::character::CharacterManagerInterface {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CHARACTER_MANAGER_INTERFACE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CharacterManagerInterface"]
  pub unsafe fn set_character_manager_interface(
    &mut self,
    value: crate::native::client::game::character::CharacterManagerInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CHARACTER_MANAGER_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterManager {
  #[doc = "source-name: CompanionClassSize"]
  pub const COMPANION_CLASS_SIZE_OFFSET: usize = 896;
  #[doc = "source-name: CompanionClassSize"]
  pub unsafe fn companion_class_size(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COMPANION_CLASS_SIZE_OFFSET).cast())
  }
  #[doc = "source-name: CompanionClassSize"]
  pub unsafe fn set_companion_class_size(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::COMPANION_CLASS_SIZE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterManager {
  #[doc = "source-name: CompanionMemory"]
  pub const COMPANION_MEMORY_OFFSET: usize = 888;
  #[doc = "source-name: CompanionMemory"]
  pub unsafe fn companion_memory(&self) -> *mut crate::native::client::game::character::Companion {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COMPANION_MEMORY_OFFSET).cast())
  }
  #[doc = "source-name: CompanionMemory"]
  pub unsafe fn set_companion_memory(&mut self, value: *mut crate::native::client::game::character::Companion) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COMPANION_MEMORY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterManager {
  #[doc = "source-name: UpdateIndex"]
  pub const UPDATE_INDEX_OFFSET: usize = 900;
  #[doc = "source-name: UpdateIndex"]
  pub unsafe fn update_index(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UPDATE_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: UpdateIndex"]
  pub unsafe fn set_update_index(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UPDATE_INDEX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterManager {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::character::character_manager_members::CharacterManagerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::character::character_manager_members::CharacterManagerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterManager {
  #[doc = "source-name: _battleCharas"]
  pub const _BATTLE_CHARAS_OFFSET: usize = 80;
  #[doc = "source-name: _battleCharas"]
  pub unsafe fn _battle_charas(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_character_battlechara; 100] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_BATTLE_CHARAS_OFFSET).cast())
  }
  #[doc = "source-name: _battleCharas"]
  pub unsafe fn set__battle_charas(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_character_battlechara; 100]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_BATTLE_CHARAS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterManager {
  #[doc = "source-name: CharacterManagerInterface.VirtualTable"]
  pub const BASE_CHARACTER_MANAGER_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: CharacterManagerInterface.VirtualTable"]  pub unsafe fn base_character_manager_interface_virtual_table_ptr(&self) -> *const *mut crate::native::client::game::character::character_manager_interface_members::CharacterManagerInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_MANAGER_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::character::CharacterManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_7bdf0d7097<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_7bdf0d7097fd>()?;
    __andromeda_prepared.revalidate(context)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::character::CharacterManager {
  /// source-name: LookupBattleCharaByEntityId
  /// Generated native callable for LookupBattleCharaByEntityId.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn lookup_battle_chara_by_entity_id_f2b0d31805<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    entity_id: u32
  ) -> Result<*mut crate::native::client::game::character::BattleChara, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f2b0d31805ee>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32
      )
        -> *mut crate::native::client::game::character::BattleChara =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, entity_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::character::CharacterManager {
  /// source-name: LookupBuddyByOwnerObject
  /// Generated native callable for LookupBuddyByOwnerObject.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn lookup_buddy_by_owner_object_190f6f0bad<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    owner: *mut crate::native::client::game::character::BattleChara
  ) -> Result<*mut crate::native::client::game::character::BattleChara, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_190f6f0badbc>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::game::character::BattleChara
      )
        -> *mut crate::native::client::game::character::BattleChara =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, owner) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::character::CharacterManager {
  /// source-name: LookupPetByOwnerObject
  /// Generated native callable for LookupPetByOwnerObject.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn lookup_pet_by_owner_object_6148e900c9<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    owner: *mut crate::native::client::game::character::BattleChara
  ) -> Result<*mut crate::native::client::game::character::BattleChara, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6148e900c904>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::game::character::BattleChara
      )
        -> *mut crate::native::client::game::character::BattleChara =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, owner) });
    }
  }
}