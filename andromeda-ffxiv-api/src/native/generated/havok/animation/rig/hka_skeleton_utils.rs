// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Havok.Animation.Rig.hkStringCompareFunc: unsupported-native-kind-delegate
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum hkStringCompareFunc {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct hkaSkeletonUtils {
  pub __tail: [u8; 1]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::havok::animation::rig::hkaSkeletonUtils {
  /// source-name: calcAabb
  /// Generated native callable for calcAabb.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn calc_aabb_6ed89513a3<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    num_bones: u32,
    pose_local: *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
    parent_indices: *mut i16,
    world_from_model: *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
    aabb_out: *mut crate::native::havok::common::base::types::geometry::hkAabb
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6ed89513a3ae>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        u32,
        *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
        *mut i16,
        *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
        *mut crate::native::havok::common::base::types::geometry::hkAabb
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(num_bones, pose_local, parent_indices, world_from_model, aabb_out) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::havok::animation::rig::hkaSkeletonUtils {
  /// source-name: enforcePoseConstraintsModelSpace
  /// Generated native callable for enforcePoseConstraintsModelSpace.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn enforce_pose_constraints_model_space_7ddafb6429<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    skeleton: *mut crate::native::havok::animation::rig::hkaSkeleton,
    constraints_local: *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
    pose_model_in_out: *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7ddafb642936>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut crate::native::havok::animation::rig::hkaSkeleton,
        *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
        *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(skeleton, constraints_local, pose_model_in_out) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::havok::animation::rig::hkaSkeletonUtils {
  /// source-name: getAncestors
  /// Generated native callable for getAncestors.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_ancestors_eb1db7ce4c<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    skeleton: *mut crate::native::havok::animation::rig::hkaSkeleton,
    start_point: i16,
    bones_out: *mut crate::native::havok::common::base::container::array::hkArray__short
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_eb1db7ce4c35>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut crate::native::havok::animation::rig::hkaSkeleton,
        i16,
        *mut crate::native::havok::common::base::container::array::hkArray__short
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(skeleton, start_point, bones_out) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::havok::animation::rig::hkaSkeletonUtils {
  /// source-name: hasValidPartitions
  /// Generated native callable for hasValidPartitions.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn has_valid_partitions_ef480ab82e<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    skeleton: *mut crate::native::havok::animation::rig::hkaSkeleton
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ef480ab82ec8>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut crate::native::havok::animation::rig::hkaSkeleton) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(skeleton) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::havok::animation::rig::hkaSkeletonUtils {
  /// source-name: markDescendants
  /// Generated native callable for markDescendants.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn mark_descendants_c3c932953e<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    skeleton: *mut crate::native::havok::animation::rig::hkaSkeleton,
    start_bone: i32,
    bool_out: *mut u8,
    include_start: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c3c932953eb9>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut crate::native::havok::animation::rig::hkaSkeleton,
        i32,
        *mut u8,
        u8
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(skeleton, start_bone, bool_out, include_start) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::havok::animation::rig::hkaSkeletonUtils {
  /// source-name: transformLocalPoseToModelPose
  /// Generated native callable for transformLocalPoseToModelPose.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn transform_local_pose_to_model_pose_cb9b9aa70a<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    num_transforms: i32,
    parent_indices: *mut i16,
    pose_local: *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
    pose_model_out: *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_cb9b9aa70a1d>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        i32,
        *mut i16,
        *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
        *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(num_transforms, parent_indices, pose_local, pose_model_out) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::havok::animation::rig::hkaSkeletonUtils {
  /// source-name: transformLocalPoseToWorldPose
  /// Generated native callable for transformLocalPoseToWorldPose.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn transform_local_pose_to_world_pose_09264dc9c7<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    num_transforms: i32,
    parent_indices: *mut i16,
    world_from_model: *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
    pose_local: *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
    pose_world_out: *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_09264dc9c755>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        i32,
        *mut i16,
        *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
        *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
        *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          num_transforms,
          parent_indices,
          world_from_model,
          pose_local,
          pose_world_out
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::havok::animation::rig::hkaSkeletonUtils {
  /// source-name: transformModelPoseToLocalPose
  /// Generated native callable for transformModelPoseToLocalPose.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn transform_model_pose_to_local_pose_31d1f72c16<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    num_transforms: i32,
    parent_indices: *mut i16,
    pose_model: *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
    pose_local_out: *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_31d1f72c16eb>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        i32,
        *mut i16,
        *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
        *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(num_transforms, parent_indices, pose_model, pose_local_out) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::havok::animation::rig::hkaSkeletonUtils {
  /// source-name: transformWorldPoseToLocalPose
  /// Generated native callable for transformWorldPoseToLocalPose.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn transform_world_pose_to_local_pose_d6736943d4<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    num_transforms: i32,
    parent_indices: *mut i16,
    world_from_model: *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
    pose_world: *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
    pose_local_out: *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d6736943d4cb>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        i32,
        *mut i16,
        *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
        *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
        *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          num_transforms,
          parent_indices,
          world_from_model,
          pose_world,
          pose_local_out
        )
      });
    }
  }
}