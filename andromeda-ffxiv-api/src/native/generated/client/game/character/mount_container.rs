// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MountContainer {
  #[doc = "source-name: ContainerInterface"]
  pub container_interface: crate::native::client::game::character::ContainerInterface,
  #[doc = "source-name: MountObject"]
  pub mount_object: *mut crate::native::client::game::character::Character,
  #[doc = "source-name: MountId"]
  pub mount_id: u16,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: DismountTimer"]
  pub dismount_timer: f32,
  #[doc = "source-name: Flags"]
  pub flags: u8,
  pub __pad_1: [u8; 3],
  #[doc = "source-name: _mountedEntityIds"]
  pub _mounted_entity_ids: [u32; 7],
  pub __tail: [u8; 40]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MountContainer {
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
impl crate::native::client::game::character::MountContainer {
  /// source-name: CreateAndSetupMount
  /// Generated native callable for CreateAndSetupMount.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn create_and_setup_mount_e9b4ab0b96<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    mount_id: i16,
    buddy_model_top: u32,
    buddy_model_body: u32,
    buddy_model_legs: u32,
    buddy_stain: u8,
    unk6: u8,
    unk7: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e9b4ab0b96ba>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i16, u32, u32, u32, u8, u8, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          mount_id,
          buddy_model_top,
          buddy_model_body,
          buddy_model_legs,
          buddy_stain,
          unk6,
          unk7
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::character::MountContainer {
  /// source-name: SetupMount
  /// Generated native callable for SetupMount.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn setup_mount_a8baefbd86<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    mount_id: i16,
    buddy_model_top: u32,
    buddy_model_body: u32,
    buddy_model_legs: u32,
    buddy_stain: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a8baefbd865a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i16, u32, u32, u32, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          mount_id,
          buddy_model_top,
          buddy_model_body,
          buddy_model_legs,
          buddy_stain
        )
      });
    }
  }
}