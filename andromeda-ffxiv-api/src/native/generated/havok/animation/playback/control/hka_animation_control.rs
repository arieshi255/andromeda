// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct hkaAnimationControl {
  pub __storage: [u8; 88]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimationControl {
  #[doc = "source-name: Binding"]
  pub const BINDING_OFFSET: usize = 56;
  #[doc = "source-name: Binding"]
  pub unsafe fn binding(&self) -> crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_animation_animation_hkaanimationbinding{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BINDING_OFFSET).cast())
  }
  #[doc = "source-name: Binding"]
  pub unsafe fn set_binding(
    &mut self,
    value: crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_animation_animation_hkaanimationbinding
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BINDING_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimationControl {
  #[doc = "source-name: FloatTrackWeights"]
  pub const FLOAT_TRACK_WEIGHTS_OFFSET: usize = 40;
  #[doc = "source-name: FloatTrackWeights"]
  pub unsafe fn float_track_weights(&self) -> crate::native::havok::common::base::container::array::hkArray__byte {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLOAT_TRACK_WEIGHTS_OFFSET).cast())
  }
  #[doc = "source-name: FloatTrackWeights"]
  pub unsafe fn set_float_track_weights(
    &mut self,
    value: crate::native::havok::common::base::container::array::hkArray__byte
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FLOAT_TRACK_WEIGHTS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimationControl {
  #[doc = "source-name: Listeners"]
  pub const LISTENERS_OFFSET: usize = 64;
  #[doc = "source-name: Listeners"]
  pub unsafe fn listeners(&self) -> crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_animation_playback_control_hkaanimationcontrollistener{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LISTENERS_OFFSET).cast())
  }
  #[doc = "source-name: Listeners"]
  pub unsafe fn set_listeners(
    &mut self,
    value: crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_animation_playback_control_hkaanimationcontrollistener
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LISTENERS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimationControl {
  #[doc = "source-name: LocalTime"]
  pub const LOCAL_TIME_OFFSET: usize = 16;
  #[doc = "source-name: LocalTime"]
  pub unsafe fn local_time(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOCAL_TIME_OFFSET).cast())
  }
  #[doc = "source-name: LocalTime"]
  pub unsafe fn set_local_time(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LOCAL_TIME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimationControl {
  #[doc = "source-name: MotionTrackWeight"]
  pub const MOTION_TRACK_WEIGHT_OFFSET: usize = 80;
  #[doc = "source-name: MotionTrackWeight"]
  pub unsafe fn motion_track_weight(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MOTION_TRACK_WEIGHT_OFFSET).cast())
  }
  #[doc = "source-name: MotionTrackWeight"]
  pub unsafe fn set_motion_track_weight(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MOTION_TRACK_WEIGHT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimationControl {
  #[doc = "source-name: TransformTrackWeights"]
  pub const TRANSFORM_TRACK_WEIGHTS_OFFSET: usize = 24;
  #[doc = "source-name: TransformTrackWeights"]
  pub unsafe fn transform_track_weights(&self) -> crate::native::havok::common::base::container::array::hkArray__byte {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TRANSFORM_TRACK_WEIGHTS_OFFSET).cast())
  }
  #[doc = "source-name: TransformTrackWeights"]
  pub unsafe fn set_transform_track_weights(
    &mut self,
    value: crate::native::havok::common::base::container::array::hkArray__byte
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TRANSFORM_TRACK_WEIGHTS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimationControl {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::havok::animation::playback::control::hka_animation_control_members::hkaAnimationControlVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::havok::animation::playback::control::hka_animation_control_members::hkaAnimationControlVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimationControl {
  #[doc = "source-name: Weight"]
  pub const WEIGHT_OFFSET: usize = 20;
  #[doc = "source-name: Weight"]
  pub unsafe fn weight(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WEIGHT_OFFSET).cast())
  }
  #[doc = "source-name: Weight"]
  pub unsafe fn set_weight(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::WEIGHT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimationControl {
  #[doc = "source-name: hkReferencedObject"]
  pub const HK_REFERENCED_OBJECT_OFFSET: usize = 0;
  #[doc = "source-name: hkReferencedObject"]
  pub unsafe fn hk_referenced_object(&self) -> crate::native::havok::common::base::object::hkReferencedObject {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HK_REFERENCED_OBJECT_OFFSET).cast())
  }
  #[doc = "source-name: hkReferencedObject"]
  pub unsafe fn set_hk_referenced_object(
    &mut self,
    value: crate::native::havok::common::base::object::hkReferencedObject
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HK_REFERENCED_OBJECT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimationControl {
  #[doc = "source-name: hkReferencedObject.MemSizeAndRefCount"]
  pub const BASE_HK_REFERENCED_OBJECT_MEM_SIZE_AND_REF_COUNT_OFFSET: usize = 8;
  #[doc = "source-name: hkReferencedObject.MemSizeAndRefCount"]
  pub unsafe fn base_hk_referenced_object_mem_size_and_ref_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HK_REFERENCED_OBJECT_MEM_SIZE_AND_REF_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimationControl {
  #[doc = "source-name: hkReferencedObject.VirtualTable"]
  pub const BASE_HK_REFERENCED_OBJECT_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: hkReferencedObject.VirtualTable"]  pub unsafe fn base_hk_referenced_object_virtual_table_ptr(&self) -> *const *mut crate::native::havok::common::base::object::hk_referenced_object_members::hkReferencedObjectVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_HK_REFERENCED_OBJECT_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimationControl {
  #[doc = "source-name: hkReferencedObject.hkBaseObject"]
  pub const BASE_HK_REFERENCED_OBJECT_HK_BASE_OBJECT_OFFSET: usize = 0;
  #[doc = "source-name: hkReferencedObject.hkBaseObject"]
  pub unsafe fn base_hk_referenced_object_hk_base_object_ptr(
    &self
  ) -> *const crate::native::havok::common::base::object::hkBaseObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_HK_REFERENCED_OBJECT_HK_BASE_OBJECT_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::havok::animation::playback::control::hkaAnimationControl {
  /// source-name: Ctor1
  /// Generated native callable for Ctor1.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn ctor1_d04adffd79<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    binding: *mut crate::native::havok::animation::animation::hkaAnimationBinding
  ) -> Result<
    *mut crate::native::havok::animation::playback::control::hkaAnimationControl,
    crate::native::support::CallError
  > {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d04adffd79a9>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut crate::native::havok::animation::animation::hkaAnimationBinding) -> *mut crate::native::havok::animation::playback::control::hkaAnimationControl = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, binding) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::havok::animation::playback::control::hkaAnimationControl {
  /// source-name: RemoveAnimationControlListener
  /// Generated native callable for RemoveAnimationControlListener.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn remove_animation_control_listener_e283ae9360<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    listener: *mut crate::native::havok::animation::playback::control::hkaAnimationControlListener
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e283ae9360e7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::havok::animation::playback::control::hkaAnimationControlListener
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, listener) });
    }
  }
}