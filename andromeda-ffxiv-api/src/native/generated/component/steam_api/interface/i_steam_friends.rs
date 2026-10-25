// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ISteamFriends {
  #[doc = "source-name: SteamInterfaceContext"]
  pub steam_interface_context: crate::native::component::steam_api::SteamInterfaceContext
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ISteamFriends {
  #[doc = "source-name: SteamInterfaceContext.CachedInterfacePtr"]
  pub const BASE_STEAM_INTERFACE_CONTEXT_CACHED_INTERFACE_PTR_OFFSET: usize = 16;
  #[doc = "source-name: SteamInterfaceContext.CachedInterfacePtr"]
  pub unsafe fn base_steam_interface_context_cached_interface_ptr_ptr(&self) -> *const *mut core::ffi::c_void {
    (self as *const Self as *const u8)
      .add(Self::BASE_STEAM_INTERFACE_CONTEXT_CACHED_INTERFACE_PTR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ISteamFriends {
  #[doc = "source-name: SteamInterfaceContext.Counter"]
  pub const BASE_STEAM_INTERFACE_CONTEXT_COUNTER_OFFSET: usize = 8;
  #[doc = "source-name: SteamInterfaceContext.Counter"]
  pub unsafe fn base_steam_interface_context_counter_ptr(&self) -> *const usize {
    (self as *const Self as *const u8)
      .add(Self::BASE_STEAM_INTERFACE_CONTEXT_COUNTER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ISteamFriends {
  #[doc = "source-name: SteamInterfaceContext.FindOrCreateInterfaceFPtr"]
  pub const BASE_STEAM_INTERFACE_CONTEXT_FIND_OR_CREATE_INTERFACE_F_PTR_OFFSET: usize = 0;
  #[doc = "source-name: SteamInterfaceContext.FindOrCreateInterfaceFPtr"]
  pub unsafe fn base_steam_interface_context_find_or_create_interface_f_ptr_ptr(&self) -> *const u64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_STEAM_INTERFACE_CONTEXT_FIND_OR_CREATE_INTERFACE_F_PTR_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::steam_api::interface::ISteamFriends {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_2a30f54fca<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_2a30f54fcad1>()?;
    __andromeda_prepared.revalidate(context)
  }
}