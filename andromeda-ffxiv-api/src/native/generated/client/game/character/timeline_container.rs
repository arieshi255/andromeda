// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TimelineContainer {
  #[doc = "source-name: ContainerInterface"]
  pub container_interface: crate::native::client::game::character::ContainerInterface,
  #[doc = "source-name: TimelineSequencer"]
  pub timeline_sequencer: crate::native::client::game::control::ActionTimelineSequencer,
  #[doc = "source-name: TimelineTransit"]
  pub timeline_transit: crate::native::client::game::control::TimelineTransitController,
  #[doc = "source-name: ModelState"]
  pub model_state: u8,
  #[doc = "source-name: _animationState"]
  pub _animation_state: [u8; 2],
  pub __pad_0: [u8; 5],
  #[doc = "source-name: OverallSpeed"]
  pub overall_speed: f32,
  pub __pad_1: [u8; 26],
  #[doc = "source-name: BaseOverride"]
  pub base_override: u16,
  #[doc = "source-name: LipsOverride"]
  pub lips_override: u16,
  pub __pad_2: [u8; 30],
  #[doc = "source-name: BannerTimelineSheet"]
  pub banner_timeline_sheet: isize,
  #[doc = "source-name: BannerTimelineRowDescriptor"]
  pub banner_timeline_row_descriptor: isize,
  #[doc = "source-name: BannerTimelineRowId"]
  pub banner_timeline_row_id: u16,
  #[doc = "source-name: BannerFacialRowId"]
  pub banner_facial_row_id: u8,
  pub __pad_3: [u8; 5],
  #[doc = "source-name: BannerRequestStartTimestamp"]
  pub banner_request_start_timestamp: f32,
  pub __pad_4: [u8; 12],
  #[doc = "source-name: BannerTimelineNameOffset"]
  pub banner_timeline_name_offset: u32,
  #[doc = "source-name: BannerTimelineAdditionalData"]
  pub banner_timeline_additional_data: u32,
  #[doc = "source-name: BannerTimelineIcon"]
  pub banner_timeline_icon: i32,
  #[doc = "source-name: BannerTimelineUnlockCondition"]
  pub banner_timeline_unlock_condition: u16,
  #[doc = "source-name: BannerTimelineUnknown_70_1"]
  pub banner_timeline_unknown_70_1: u16,
  #[doc = "source-name: BannerTimelineUnknown_70_2"]
  pub banner_timeline_unknown_70_2: u16,
  #[doc = "source-name: BannerTimelineUnknown0"]
  pub banner_timeline_unknown0: u16,
  #[doc = "source-name: BannerTimelineSortKey"]
  pub banner_timeline_sort_key: u16,
  #[doc = "source-name: BannerTimelineType"]
  pub banner_timeline_type: u8,
  #[doc = "source-name: BannerTimelineAcceptClassJobCategory"]
  pub banner_timeline_accept_class_job_category: u8,
  #[doc = "source-name: BannerTimelineCategory"]
  pub banner_timeline_category: u8,
  pub __pad_5: [u8; 5],
  #[doc = "source-name: Flags3"]
  pub flags3: u8,
  pub __tail: [u8; 1]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TimelineContainer {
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
impl crate::native::client::game::character::TimelineContainer {
  /// source-name: CalculateAndApplyOverallSpeed
  /// Generated native callable for CalculateAndApplyOverallSpeed.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn calculate_and_apply_overall_speed_82b12d6d07<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_82b12d6d07ad>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::character::TimelineContainer {
  /// source-name: PlayActionTimeline
  /// Generated native callable for PlayActionTimeline.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn play_action_timeline_4c9c2dd395<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    intro_id: u16,
    loop_id: u16,
    a4: *mut core::ffi::c_void
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4c9c2dd3951b>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u16, u16, *mut core::ffi::c_void) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, intro_id, loop_id, a4) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::character::TimelineContainer {
  /// source-name: SetLipsOverrideTimeline
  /// Generated native callable for SetLipsOverrideTimeline.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_lips_override_timeline_a1100c178e<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    action_timeline_id: u16
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a1100c178ed7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u16) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, action_timeline_id) });
    }
  }
}