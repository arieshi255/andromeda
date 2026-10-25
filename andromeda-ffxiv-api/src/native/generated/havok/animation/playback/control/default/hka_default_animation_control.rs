// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct hkaDefaultAnimationControl {
  pub __storage: [u8; 192]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaDefaultAnimationControl {
  #[doc = "source-name: CropEndAmountLocalTime"]
  pub const CROP_END_AMOUNT_LOCAL_TIME_OFFSET: usize = 160;
  #[doc = "source-name: CropEndAmountLocalTime"]
  pub unsafe fn crop_end_amount_local_time(&self) -> f32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CROP_END_AMOUNT_LOCAL_TIME_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CropEndAmountLocalTime"]
  pub unsafe fn set_crop_end_amount_local_time(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CROP_END_AMOUNT_LOCAL_TIME_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaDefaultAnimationControl {
  #[doc = "source-name: CropStartAmountLocalTime"]
  pub const CROP_START_AMOUNT_LOCAL_TIME_OFFSET: usize = 156;
  #[doc = "source-name: CropStartAmountLocalTime"]
  pub unsafe fn crop_start_amount_local_time(&self) -> f32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CROP_START_AMOUNT_LOCAL_TIME_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CropStartAmountLocalTime"]
  pub unsafe fn set_crop_start_amount_local_time(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CROP_START_AMOUNT_LOCAL_TIME_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaDefaultAnimationControl {
  #[doc = "source-name: DefaultListeners"]
  pub const DEFAULT_LISTENERS_OFFSET: usize = 168;
  #[doc = "source-name: DefaultListeners"]
  pub unsafe fn default_listeners(&self) -> crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_animation_playback_control_default_hkadefaultanimationcontro_1688e2b6{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEFAULT_LISTENERS_OFFSET).cast())
  }
  #[doc = "source-name: DefaultListeners"]
  pub unsafe fn set_default_listeners(
    &mut self,
    value: crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_animation_playback_control_default_hkadefaultanimationcontro_1688e2b6
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DEFAULT_LISTENERS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaDefaultAnimationControl {
  #[doc = "source-name: EaseInCurve"]
  pub const EASE_IN_CURVE_OFFSET: usize = 112;
  #[doc = "source-name: EaseInCurve"]
  pub unsafe fn ease_in_curve(&self) -> crate::native::havok::common::base::math::vector::hkVector4f {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EASE_IN_CURVE_OFFSET).cast())
  }
  #[doc = "source-name: EaseInCurve"]
  pub unsafe fn set_ease_in_curve(&mut self, value: crate::native::havok::common::base::math::vector::hkVector4f) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EASE_IN_CURVE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaDefaultAnimationControl {
  #[doc = "source-name: EaseInvDuration"]
  pub const EASE_INV_DURATION_OFFSET: usize = 144;
  #[doc = "source-name: EaseInvDuration"]
  pub unsafe fn ease_inv_duration(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EASE_INV_DURATION_OFFSET).cast())
  }
  #[doc = "source-name: EaseInvDuration"]
  pub unsafe fn set_ease_inv_duration(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EASE_INV_DURATION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaDefaultAnimationControl {
  #[doc = "source-name: EaseOutCurve"]
  pub const EASE_OUT_CURVE_OFFSET: usize = 128;
  #[doc = "source-name: EaseOutCurve"]
  pub unsafe fn ease_out_curve(&self) -> crate::native::havok::common::base::math::vector::hkVector4f {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EASE_OUT_CURVE_OFFSET).cast())
  }
  #[doc = "source-name: EaseOutCurve"]
  pub unsafe fn set_ease_out_curve(&mut self, value: crate::native::havok::common::base::math::vector::hkVector4f) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EASE_OUT_CURVE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaDefaultAnimationControl {
  #[doc = "source-name: EaseStatus"]
  pub const EASE_STATUS_OFFSET: usize = 152;
  #[doc = "source-name: EaseStatus"]
  pub unsafe fn ease_status(
    &self
  ) -> crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::EaseStatusEnum
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EASE_STATUS_OFFSET).cast())
  }
  #[doc = "source-name: EaseStatus"]
  pub unsafe fn set_ease_status(
    &mut self,
    value: crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::EaseStatusEnum
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EASE_STATUS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaDefaultAnimationControl {
  #[doc = "source-name: EaseT"]
  pub const EASE_T_OFFSET: usize = 148;
  #[doc = "source-name: EaseT"]
  pub unsafe fn ease_t(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EASE_T_OFFSET).cast())
  }
  #[doc = "source-name: EaseT"]
  pub unsafe fn set_ease_t(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EASE_T_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaDefaultAnimationControl {
  #[doc = "source-name: Mapper"]
  pub const MAPPER_OFFSET: usize = 184;
  #[doc = "source-name: Mapper"]
  pub unsafe fn mapper(&self) -> *mut crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlMapperData{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAPPER_OFFSET).cast())
  }
  #[doc = "source-name: Mapper"]
  pub unsafe fn set_mapper(
    &mut self,
    value: *mut crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlMapperData
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAPPER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaDefaultAnimationControl {
  #[doc = "source-name: MasterWeight"]
  pub const MASTER_WEIGHT_OFFSET: usize = 88;
  #[doc = "source-name: MasterWeight"]
  pub unsafe fn master_weight(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MASTER_WEIGHT_OFFSET).cast())
  }
  #[doc = "source-name: MasterWeight"]
  pub unsafe fn set_master_weight(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MASTER_WEIGHT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaDefaultAnimationControl {
  #[doc = "source-name: MaxCycles"]
  pub const MAX_CYCLES_OFFSET: usize = 104;
  #[doc = "source-name: MaxCycles"]
  pub unsafe fn max_cycles(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_CYCLES_OFFSET).cast())
  }
  #[doc = "source-name: MaxCycles"]
  pub unsafe fn set_max_cycles(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAX_CYCLES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaDefaultAnimationControl {
  #[doc = "source-name: OverflowCount"]
  pub const OVERFLOW_COUNT_OFFSET: usize = 96;
  #[doc = "source-name: OverflowCount"]
  pub unsafe fn overflow_count(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OVERFLOW_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: OverflowCount"]
  pub unsafe fn set_overflow_count(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::OVERFLOW_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaDefaultAnimationControl {
  #[doc = "source-name: PlaybackSpeed"]
  pub const PLAYBACK_SPEED_OFFSET: usize = 92;
  #[doc = "source-name: PlaybackSpeed"]
  pub unsafe fn playback_speed(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PLAYBACK_SPEED_OFFSET).cast())
  }
  #[doc = "source-name: PlaybackSpeed"]
  pub unsafe fn set_playback_speed(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PLAYBACK_SPEED_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaDefaultAnimationControl {
  #[doc = "source-name: UnderflowCount"]
  pub const UNDERFLOW_COUNT_OFFSET: usize = 100;
  #[doc = "source-name: UnderflowCount"]
  pub unsafe fn underflow_count(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNDERFLOW_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: UnderflowCount"]
  pub unsafe fn set_underflow_count(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UNDERFLOW_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaDefaultAnimationControl {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaDefaultAnimationControl {
  #[doc = "source-name: hkaAnimationControl"]
  pub const HKA_ANIMATION_CONTROL_OFFSET: usize = 0;
  #[doc = "source-name: hkaAnimationControl"]
  pub unsafe fn hka_animation_control(
    &self
  ) -> crate::native::havok::animation::playback::control::hkaAnimationControl {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HKA_ANIMATION_CONTROL_OFFSET).cast())
  }
  #[doc = "source-name: hkaAnimationControl"]
  pub unsafe fn set_hka_animation_control(
    &mut self,
    value: crate::native::havok::animation::playback::control::hkaAnimationControl
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HKA_ANIMATION_CONTROL_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaDefaultAnimationControl {
  #[doc = "source-name: hkaAnimationControl.Binding"]
  pub const BASE_HKA_ANIMATION_CONTROL_BINDING_OFFSET: usize = 56;
  #[doc = "source-name: hkaAnimationControl.Binding"]  pub unsafe fn base_hka_animation_control_binding_ptr(&self) -> *const crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_animation_animation_hkaanimationbinding{
    (self as *const Self as *const u8)
      .add(Self::BASE_HKA_ANIMATION_CONTROL_BINDING_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaDefaultAnimationControl {
  #[doc = "source-name: hkaAnimationControl.FloatTrackWeights"]
  pub const BASE_HKA_ANIMATION_CONTROL_FLOAT_TRACK_WEIGHTS_OFFSET: usize = 40;
  #[doc = "source-name: hkaAnimationControl.FloatTrackWeights"]
  pub unsafe fn base_hka_animation_control_float_track_weights_ptr(
    &self
  ) -> *const crate::native::havok::common::base::container::array::hkArray__byte {
    (self as *const Self as *const u8)
      .add(Self::BASE_HKA_ANIMATION_CONTROL_FLOAT_TRACK_WEIGHTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaDefaultAnimationControl {
  #[doc = "source-name: hkaAnimationControl.Listeners"]
  pub const BASE_HKA_ANIMATION_CONTROL_LISTENERS_OFFSET: usize = 64;
  #[doc = "source-name: hkaAnimationControl.Listeners"]  pub unsafe fn base_hka_animation_control_listeners_ptr(&self) -> *const crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_animation_playback_control_hkaanimationcontrollistener{
    (self as *const Self as *const u8)
      .add(Self::BASE_HKA_ANIMATION_CONTROL_LISTENERS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaDefaultAnimationControl {
  #[doc = "source-name: hkaAnimationControl.LocalTime"]
  pub const BASE_HKA_ANIMATION_CONTROL_LOCAL_TIME_OFFSET: usize = 16;
  #[doc = "source-name: hkaAnimationControl.LocalTime"]
  pub unsafe fn base_hka_animation_control_local_time_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HKA_ANIMATION_CONTROL_LOCAL_TIME_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaDefaultAnimationControl {
  #[doc = "source-name: hkaAnimationControl.MemSizeAndRefCount"]
  pub const BASE_HKA_ANIMATION_CONTROL_MEM_SIZE_AND_REF_COUNT_OFFSET: usize = 8;
  #[doc = "source-name: hkaAnimationControl.MemSizeAndRefCount"]
  pub unsafe fn base_hka_animation_control_mem_size_and_ref_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HKA_ANIMATION_CONTROL_MEM_SIZE_AND_REF_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaDefaultAnimationControl {
  #[doc = "source-name: hkaAnimationControl.MotionTrackWeight"]
  pub const BASE_HKA_ANIMATION_CONTROL_MOTION_TRACK_WEIGHT_OFFSET: usize = 80;
  #[doc = "source-name: hkaAnimationControl.MotionTrackWeight"]
  pub unsafe fn base_hka_animation_control_motion_track_weight_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HKA_ANIMATION_CONTROL_MOTION_TRACK_WEIGHT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaDefaultAnimationControl {
  #[doc = "source-name: hkaAnimationControl.TransformTrackWeights"]
  pub const BASE_HKA_ANIMATION_CONTROL_TRANSFORM_TRACK_WEIGHTS_OFFSET: usize = 24;
  #[doc = "source-name: hkaAnimationControl.TransformTrackWeights"]
  pub unsafe fn base_hka_animation_control_transform_track_weights_ptr(
    &self
  ) -> *const crate::native::havok::common::base::container::array::hkArray__byte {
    (self as *const Self as *const u8)
      .add(Self::BASE_HKA_ANIMATION_CONTROL_TRANSFORM_TRACK_WEIGHTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaDefaultAnimationControl {
  #[doc = "source-name: hkaAnimationControl.VirtualTable"]
  pub const BASE_HKA_ANIMATION_CONTROL_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: hkaAnimationControl.VirtualTable"]  pub unsafe fn base_hka_animation_control_virtual_table_ptr(&self) -> *const *mut crate::native::havok::animation::playback::control::hka_animation_control_members::hkaAnimationControlVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_HKA_ANIMATION_CONTROL_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaDefaultAnimationControl {
  #[doc = "source-name: hkaAnimationControl.Weight"]
  pub const BASE_HKA_ANIMATION_CONTROL_WEIGHT_OFFSET: usize = 20;
  #[doc = "source-name: hkaAnimationControl.Weight"]
  pub unsafe fn base_hka_animation_control_weight_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HKA_ANIMATION_CONTROL_WEIGHT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaDefaultAnimationControl {
  #[doc = "source-name: hkaAnimationControl.hkReferencedObject"]
  pub const BASE_HKA_ANIMATION_CONTROL_HK_REFERENCED_OBJECT_OFFSET: usize = 0;
  #[doc = "source-name: hkaAnimationControl.hkReferencedObject"]
  pub unsafe fn base_hka_animation_control_hk_referenced_object_ptr(
    &self
  ) -> *const crate::native::havok::common::base::object::hkReferencedObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_HKA_ANIMATION_CONTROL_HK_REFERENCED_OBJECT_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl {
  /// source-name: Ctor1
  /// Generated native callable for Ctor1.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn ctor1_b3bd18521b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    other: *mut crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl
  ) -> Result<
    *mut crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl,
    crate::native::support::CallError
  > {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b3bd18521b9b>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl) -> *mut crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, other) });
    }
  }
}