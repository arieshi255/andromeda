// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct VfxContainer {
  #[doc = "source-name: ContainerInterface"]
  pub container_interface: crate::native::client::game::character::ContainerInterface,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: _vfxData"]
  pub _vfx_data: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_vfx_vfxdata; 14],
  pub __pad_1: [u8; 24],
  #[doc = "source-name: _tethers"]
  pub _tethers: [crate::native::client::game::character::vfx_container_members::Tether; 2],
  #[doc = "source-name: VoiceId"]
  pub voice_id: u16,
  pub __tail: [u8; 30]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxContainer {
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
impl crate::native::client::game::character::VfxContainer {
  /// source-name: LoadCharacterSound
  /// Generated native callable for LoadCharacterSound.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn load_character_sound_2d7e881c3f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    sound_number: i32,
    unk2: i32,
    unk_game_object: isize,
    auto_release: u64,
    weapon_data_index: i32,
    unk6: i32,
    unk7: u64
  ) -> Result<isize, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2d7e881c3f02>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32, i32, isize, u64, i32, i32, u64) -> isize =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          sound_number,
          unk2,
          unk_game_object,
          auto_release,
          weapon_data_index,
          unk6,
          unk7
        )
      });
    }
  }
}