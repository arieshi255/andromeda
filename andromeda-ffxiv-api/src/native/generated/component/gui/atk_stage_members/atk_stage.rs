// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DialogueStruct {
  #[doc = "source-name: AtkStage"]
  pub atk_stage: *mut crate::native::component::gui::AtkStage,
  #[doc = "source-name: AtkDialogue"]
  pub atk_dialogue: crate::native::component::gui::AtkDialogue
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct FilterStruct {
  #[doc = "source-name: AtkStage"]
  pub atk_stage: *mut crate::native::component::gui::AtkStage,
  #[doc = "source-name: NumActiveSystemFilters"]
  pub num_active_system_filters: i16,
  #[doc = "source-name: NumActiveFilters"]
  pub num_active_filters: i16,
  #[doc = "source-name: NumActiveScreenFrames"]
  pub num_active_screen_frames: i16,
  #[doc = "source-name: AdditionalFilterAddonId"]
  pub additional_filter_addon_id: u16
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct OperationGuideStruct {
  pub __storage: [u8; 48]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OperationGuideStruct {
  #[doc = "source-name: AtkStage"]
  pub const ATK_STAGE_OFFSET: usize = 0;
  #[doc = "source-name: AtkStage"]
  pub unsafe fn atk_stage(&self) -> *mut crate::native::component::gui::AtkStage {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_STAGE_OFFSET).cast())
  }
  #[doc = "source-name: AtkStage"]
  pub unsafe fn set_atk_stage(&mut self, value: *mut crate::native::component::gui::AtkStage) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ATK_STAGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OperationGuideStruct {
  #[doc = "source-name: AttachedToAddon"]
  pub const ATTACHED_TO_ADDON_OFFSET: usize = 8;
  #[doc = "source-name: AttachedToAddon"]
  pub unsafe fn attached_to_addon(&self) -> *mut crate::native::component::gui::AtkUnitBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATTACHED_TO_ADDON_OFFSET).cast())
  }
  #[doc = "source-name: AttachedToAddon"]
  pub unsafe fn set_attached_to_addon(&mut self, value: *mut crate::native::component::gui::AtkUnitBase) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATTACHED_TO_ADDON_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OperationGuideStruct {
  #[doc = "source-name: AttachedToAddon2"]
  pub const ATTACHED_TO_ADDON2_OFFSET: usize = 16;
  #[doc = "source-name: AttachedToAddon2"]
  pub unsafe fn attached_to_addon2(&self) -> *mut crate::native::component::gui::AtkUnitBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATTACHED_TO_ADDON2_OFFSET).cast())
  }
  #[doc = "source-name: AttachedToAddon2"]
  pub unsafe fn set_attached_to_addon2(&mut self, value: *mut crate::native::component::gui::AtkUnitBase) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATTACHED_TO_ADDON2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OperationGuideStruct {
  #[doc = "source-name: FocusedAddon"]
  pub const FOCUSED_ADDON_OFFSET: usize = 8;
  #[doc = "source-name: FocusedAddon"]
  pub unsafe fn focused_addon(&self) -> *mut crate::native::component::gui::AtkUnitBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FOCUSED_ADDON_OFFSET).cast())
  }
  #[doc = "source-name: FocusedAddon"]
  pub unsafe fn set_focused_addon(&mut self, value: *mut crate::native::component::gui::AtkUnitBase) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FOCUSED_ADDON_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OperationGuideStruct {
  #[doc = "source-name: GuideSourceAddon"]
  pub const GUIDE_SOURCE_ADDON_OFFSET: usize = 16;
  #[doc = "source-name: GuideSourceAddon"]
  pub unsafe fn guide_source_addon(&self) -> *mut crate::native::component::gui::AtkUnitBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GUIDE_SOURCE_ADDON_OFFSET).cast())
  }
  #[doc = "source-name: GuideSourceAddon"]
  pub unsafe fn set_guide_source_addon(&mut self, value: *mut crate::native::component::gui::AtkUnitBase) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GUIDE_SOURCE_ADDON_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OperationGuideStruct {
  #[doc = "source-name: Height"]
  pub const HEIGHT_OFFSET: usize = 34;
  #[doc = "source-name: Height"]
  pub unsafe fn height(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HEIGHT_OFFSET).cast())
  }
  #[doc = "source-name: Height"]
  pub unsafe fn set_height(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HEIGHT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OperationGuideStruct {
  #[doc = "source-name: IsActive"]
  pub const IS_ACTIVE_OFFSET: usize = 24;
  #[doc = "source-name: IsActive"]
  pub unsafe fn is_active(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_ACTIVE_OFFSET).cast())
  }
  #[doc = "source-name: IsActive"]
  pub unsafe fn set_is_active(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IS_ACTIVE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OperationGuideStruct {
  #[doc = "source-name: RequestRefresh"]
  pub const REQUEST_REFRESH_OFFSET: usize = 25;
  #[doc = "source-name: RequestRefresh"]
  pub unsafe fn request_refresh(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REQUEST_REFRESH_OFFSET).cast())
  }
  #[doc = "source-name: RequestRefresh"]
  pub unsafe fn set_request_refresh(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::REQUEST_REFRESH_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OperationGuideStruct {
  #[doc = "source-name: Scale"]
  pub const SCALE_OFFSET: usize = 40;
  #[doc = "source-name: Scale"]
  pub unsafe fn scale(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCALE_OFFSET).cast())
  }
  #[doc = "source-name: Scale"]
  pub unsafe fn set_scale(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SCALE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OperationGuideStruct {
  #[doc = "source-name: ScaleX"]
  pub const SCALE_X_OFFSET: usize = 36;
  #[doc = "source-name: ScaleX"]
  pub unsafe fn scale_x(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCALE_X_OFFSET).cast())
  }
  #[doc = "source-name: ScaleX"]
  pub unsafe fn set_scale_x(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SCALE_X_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OperationGuideStruct {
  #[doc = "source-name: ShowInMouseMode"]
  pub const SHOW_IN_MOUSE_MODE_OFFSET: usize = 26;
  #[doc = "source-name: ShowInMouseMode"]
  pub unsafe fn show_in_mouse_mode(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHOW_IN_MOUSE_MODE_OFFSET).cast())
  }
  #[doc = "source-name: ShowInMouseMode"]
  pub unsafe fn set_show_in_mouse_mode(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SHOW_IN_MOUSE_MODE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OperationGuideStruct {
  #[doc = "source-name: Width"]
  pub const WIDTH_OFFSET: usize = 32;
  #[doc = "source-name: Width"]
  pub unsafe fn width(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WIDTH_OFFSET).cast())
  }
  #[doc = "source-name: Width"]
  pub unsafe fn set_width(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::WIDTH_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OperationGuideStruct {
  #[doc = "source-name: X"]
  pub const X_OFFSET: usize = 28;
  #[doc = "source-name: X"]
  pub unsafe fn x(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::X_OFFSET).cast())
  }
  #[doc = "source-name: X"]
  pub unsafe fn set_x(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::X_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OperationGuideStruct {
  #[doc = "source-name: Y"]
  pub const Y_OFFSET: usize = 30;
  #[doc = "source-name: Y"]
  pub unsafe fn y(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::Y_OFFSET).cast())
  }
  #[doc = "source-name: Y"]
  pub unsafe fn set_y(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::Y_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::atk_stage_members::FilterStruct {
  /// source-name: AcquireFilter
  /// Generated native callable for AcquireFilter.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn acquire_filter_4c27dc250a<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    addon: *mut crate::native::component::gui::AtkUnitBase
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4c27dc250afb>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkUnitBase
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, addon) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::atk_stage_members::FilterStruct {
  /// source-name: AcquireScreenFrame
  /// Generated native callable for AcquireScreenFrame.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn acquire_screen_frame_548fc60f4d<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_548fc60f4d5d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::atk_stage_members::FilterStruct {
  /// source-name: AcquireSystemFilter
  /// Generated native callable for AcquireSystemFilter.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn acquire_system_filter_dfc06056f6<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_dfc06056f6e5>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::atk_stage_members::FilterStruct {
  /// source-name: CanAddonReceiveInput
  /// Generated native callable for CanAddonReceiveInput.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn can_addon_receive_input_a4a3d446b9<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    addon: *mut crate::native::component::gui::AtkUnitBase
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a4a3d446b948>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkUnitBase
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, addon) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::atk_stage_members::FilterStruct {
  /// source-name: ClearAdditionalFilterAddon
  /// Generated native callable for ClearAdditionalFilterAddon.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn clear_additional_filter_addon_c3bb418e66<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    addon: *mut crate::native::component::gui::AtkUnitBase
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c3bb418e66d5>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkUnitBase
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, addon) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::atk_stage_members::FilterStruct {
  /// source-name: ReleaseFilter
  /// Generated native callable for ReleaseFilter.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn release_filter_385db50646<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    addon: *mut crate::native::component::gui::AtkUnitBase
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_385db50646be>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkUnitBase
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, addon) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::atk_stage_members::FilterStruct {
  /// source-name: ReleaseScreenFrame
  /// Generated native callable for ReleaseScreenFrame.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn release_screen_frame_927d24838c<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_927d24838ccd>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::atk_stage_members::FilterStruct {
  /// source-name: ReleaseSystemFilter
  /// Generated native callable for ReleaseSystemFilter.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn release_system_filter_71940a1a72<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_71940a1a72e0>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::atk_stage_members::FilterStruct {
  /// source-name: SetAdditionalFilterAddon
  /// Generated native callable for SetAdditionalFilterAddon.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_additional_filter_addon_cc9ee2ce16<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    addon: *mut crate::native::component::gui::AtkUnitBase
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_cc9ee2ce164a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkUnitBase
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, addon) });
    }
  }
}