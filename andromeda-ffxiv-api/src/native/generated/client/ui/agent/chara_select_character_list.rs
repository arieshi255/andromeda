// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct CharaSelectCharacterList {
  pub __storage: [u8; 640]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaSelectCharacterList {
  #[doc = "source-name: _characterMapping"]
  pub const _CHARACTER_MAPPING_OFFSET: usize = 0;
  #[doc = "source-name: _characterMapping"]
  pub unsafe fn _character_mapping(&self) -> [crate::native::client::ui::agent::CharaSelectCharacterMapping; 40] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_CHARACTER_MAPPING_OFFSET).cast())
  }
  #[doc = "source-name: _characterMapping"]
  pub unsafe fn set__character_mapping(
    &mut self,
    value: [crate::native::client::ui::agent::CharaSelectCharacterMapping; 40]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_CHARACTER_MAPPING_OFFSET).cast(),
      value
    );
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CharaSelectCharacterMapping {
  #[doc = "source-name: ContentId"]
  pub content_id: u64,
  #[doc = "source-name: ClientObjectIndex"]
  pub client_object_index: i16,
  pub __tail: [u8; 6]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::CharaSelectCharacterList {
  /// source-name: CleanupCharacters
  /// Generated native callable for CleanupCharacters.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn cleanup_characters_4b2ab2d9b0<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4b2ab2d9b089>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn() -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function() });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::CharaSelectCharacterList {
  /// source-name: GetCurrentCharacter
  /// Generated static data accessor for GetCurrentCharacter.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn get_current_character_5838613c1c<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_5838613c1c74>()?;
    __andromeda_prepared.revalidate(context)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::CharaSelectCharacterList {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_9941631c6d<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_9941631c6de7>()?;
    __andromeda_prepared.revalidate(context)
  }
}