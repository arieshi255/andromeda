// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CompanionContainer {
  #[doc = "source-name: ContainerInterface"]
  pub container_interface: crate::native::client::game::character::ContainerInterface,
  #[doc = "source-name: CompanionObject"]
  pub companion_object: *mut crate::native::client::game::character::Companion,
  #[doc = "source-name: CompanionId"]
  pub companion_id: u16,
  #[doc = "source-name: FollowMountId"]
  pub follow_mount_id: u16,
  #[doc = "source-name: UnkFollowMountId2"]
  pub unk_follow_mount_id2: u16,
  #[doc = "source-name: Unk1E"]
  pub unk1e: u8,
  pub __tail: [u8; 1]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CompanionContainer {
  #[doc = "source-name: ContainerInterface.OwnerObject"]
  pub const BASE_CONTAINER_INTERFACE_OWNER_OBJECT_OFFSET: usize = 8;
  #[doc = "source-name: ContainerInterface.OwnerObject"]
  pub unsafe fn base_container_interface_owner_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::character::Character {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTAINER_INTERFACE_OWNER_OBJECT_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::character::CompanionContainer {
  /// source-name: SetupCompanion
  /// Generated native callable for SetupCompanion.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn setup_companion_5479f59557<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    companion_id: i16,
    param: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_5479f5955776>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i16, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, companion_id, param) });
    }
  }
}