// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct BGCollisionModule {
  pub __pad_0: [u8; 1],
  #[doc = "source-name: ShuttingDown"]
  pub shutting_down: u8,
  pub __pad_1: [u8; 6],
  #[doc = "source-name: ResourceManager"]
  pub resource_manager: *mut core::ffi::c_void,
  #[doc = "source-name: SceneManager"]
  pub scene_manager: *mut crate::native::common::component::bg_collision::SceneManager,
  #[doc = "source-name: UpdateTaskLock"]
  pub update_task_lock: isize,
  pub __pad_2: [u8; 40],
  #[doc = "source-name: WaitForUpdateTask"]
  pub wait_for_update_task: crate::native::client::system::framework::Task,
  #[doc = "source-name: UpdateFinishedEvent"]
  pub update_finished_event: isize,
  #[doc = "source-name: LoadInProgressCounter"]
  pub load_in_progress_counter: i32,
  #[doc = "source-name: ForcedStreamingSphere"]
  pub forced_streaming_sphere: crate::native::interop::framework::Vector4,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RaycastHit {
  #[doc = "source-name: Point"]
  pub point: crate::native::interop::framework::Vector3,
  #[doc = "source-name: V1"]
  pub v1: crate::native::interop::framework::Vector3,
  #[doc = "source-name: V2"]
  pub v2: crate::native::interop::framework::Vector3,
  #[doc = "source-name: V3"]
  pub v3: crate::native::interop::framework::Vector3,
  #[doc = "source-name: Normal"]
  pub normal: crate::native::interop::framework::Vector3,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Material"]
  pub material: u64,
  #[doc = "source-name: Distance"]
  pub distance: f32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: Object"]
  pub object: *mut crate::native::common::component::bg_collision::Collider
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RaycastMaterialFilter {
  #[doc = "source-name: Mask"]
  pub mask: u64,
  #[doc = "source-name: Value"]
  pub value: u64
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RaycastParams {
  #[doc = "source-name: Algorithm"]
  pub algorithm: i32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Origin"]
  pub origin: *mut crate::native::interop::framework::Vector4,
  #[doc = "source-name: Direction"]
  pub direction: *mut crate::native::interop::framework::Vector3,
  #[doc = "source-name: MaxDistance"]
  pub max_distance: *mut f32,
  #[doc = "source-name: MaxPlaneNormalY"]
  pub max_plane_normal_y: f32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: MaterialFilter"]
  pub material_filter: *mut crate::native::common::component::bg_collision::RaycastMaterialFilter,
  #[doc = "source-name: ObjectMaterialValue"]
  pub object_material_value: u64,
  #[doc = "source-name: ObjectMaterialMask"]
  pub object_material_mask: u64
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::bg_collision::BGCollisionModule {
  /// source-name: RaycastMaterialFilter
  /// Generated native callable for RaycastMaterialFilter.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn raycast_material_filter_87ad4a6bd3<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    hit_info: *mut crate::native::common::component::bg_collision::RaycastHit,
    origin: *mut crate::native::interop::framework::Vector3,
    direction: *mut crate::native::interop::framework::Vector3,
    max_distance: f32,
    layer_mask: i32,
    flags: *mut i32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_87ad4a6bd3d7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::common::component::bg_collision::RaycastHit,
        *mut crate::native::interop::framework::Vector3,
        *mut crate::native::interop::framework::Vector3,
        f32,
        i32,
        *mut i32
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          hit_info,
          origin,
          direction,
          max_distance,
          layer_mask,
          flags
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::bg_collision::BGCollisionModule {
  /// source-name: SweepSphereMaterialFilter
  /// Generated native callable for SweepSphereMaterialFilter.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn sweep_sphere_material_filter_da0cf19cb8<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    hit_info: *mut crate::native::common::component::bg_collision::RaycastHit,
    origin: *mut crate::native::interop::framework::Vector3,
    direction: *mut crate::native::interop::framework::Vector3,
    max_distance: f32,
    layer_mask: i32,
    flags: *mut i32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_da0cf19cb8e4>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::common::component::bg_collision::RaycastHit,
        *mut crate::native::interop::framework::Vector3,
        *mut crate::native::interop::framework::Vector3,
        f32,
        i32,
        *mut i32
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          hit_info,
          origin,
          direction,
          max_distance,
          layer_mask,
          flags
        )
      });
    }
  }
}