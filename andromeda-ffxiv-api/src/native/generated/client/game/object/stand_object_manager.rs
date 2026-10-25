// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct StandObjectManager {
  #[doc = "source-name: CharacterMemory"]
  pub character_memory: *mut crate::native::client::game::character::Character,
  #[doc = "source-name: EventObjectMemory"]
  pub event_object_memory: *mut crate::native::client::game::object::EventObject,
  #[doc = "source-name: CharacterSize"]
  pub character_size: u32,
  #[doc = "source-name: EventObjectSize"]
  pub event_object_size: u32,
  #[doc = "source-name: _characters"]
  pub _characters: [crate::native::client::game::object::stand_object_manager_members::CharacterEntry; 120],
  #[doc = "source-name: _eventObjects"]
  pub _event_objects: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_object_eventobject; 20],
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::object::StandObjectManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_4973973d2f<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_4973973d2f4c>()?;
    __andromeda_prepared.revalidate(context)
  }
}