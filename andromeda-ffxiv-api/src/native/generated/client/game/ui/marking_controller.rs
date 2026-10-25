// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct FieldMarker {
  #[doc = "source-name: Position"]
  pub position: crate::native::interop::framework::Vector3,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: X"]
  pub x: i32,
  #[doc = "source-name: Y"]
  pub y: i32,
  #[doc = "source-name: Z"]
  pub z: i32,
  #[doc = "source-name: Active"]
  pub active: u8,
  pub __tail: [u8; 3]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct MarkerPresetPlacement {
  #[doc = "source-name: _active"]
  pub _active: [u8; 8],
  #[doc = "source-name: _x"]
  pub _x: [i32; 8],
  #[doc = "source-name: _y"]
  pub _y: [i32; 8],
  #[doc = "source-name: _z"]
  pub _z: [i32; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct MarkingController {
  pub __storage: [u8; 736]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MarkingController {
  #[doc = "source-name: _fieldMarkers"]
  pub const _FIELD_MARKERS_OFFSET: usize = 480;
  #[doc = "source-name: _fieldMarkers"]
  pub unsafe fn _field_markers(&self) -> [crate::native::client::game::ui::FieldMarker; 8] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_FIELD_MARKERS_OFFSET).cast())
  }
  #[doc = "source-name: _fieldMarkers"]
  pub unsafe fn set__field_markers(&mut self, value: [crate::native::client::game::ui::FieldMarker; 8]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_FIELD_MARKERS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MarkingController {
  #[doc = "source-name: _letterMarkers"]
  pub const _LETTER_MARKERS_OFFSET: usize = 152;
  #[doc = "source-name: _letterMarkers"]
  pub unsafe fn _letter_markers(&self) -> [u32; 26] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_LETTER_MARKERS_OFFSET).cast())
  }
  #[doc = "source-name: _letterMarkers"]
  pub unsafe fn set__letter_markers(&mut self, value: [u32; 26]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_LETTER_MARKERS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MarkingController {
  #[doc = "source-name: _markerTimes"]
  pub const _MARKER_TIMES_OFFSET: usize = 256;
  #[doc = "source-name: _markerTimes"]
  pub unsafe fn _marker_times(&self) -> [i64; 17] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_MARKER_TIMES_OFFSET).cast())
  }
  #[doc = "source-name: _markerTimes"]
  pub unsafe fn set__marker_times(&mut self, value: [i64; 17]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_MARKER_TIMES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MarkingController {
  #[doc = "source-name: _markers"]
  pub const _MARKERS_OFFSET: usize = 16;
  #[doc = "source-name: _markers"]
  pub unsafe fn _markers(&self) -> [crate::native::client::game::object::GameObjectId; 17] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_MARKERS_OFFSET).cast())
  }
  #[doc = "source-name: _markers"]
  pub unsafe fn set__markers(&mut self, value: [crate::native::client::game::object::GameObjectId; 17]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_MARKERS_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::MarkingController {
  /// source-name: ClearFieldMarker
  /// Generated native callable for ClearFieldMarker.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn clear_field_marker_e48d9ef8dd<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: u32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e48d9ef8dd3a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::MarkingController {
  /// source-name: ClearFieldMarkers
  /// Generated native callable for ClearFieldMarkers.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn clear_field_markers_4dd87ca594<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4dd87ca594dd>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::MarkingController {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_a5275d4a8e<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_a5275d4a8e12>()?;
    __andromeda_prepared.revalidate(context)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::MarkingController {
  /// source-name: PlaceFieldMarker
  /// Generated native callable for PlaceFieldMarker.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn place_field_marker_156f8d5c76<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: u32,
    position: *mut crate::native::interop::framework::Vector3
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_156f8d5c76b9>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32,
        *mut crate::native::interop::framework::Vector3
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index, position) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::MarkingController {
  /// source-name: PlacePreset
  /// Generated native callable for PlacePreset.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn place_preset_7198f767ce<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    placement: *mut crate::native::client::game::ui::MarkerPresetPlacement
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7198f767cea9>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::game::ui::MarkerPresetPlacement
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, placement) });
    }
  }
}