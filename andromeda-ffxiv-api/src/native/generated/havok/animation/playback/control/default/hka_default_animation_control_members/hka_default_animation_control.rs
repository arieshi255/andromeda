// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct EaseStatusEnum(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EaseStatusEnum {
  #[doc = "source-name: EasedIn"]
  pub const EASED_IN: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EaseStatusEnum {
  #[doc = "source-name: EasedOut"]
  pub const EASED_OUT: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EaseStatusEnum {
  #[doc = "source-name: EasingIn"]
  pub const EASING_IN: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EaseStatusEnum {
  #[doc = "source-name: EasingOut"]
  pub const EASING_OUT: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EaseStatusEnum {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct hkaDefaultAnimationControlListener {
    #[doc = "source-name: VirtualTable"]
    pub virtual_table: *mut crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hka_default_animation_control_listener_members::hkaDefaultAnimationControlListenerVirtualTable,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct hkaDefaultAnimationControlMapperData {
  pub __storage: [u8; 72]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaDefaultAnimationControlMapperData {
  #[doc = "source-name: DstBoneToTrackIndices"]
  pub const DST_BONE_TO_TRACK_INDICES_OFFSET: usize = 40;
  #[doc = "source-name: DstBoneToTrackIndices"]
  pub unsafe fn dst_bone_to_track_indices(
    &self
  ) -> crate::native::havok::common::base::container::array::hkArray__short {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::DST_BONE_TO_TRACK_INDICES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: DstBoneToTrackIndices"]
  pub unsafe fn set_dst_bone_to_track_indices(
    &mut self,
    value: crate::native::havok::common::base::container::array::hkArray__short
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DST_BONE_TO_TRACK_INDICES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaDefaultAnimationControlMapperData {
  #[doc = "source-name: DstTrackToBoneIndices"]
  pub const DST_TRACK_TO_BONE_INDICES_OFFSET: usize = 56;
  #[doc = "source-name: DstTrackToBoneIndices"]
  pub unsafe fn dst_track_to_bone_indices(
    &self
  ) -> crate::native::havok::common::base::container::array::hkArray__short {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::DST_TRACK_TO_BONE_INDICES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: DstTrackToBoneIndices"]
  pub unsafe fn set_dst_track_to_bone_indices(
    &mut self,
    value: crate::native::havok::common::base::container::array::hkArray__short
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DST_TRACK_TO_BONE_INDICES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaDefaultAnimationControlMapperData {
  #[doc = "source-name: Mapper"]
  pub const MAPPER_OFFSET: usize = 16;
  #[doc = "source-name: Mapper"]
  pub unsafe fn mapper(&self) -> *mut crate::native::havok::animation::mapper::hkaSkeletonMapper {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAPPER_OFFSET).cast())
  }
  #[doc = "source-name: Mapper"]
  pub unsafe fn set_mapper(&mut self, value: *mut crate::native::havok::animation::mapper::hkaSkeletonMapper) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAPPER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaDefaultAnimationControlMapperData {
  #[doc = "source-name: SrcBoneToTrackIndices"]
  pub const SRC_BONE_TO_TRACK_INDICES_OFFSET: usize = 24;
  #[doc = "source-name: SrcBoneToTrackIndices"]
  pub unsafe fn src_bone_to_track_indices(
    &self
  ) -> crate::native::havok::common::base::container::array::hkArray__short {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SRC_BONE_TO_TRACK_INDICES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SrcBoneToTrackIndices"]
  pub unsafe fn set_src_bone_to_track_indices(
    &mut self,
    value: crate::native::havok::common::base::container::array::hkArray__short
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SRC_BONE_TO_TRACK_INDICES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaDefaultAnimationControlMapperData {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hka_default_animation_control_mapper_data_members::hkaDefaultAnimationControlMapperDataVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hka_default_animation_control_mapper_data_members::hkaDefaultAnimationControlMapperDataVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaDefaultAnimationControlMapperData {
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
impl hkaDefaultAnimationControlMapperData {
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
impl hkaDefaultAnimationControlMapperData {
  #[doc = "source-name: hkReferencedObject.VirtualTable"]
  pub const BASE_HK_REFERENCED_OBJECT_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: hkReferencedObject.VirtualTable"]  pub unsafe fn base_hk_referenced_object_virtual_table_ptr(&self) -> *const *mut crate::native::havok::common::base::object::hk_referenced_object_members::hkReferencedObjectVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_HK_REFERENCED_OBJECT_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaDefaultAnimationControlMapperData {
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
impl crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlListener {
  /// source-name: Dtor
  /// Generated native callable for Dtor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn dtor_3c6ea70ac8<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    free_flags: u8,
  ) -> Result<*mut crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlListener, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_3c6ea70ac89c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> *mut crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlListener = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, free_flags) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlListener {
  /// source-name: EasedInCallback
  /// Generated native callable for EasedInCallback.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn eased_in_callback_b84ff3167f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    control: *mut crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl,
    delta_time: f32,
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b84ff3167fe1>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl, f32) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, control, delta_time) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlListener {
  /// source-name: EasedOutCallback
  /// Generated native callable for EasedOutCallback.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn eased_out_callback_b766d34543<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    control: *mut crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl,
    delta_time: f32,
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b766d34543b5>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl, f32) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, control, delta_time) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlListener {
  /// source-name: LoopOverflowCallback
  /// Generated native callable for LoopOverflowCallback.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn loop_overflow_callback_512f1b77d4<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    control: *mut crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl,
    delta_time: f32,
    overflows: u32,
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_512f1b77d453>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl, f32, u32) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, control, delta_time, overflows) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlListener {
  /// source-name: LoopUnderflowCallback
  /// Generated native callable for LoopUnderflowCallback.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn loop_underflow_callback_2b0cf05e17<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    control: *mut crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl,
    delta_time: f32,
    underflows: u32,
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2b0cf05e170b>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl, f32, u32) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, control, delta_time, underflows) });
    }
  }
}