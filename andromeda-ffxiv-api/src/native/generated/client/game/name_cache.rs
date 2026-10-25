// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct NameCache {
  pub __storage: [u8; 29620]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NameCache {
  #[doc = "source-name: IsRequestingName"]
  pub const IS_REQUESTING_NAME_OFFSET: usize = 29612;
  #[doc = "source-name: IsRequestingName"]
  pub unsafe fn is_requesting_name(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_REQUESTING_NAME_OFFSET).cast())
  }
  #[doc = "source-name: IsRequestingName"]
  pub unsafe fn set_is_requesting_name(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_REQUESTING_NAME_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NameCache {
  #[doc = "source-name: NextContentIdCacheIndex"]
  pub const NEXT_CONTENT_ID_CACHE_INDEX_OFFSET: usize = 29608;
  #[doc = "source-name: NextContentIdCacheIndex"]
  pub unsafe fn next_content_id_cache_index(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::NEXT_CONTENT_ID_CACHE_INDEX_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: NextContentIdCacheIndex"]
  pub unsafe fn set_next_content_id_cache_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::NEXT_CONTENT_ID_CACHE_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NameCache {
  #[doc = "source-name: NextEntityCacheIndex"]
  pub const NEXT_ENTITY_CACHE_INDEX_OFFSET: usize = 15200;
  #[doc = "source-name: NextEntityCacheIndex"]
  pub unsafe fn next_entity_cache_index(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NEXT_ENTITY_CACHE_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: NextEntityCacheIndex"]
  pub unsafe fn set_next_entity_cache_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::NEXT_ENTITY_CACHE_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NameCache {
  #[doc = "source-name: RequestTimeoutTimer"]
  pub const REQUEST_TIMEOUT_TIMER_OFFSET: usize = 29616;
  #[doc = "source-name: RequestTimeoutTimer"]
  pub unsafe fn request_timeout_timer(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REQUEST_TIMEOUT_TIMER_OFFSET).cast())
  }
  #[doc = "source-name: RequestTimeoutTimer"]
  pub unsafe fn set_request_timeout_timer(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::REQUEST_TIMEOUT_TIMER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NameCache {
  #[doc = "source-name: _contentIdCache"]
  pub const _CONTENT_ID_CACHE_OFFSET: usize = 15208;
  #[doc = "source-name: _contentIdCache"]
  pub unsafe fn _content_id_cache(
    &self
  ) -> [crate::native::client::game::name_cache_members::ContentIdCacheEntry; 200] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_CONTENT_ID_CACHE_OFFSET).cast())
  }
  #[doc = "source-name: _contentIdCache"]
  pub unsafe fn set__content_id_cache(
    &mut self,
    value: [crate::native::client::game::name_cache_members::ContentIdCacheEntry; 200]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_CONTENT_ID_CACHE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NameCache {
  #[doc = "source-name: _entityCache"]
  pub const _ENTITY_CACHE_OFFSET: usize = 0;
  #[doc = "source-name: _entityCache"]
  pub unsafe fn _entity_cache(&self) -> [crate::native::client::game::name_cache_members::EntityCacheEntry; 200] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ENTITY_CACHE_OFFSET).cast())
  }
  #[doc = "source-name: _entityCache"]
  pub unsafe fn set__entity_cache(
    &mut self,
    value: [crate::native::client::game::name_cache_members::EntityCacheEntry; 200]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_ENTITY_CACHE_OFFSET).cast(),
      value
    );
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::NameCache {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_967c274dd4<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_967c274dd427>()?;
    __andromeda_prepared.revalidate(context)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::NameCache {
  /// source-name: SaveCharacterInfoForEntityId
  /// Generated native callable for SaveCharacterInfoForEntityId.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn save_character_info_for_entity_id_105a38a1ae<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    entity_id: u32,
    character_info: *mut crate::native::client::game::name_cache_members::CharacterInfo
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_105a38a1aea9>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32,
        *mut crate::native::client::game::name_cache_members::CharacterInfo
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, entity_id, character_info) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::NameCache {
  /// source-name: TryGetCharacterInfoByEntityId
  /// Generated native callable for TryGetCharacterInfoByEntityId.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn try_get_character_info_by_entity_id_48762be823<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    entity_id: u32,
    out_character_info: *mut crate::native::client::game::name_cache_members::CharacterInfo
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_48762be823ec>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32,
        *mut crate::native::client::game::name_cache_members::CharacterInfo
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, entity_id, out_character_info) });
    }
  }
}