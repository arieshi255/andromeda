// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CameraManager {
  pub __storage: [u8; 400]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CameraManager {
  #[doc = "source-name: ActiveCameraIndex"]
  pub const ACTIVE_CAMERA_INDEX_OFFSET: usize = 72;
  #[doc = "source-name: ActiveCameraIndex"]
  pub unsafe fn active_camera_index(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTIVE_CAMERA_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: ActiveCameraIndex"]
  pub unsafe fn set_active_camera_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ACTIVE_CAMERA_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CameraManager {
  #[doc = "source-name: AimingCamera"]
  pub const AIMING_CAMERA_OFFSET: usize = 32;
  #[doc = "source-name: AimingCamera"]
  pub unsafe fn aiming_camera(&self) -> *mut crate::native::client::game::AimingCamera {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AIMING_CAMERA_OFFSET).cast())
  }
  #[doc = "source-name: AimingCamera"]
  pub unsafe fn set_aiming_camera(&mut self, value: *mut crate::native::client::game::AimingCamera) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::AIMING_CAMERA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CameraManager {
  #[doc = "source-name: Camera"]
  pub const CAMERA_OFFSET: usize = 0;
  #[doc = "source-name: Camera"]
  pub unsafe fn camera(&self) -> *mut crate::native::client::game::Camera {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAMERA_OFFSET).cast())
  }
  #[doc = "source-name: Camera"]
  pub unsafe fn set_camera(&mut self, value: *mut crate::native::client::game::Camera) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CAMERA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CameraManager {
  #[doc = "source-name: LobbyCamera"]
  pub const LOBBY_CAMERA_OFFSET: usize = 16;
  #[doc = "source-name: LobbyCamera"]
  pub unsafe fn lobby_camera(&self) -> *mut crate::native::client::game::LobbyCamera {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOBBY_CAMERA_OFFSET).cast())
  }
  #[doc = "source-name: LobbyCamera"]
  pub unsafe fn set_lobby_camera(&mut self, value: *mut crate::native::client::game::LobbyCamera) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LOBBY_CAMERA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CameraManager {
  #[doc = "source-name: LowCutCamera"]
  pub const LOW_CUT_CAMERA_OFFSET: usize = 8;
  #[doc = "source-name: LowCutCamera"]
  pub unsafe fn low_cut_camera(&self) -> *mut crate::native::client::game::LowCutCamera {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOW_CUT_CAMERA_OFFSET).cast())
  }
  #[doc = "source-name: LowCutCamera"]
  pub unsafe fn set_low_cut_camera(&mut self, value: *mut crate::native::client::game::LowCutCamera) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LOW_CUT_CAMERA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CameraManager {
  #[doc = "source-name: PreviousCameraIndex"]
  pub const PREVIOUS_CAMERA_INDEX_OFFSET: usize = 76;
  #[doc = "source-name: PreviousCameraIndex"]
  pub unsafe fn previous_camera_index(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PREVIOUS_CAMERA_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: PreviousCameraIndex"]
  pub unsafe fn set_previous_camera_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PREVIOUS_CAMERA_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CameraManager {
  #[doc = "source-name: SpectatorCamera"]
  pub const SPECTATOR_CAMERA_OFFSET: usize = 24;
  #[doc = "source-name: SpectatorCamera"]
  pub unsafe fn spectator_camera(&self) -> *mut crate::native::client::game::SpectatorCamera {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SPECTATOR_CAMERA_OFFSET).cast())
  }
  #[doc = "source-name: SpectatorCamera"]
  pub unsafe fn set_spectator_camera(&mut self, value: *mut crate::native::client::game::SpectatorCamera) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SPECTATOR_CAMERA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CameraManager {
  #[doc = "source-name: UnkCamera"]
  pub const UNK_CAMERA_OFFSET: usize = 96;
  #[doc = "source-name: UnkCamera"]
  pub unsafe fn unk_camera(&self) -> crate::native::client::game::CameraBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_CAMERA_OFFSET).cast())
  }
  #[doc = "source-name: UnkCamera"]
  pub unsafe fn set_unk_camera(&mut self, value: crate::native::client::game::CameraBase) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_CAMERA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CameraManager {
  #[doc = "source-name: _cameras"]
  pub const _CAMERAS_OFFSET: usize = 0;
  #[doc = "source-name: _cameras"]
  pub unsafe fn _cameras(&self) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_camera; 5] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_CAMERAS_OFFSET).cast())
  }
  #[doc = "source-name: _cameras"]
  pub unsafe fn set__cameras(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_camera; 5]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_CAMERAS_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::control::CameraManager {
  /// source-name: GetActiveCamera
  /// Generated native callable for GetActiveCamera.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_active_camera_e3f072e39d<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::client::game::Camera, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e3f072e39df9>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::client::game::Camera =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}