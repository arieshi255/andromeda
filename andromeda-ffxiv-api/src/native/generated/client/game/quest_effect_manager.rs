// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct QuestEffectBase {
  #[doc = "source-name: VirtualTable"]
  pub virtual_table: *mut crate::native::client::game::quest_effect_base_members::QuestEffectBaseVirtualTable,
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct QuestEffectManager {
  pub __storage: [u8; 424]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEffectManager {
  #[doc = "source-name: Flags"]
  pub const FLAGS_OFFSET: usize = 400;
  #[doc = "source-name: Flags"]
  pub unsafe fn flags(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: Flags"]
  pub unsafe fn set_flags(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEffectManager {
  #[doc = "source-name: UnkColliderInstanceId"]
  pub const UNK_COLLIDER_INSTANCE_ID_OFFSET: usize = 396;
  #[doc = "source-name: UnkColliderInstanceId"]
  pub unsafe fn unk_collider_instance_id(&self) -> u16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::UNK_COLLIDER_INSTANCE_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: UnkColliderInstanceId"]
  pub unsafe fn set_unk_collider_instance_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::UNK_COLLIDER_INSTANCE_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEffectManager {
  #[doc = "source-name: UnkQuestEffectId"]
  pub const UNK_QUEST_EFFECT_ID_OFFSET: usize = 394;
  #[doc = "source-name: UnkQuestEffectId"]
  pub unsafe fn unk_quest_effect_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_QUEST_EFFECT_ID_OFFSET).cast())
  }
  #[doc = "source-name: UnkQuestEffectId"]
  pub unsafe fn set_unk_quest_effect_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UNK_QUEST_EFFECT_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEffectManager {
  #[doc = "source-name: UnkQuestId"]
  pub const UNK_QUEST_ID_OFFSET: usize = 392;
  #[doc = "source-name: UnkQuestId"]
  pub unsafe fn unk_quest_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_QUEST_ID_OFFSET).cast())
  }
  #[doc = "source-name: UnkQuestId"]
  pub unsafe fn set_unk_quest_id(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_QUEST_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEffectManager {
  #[doc = "source-name: _effectHandlers"]
  pub const _EFFECT_HANDLERS_OFFSET: usize = 0;
  #[doc = "source-name: _effectHandlers"]
  pub unsafe fn _effect_handlers(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_questeffectbase; 47] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_EFFECT_HANDLERS_OFFSET).cast())
  }
  #[doc = "source-name: _effectHandlers"]
  pub unsafe fn set__effect_handlers(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_questeffectbase; 47]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_EFFECT_HANDLERS_OFFSET).cast(),
      value
    );
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::QuestEffectBase {
  /// source-name: Dtor
  /// Generated native callable for Dtor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn dtor_f50347354a<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    free_flags: u8
  ) -> Result<*mut crate::native::client::game::QuestEffectBase, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f50347354aa9>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u8
      ) -> *mut crate::native::client::game::QuestEffectBase =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, free_flags) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::QuestEffectBase {
  /// source-name: GetLogMessageId
  /// Generated native callable for GetLogMessageId.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_log_message_id_6d30c21ebd<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6d30c21ebd14>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::QuestEffectBase {
  /// source-name: GetResult
  /// Generated native callable for GetResult.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_result_51b6857f16<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    param1: u32,
    param2: u32,
    quest_id: u16
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_51b6857f1617>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u32, u16) -> i32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, param1, param2, quest_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::QuestEffectBase {
  /// source-name: SuppressLogMessage
  /// Generated native callable for SuppressLogMessage.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn suppress_log_message_deb055d257<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_deb055d257c7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::QuestEffectManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_d3862d053d<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_d3862d053da0>()?;
    __andromeda_prepared.revalidate(context)
  }
}