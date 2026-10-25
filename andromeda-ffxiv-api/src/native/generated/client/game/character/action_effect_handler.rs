// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct ActionEffectHandler {
  pub __storage: [u8; 3840]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionEffectHandler {
  #[doc = "source-name: _incomingEffects"]
  pub const _INCOMING_EFFECTS_OFFSET: usize = 0;
  #[doc = "source-name: _incomingEffects"]
  pub unsafe fn _incoming_effects(
    &self
  ) -> [crate::native::client::game::character::action_effect_handler_members::EffectEntry; 32] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_INCOMING_EFFECTS_OFFSET).cast())
  }
  #[doc = "source-name: _incomingEffects"]
  pub unsafe fn set__incoming_effects(
    &mut self,
    value: [crate::native::client::game::character::action_effect_handler_members::EffectEntry; 32]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_INCOMING_EFFECTS_OFFSET).cast(),
      value
    );
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::character::ActionEffectHandler {
  /// source-name: Receive
  /// Generated native callable for Receive.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn receive_6902abffb8<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    caster_entity_id: u32,
    caster_ptr: *mut crate::native::client::game::character::Character,
    target_pos: *mut crate::native::interop::framework::Vector3,
    header: *mut crate::native::client::game::character::action_effect_handler_members::Header,
    effects: *mut crate::native::client::game::character::action_effect_handler_members::TargetEffects,
    target_entity_ids: *mut crate::native::client::game::object::GameObjectId
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6902abffb848>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        u32,
        *mut crate::native::client::game::character::Character,
        *mut crate::native::interop::framework::Vector3,
        *mut crate::native::client::game::character::action_effect_handler_members::Header,
        *mut crate::native::client::game::character::action_effect_handler_members::TargetEffects,
        *mut crate::native::client::game::object::GameObjectId
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          caster_entity_id,
          caster_ptr,
          target_pos,
          header,
          effects,
          target_entity_ids
        )
      });
    }
  }
}