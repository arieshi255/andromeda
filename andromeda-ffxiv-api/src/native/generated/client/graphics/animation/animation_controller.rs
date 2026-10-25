// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AnimationController {
  pub __storage: [u8; 88]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AnimationController {
  #[doc = "source-name: CurrentWeight"]
  pub const CURRENT_WEIGHT_OFFSET: usize = 84;
  #[doc = "source-name: CurrentWeight"]
  pub unsafe fn current_weight(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_WEIGHT_OFFSET).cast())
  }
  #[doc = "source-name: CurrentWeight"]
  pub unsafe fn set_current_weight(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_WEIGHT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AnimationController {
  #[doc = "source-name: HavokAnimatedSkeletonIndex"]
  pub const HAVOK_ANIMATED_SKELETON_INDEX_OFFSET: usize = 83;
  #[doc = "source-name: HavokAnimatedSkeletonIndex"]
  pub unsafe fn havok_animated_skeleton_index(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::HAVOK_ANIMATED_SKELETON_INDEX_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: HavokAnimatedSkeletonIndex"]
  pub unsafe fn set_havok_animated_skeleton_index(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HAVOK_ANIMATED_SKELETON_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AnimationController {
  #[doc = "source-name: HavokAnimationControl"]
  pub const HAVOK_ANIMATION_CONTROL_OFFSET: usize = 56;
  #[doc = "source-name: HavokAnimationControl"]
  pub unsafe fn havok_animation_control(
    &self
  ) -> *mut crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HAVOK_ANIMATION_CONTROL_OFFSET).cast())
  }
  #[doc = "source-name: HavokAnimationControl"]
  pub unsafe fn set_havok_animation_control(
    &mut self,
    value: *mut crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HAVOK_ANIMATION_CONTROL_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AnimationController {
  #[doc = "source-name: IntroDurationFrames"]
  pub const INTRO_DURATION_FRAMES_OFFSET: usize = 80;
  #[doc = "source-name: IntroDurationFrames"]
  pub unsafe fn intro_duration_frames(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INTRO_DURATION_FRAMES_OFFSET).cast())
  }
  #[doc = "source-name: IntroDurationFrames"]
  pub unsafe fn set_intro_duration_frames(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INTRO_DURATION_FRAMES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AnimationController {
  #[doc = "source-name: IsInIntro"]
  pub const IS_IN_INTRO_OFFSET: usize = 82;
  #[doc = "source-name: IsInIntro"]
  pub unsafe fn is_in_intro(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_IN_INTRO_OFFSET).cast())
  }
  #[doc = "source-name: IsInIntro"]
  pub unsafe fn set_is_in_intro(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IS_IN_INTRO_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AnimationController {
  #[doc = "source-name: PapResourceHandle"]
  pub const PAP_RESOURCE_HANDLE_OFFSET: usize = 64;
  #[doc = "source-name: PapResourceHandle"]
  pub unsafe fn pap_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::PartialAnimationPackResourceHandle {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PAP_RESOURCE_HANDLE_OFFSET).cast())
  }
  #[doc = "source-name: PapResourceHandle"]
  pub unsafe fn set_pap_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::PartialAnimationPackResourceHandle
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PAP_RESOURCE_HANDLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AnimationController {
  #[doc = "source-name: ReferencedClassBase"]
  pub const REFERENCED_CLASS_BASE_OFFSET: usize = 0;
  #[doc = "source-name: ReferencedClassBase"]
  pub unsafe fn referenced_class_base(&self) -> crate::native::client::graphics::ReferencedClassBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REFERENCED_CLASS_BASE_OFFSET).cast())
  }
  #[doc = "source-name: ReferencedClassBase"]
  pub unsafe fn set_referenced_class_base(&mut self, value: crate::native::client::graphics::ReferencedClassBase) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::REFERENCED_CLASS_BASE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AnimationController {
  #[doc = "source-name: Unk48"]
  pub const UNK48_OFFSET: usize = 72;
  #[doc = "source-name: Unk48"]
  pub unsafe fn unk48(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK48_OFFSET).cast())
  }
  #[doc = "source-name: Unk48"]
  pub unsafe fn set_unk48(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK48_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AnimationController {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::graphics::animation::animation_controller_members::AnimationControllerVirtualTable
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::graphics::animation::animation_controller_members::AnimationControllerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AnimationController {
  #[doc = "source-name: _listeners"]
  pub const _LISTENERS_OFFSET: usize = 24;
  #[doc = "source-name: _listeners"]
  pub unsafe fn _listeners(&self) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_animation_ianimationcontrollerlistener; 4]{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_LISTENERS_OFFSET).cast())
  }
  #[doc = "source-name: _listeners"]
  pub unsafe fn set__listeners(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_animation_ianimationcontrollerlistener;
      4]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_LISTENERS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AnimationController {
  #[doc = "source-name: hkaDefaultAnimationControlListener"]
  pub const HKA_DEFAULT_ANIMATION_CONTROL_LISTENER_OFFSET: usize = 16;
  #[doc = "source-name: hkaDefaultAnimationControlListener"]
  pub unsafe fn hka_default_animation_control_listener(&self) -> crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlListener{
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::HKA_DEFAULT_ANIMATION_CONTROL_LISTENER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: hkaDefaultAnimationControlListener"]
  pub unsafe fn set_hka_default_animation_control_listener(
    &mut self,
    value: crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlListener
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HKA_DEFAULT_ANIMATION_CONTROL_LISTENER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AnimationController {
  #[doc = "source-name: ReferencedClassBase.RefCount"]
  pub const BASE_REFERENCED_CLASS_BASE_REF_COUNT_OFFSET: usize = 8;
  #[doc = "source-name: ReferencedClassBase.RefCount"]
  pub unsafe fn base_referenced_class_base_ref_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_REFERENCED_CLASS_BASE_REF_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AnimationController {
  #[doc = "source-name: ReferencedClassBase.VirtualTable"]
  pub const BASE_REFERENCED_CLASS_BASE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ReferencedClassBase.VirtualTable"]
  pub unsafe fn base_referenced_class_base_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::referenced_class_base_members::ReferencedClassBaseVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_REFERENCED_CLASS_BASE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AnimationController {
  #[doc = "source-name: hkaDefaultAnimationControlListener.VirtualTable"]
  pub const BASE_HKA_DEFAULT_ANIMATION_CONTROL_LISTENER_VIRTUAL_TABLE_OFFSET: usize = 16;
  #[doc = "source-name: hkaDefaultAnimationControlListener.VirtualTable"]  pub unsafe fn base_hka_default_animation_control_listener_virtual_table_ptr(&self) -> *const *mut crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hka_default_animation_control_listener_members::hkaDefaultAnimationControlListenerVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_HKA_DEFAULT_ANIMATION_CONTROL_LISTENER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::animation::AnimationController {
  /// source-name: ApplyIntroCheck
  /// Generated native callable for ApplyIntroCheck.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn apply_intro_check_684fa120ab<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_684fa120ab68>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::animation::AnimationController {
  /// source-name: CreateAnimationControl
  /// Generated native callable for CreateAnimationControl.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn create_animation_control_92f3ed80ee<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    animation_binding: *mut crate::native::havok::animation::animation::hkaAnimationBinding,
    start_eased_in: u8,
    max_cycles: i16
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_92f3ed80eefe>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::havok::animation::animation::hkaAnimationBinding,
        u8,
        i16
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, animation_binding, start_eased_in, max_cycles) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::animation::AnimationController {
  /// source-name: EaseOut
  /// Generated native callable for EaseOut.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn ease_out_fd6996889b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    duration_seconds: f32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_fd6996889bdf>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, f32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, duration_seconds) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::animation::AnimationController {
  /// source-name: SetPapResourceHandle
  /// Generated native callable for SetPapResourceHandle.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_pap_resource_handle_304a786466<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    pap_resource_handle: *mut crate::native::client::system::resource::handle::PartialAnimationPackResourceHandle
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_304a786466a1>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::system::resource::handle::PartialAnimationPackResourceHandle
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, pap_resource_handle) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::animation::AnimationController {
  /// source-name: SetPlayParams
  /// Generated native callable for SetPlayParams.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_play_params_338fbc27c0<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    play_params: *mut crate::native::client::graphics::animation::PlayAnimationParams
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_338fbc27c06f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::graphics::animation::PlayAnimationParams
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, play_params) });
    }
  }
}