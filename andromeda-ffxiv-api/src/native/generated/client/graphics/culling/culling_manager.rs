// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CullingManager {
    pub __pad_0: [u8; 16],
    #[doc = "source-name: Objects"]
    pub objects: *mut core::ffi::c_void,
    #[doc = "source-name: ObjectSlotMask"]
    pub object_slot_mask: *mut u32,
    #[doc = "source-name: Visibility"]
    pub visibility: *mut u32,
    pub __pad_1: [u8; 8320],
    #[doc = "source-name: CullingJobs"]
    pub culling_jobs: crate::native::client::graphics::JobSystem,
    #[doc = "source-name: CallbackJobs"]
    pub callback_jobs: crate::native::client::graphics::JobSystem,
    #[doc = "source-name: OccluderJobs"]
    pub occluder_jobs: crate::native::client::graphics::JobSystem,
    #[doc = "source-name: OcclusionTestJobs"]
    pub occlusion_test_jobs: crate::native::client::graphics::JobSystem,
    #[doc = "source-name: RenderCallbackJobs"]
    pub render_callback_jobs: crate::native::client::graphics::JobSystem,
    pub __pad_2: [u8; 16],
    #[doc = "source-name: CullingGrid"]
    pub culling_grid: *mut crate::native::client::graphics::culling::CullingGridManager,
    #[doc = "source-name: Occluders"]
    pub occluders: crate::native::std::StdSet__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_scene_drawobject,
    #[doc = "source-name: OcclusionDepth"]
    pub occlusion_depth: *mut f32,
    #[doc = "source-name: OcclusionMinDepth"]
    pub occlusion_min_depth: f32,
    #[doc = "source-name: OcclusionWidth"]
    pub occlusion_width: u32,
    #[doc = "source-name: OcclusionHeight"]
    pub occlusion_height: u32,
    pub __pad_3: [u8; 420],
    #[doc = "source-name: OcclusionTestCount"]
    pub occlusion_test_count: i32,
    #[doc = "source-name: OccludedCount"]
    pub occluded_count: i32,
    #[doc = "source-name: OccluderCount"]
    pub occluder_count: i32,
    pub __tail: [u8; 12],
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::culling::CullingManager {
  /// source-name: AddOccluder
  /// Generated native callable for AddOccluder.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn add_occluder_36b0786e5f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    draw_object: *mut crate::native::client::graphics::scene::DrawObject
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_36b0786e5fba>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::graphics::scene::DrawObject
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, draw_object) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::culling::CullingManager {
  /// source-name: ExecuteRenderCallbackJob
  /// Generated native callable for ExecuteRenderCallbackJob.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn execute_render_callback_job_11c8287eb7<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    item: *mut crate::native::client::graphics::culling::culling_manager_members::RenderCallbackJobItem
  ) -> Result<i64, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_11c8287eb7f0>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::graphics::culling::culling_manager_members::RenderCallbackJobItem
      ) -> i64 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, item) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::culling::CullingManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_c32e97ff54<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_c32e97ff5462>()?;
    __andromeda_prepared.revalidate(context)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::culling::CullingManager {
  /// source-name: RemoveOccluder
  /// Generated native callable for RemoveOccluder.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn remove_occluder_3086d3011b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    draw_object: *mut crate::native::client::graphics::scene::DrawObject
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_3086d3011bd9>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::graphics::scene::DrawObject
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, draw_object) });
    }
  }
}