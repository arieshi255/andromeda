// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct OrnamentContainer {
  #[doc = "source-name: ContainerInterface"]
  pub container_interface: crate::native::client::game::character::ContainerInterface,
  #[doc = "source-name: OrnamentObject"]
  pub ornament_object: *mut crate::native::client::game::character::Ornament,
  #[doc = "source-name: OrnamentId"]
  pub ornament_id: u16,
  pub __pad_0: [u8; 26],
  #[doc = "source-name: AutoUmbrellaOrnamentId"]
  pub auto_umbrella_ornament_id: u16,
  pub __pad_1: [u8; 2],
  #[doc = "source-name: AutoUmbrellaCooldown"]
  pub auto_umbrella_cooldown: f32,
  #[doc = "source-name: UnkWeatherCheckResult"]
  pub unk_weather_check_result: u32,
  #[doc = "source-name: UnkAutoUmbrellaSpeed"]
  pub unk_auto_umbrella_speed: f32,
  #[doc = "source-name: Unk44"]
  pub unk44: u8,
  pub __pad_2: [u8; 3],
  #[doc = "source-name: CurrentWeatherCheckIndex"]
  pub current_weather_check_index: i32,
  pub __pad_3: [u8; 4],
  #[doc = "source-name: _unkWeatherCheckClasses"]
  pub _unk_weather_check_classes: [crate::native::interop::Pointer__nint; 2],
  #[doc = "source-name: WeatherCoverFlags"]
  pub weather_cover_flags: u8,
  #[doc = "source-name: RaycastCoverFlags"]
  pub raycast_cover_flags: u8,
  pub __pad_4: [u8; 2],
  #[doc = "source-name: _unk64"]
  pub _unk64: [u32; 4],
  pub __tail: [u8; 4]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OrnamentContainer {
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
impl crate::native::client::game::character::OrnamentContainer {
  /// source-name: SetupOrnament
  /// Generated native callable for SetupOrnament.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn setup_ornament_efc52959e2<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    ornament_id: i16,
    param: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_efc52959e255>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i16, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, ornament_id, param) });
    }
  }
}