// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct WeatherManager {
  pub __storage: [u8; 112]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WeatherManager {
  #[doc = "source-name: CurrentDaytimeOffset"]
  pub const CURRENT_DAYTIME_OFFSET_OFFSET: usize = 102;
  #[doc = "source-name: CurrentDaytimeOffset"]
  pub unsafe fn current_daytime_offset(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_DAYTIME_OFFSET_OFFSET).cast())
  }
  #[doc = "source-name: CurrentDaytimeOffset"]
  pub unsafe fn set_current_daytime_offset(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_DAYTIME_OFFSET_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WeatherManager {
  #[doc = "source-name: IndividualWeatherId"]
  pub const INDIVIDUAL_WEATHER_ID_OFFSET: usize = 103;
  #[doc = "source-name: IndividualWeatherId"]
  pub unsafe fn individual_weather_id(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INDIVIDUAL_WEATHER_ID_OFFSET).cast())
  }
  #[doc = "source-name: IndividualWeatherId"]
  pub unsafe fn set_individual_weather_id(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INDIVIDUAL_WEATHER_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WeatherManager {
  #[doc = "source-name: WeatherId"]
  pub const WEATHER_ID_OFFSET: usize = 100;
  #[doc = "source-name: WeatherId"]
  pub unsafe fn weather_id(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WEATHER_ID_OFFSET).cast())
  }
  #[doc = "source-name: WeatherId"]
  pub unsafe fn set_weather_id(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::WEATHER_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WeatherManager {
  #[doc = "source-name: WeatherIndex"]
  pub const WEATHER_INDEX_OFFSET: usize = 96;
  #[doc = "source-name: WeatherIndex"]
  pub unsafe fn weather_index(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WEATHER_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: WeatherIndex"]
  pub unsafe fn set_weather_index(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::WEATHER_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WeatherManager {
  #[doc = "source-name: WeatherOverride"]
  pub const WEATHER_OVERRIDE_OFFSET: usize = 101;
  #[doc = "source-name: WeatherOverride"]
  pub unsafe fn weather_override(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WEATHER_OVERRIDE_OFFSET).cast())
  }
  #[doc = "source-name: WeatherOverride"]
  pub unsafe fn set_weather_override(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::WEATHER_OVERRIDE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WeatherManager {
  #[doc = "source-name: _weatherPtrs"]
  pub const _WEATHER_PTRS_OFFSET: usize = 0;
  #[doc = "source-name: _weatherPtrs"]
  pub unsafe fn _weather_ptrs(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_weathermanager_serverweather; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_WEATHER_PTRS_OFFSET).cast())
  }
  #[doc = "source-name: _weatherPtrs"]
  pub unsafe fn set__weather_ptrs(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_weathermanager_serverweather; 3]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_WEATHER_PTRS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WeatherManager {
  #[doc = "source-name: _weathers"]
  pub const _WEATHERS_OFFSET: usize = 24;
  #[doc = "source-name: _weathers"]
  pub unsafe fn _weathers(&self) -> [crate::native::client::game::weather_manager_members::ServerWeather; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_WEATHERS_OFFSET).cast())
  }
  #[doc = "source-name: _weathers"]
  pub unsafe fn set__weathers(
    &mut self,
    value: [crate::native::client::game::weather_manager_members::ServerWeather; 3]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_WEATHERS_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::WeatherManager {
  /// source-name: GetCurrentWeather
  /// Generated native callable for GetCurrentWeather.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_current_weather_ee86c8b014<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ee86c8b0140e>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::WeatherManager {
  /// source-name: GetIndividualWeather
  /// Generated native callable for GetIndividualWeather.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_individual_weather_a79c5c4a2a<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    territory_type_id: u16
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a79c5c4a2ab6>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u16) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, territory_type_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::WeatherManager {
  /// source-name: GetWeatherForDaytime
  /// Generated native callable for GetWeatherForDaytime.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_weather_for_daytime_a34c57f47c<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    territory_type_id: u16,
    daytime_offset: i32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a34c57f47cda>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u16, i32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, territory_type_id, daytime_offset) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::WeatherManager {
  /// source-name: GetWeatherForHour
  /// Generated native callable for GetWeatherForHour.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_weather_for_hour_44ea9f5b56<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    territory_type_id: u16,
    hour_offset: i32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_44ea9f5b56e8>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u16, i32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, territory_type_id, hour_offset) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::WeatherManager {
  /// source-name: HasIndividualWeather
  /// Generated native callable for HasIndividualWeather.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn has_individual_weather_14ae1429e3<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    territory_type_id: u16
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_14ae1429e34d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u16) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, territory_type_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::WeatherManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_0094475eb3<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_0094475eb390>()?;
    __andromeda_prepared.revalidate(context)
  }
}