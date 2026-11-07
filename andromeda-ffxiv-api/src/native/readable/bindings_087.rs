// Generated from accepted wrapper signatures; do not edit.
impl crate::native::havok::animation::rig::hkaPose {
  /// Readable binding for `enforce_skeleton_constraints_model_space_886e65c4e7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn enforce_skeleton_constraints_model_space<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::enforce_skeleton_constraints_model_space_886e65c4e7::<P>(receiver, context) }
  }
}
impl crate::native::havok::animation::rig::hkaPose {
  /// Readable binding for `get_model_space_aabb_f8c2e4ca82`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_model_space_aabb<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::havok::common::base::types::geometry::hkAabb
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::get_model_space_aabb_f8c2e4ca82::<P>(receiver, context, arg0) }
  }
}
impl crate::native::havok::animation::rig::hkaPose {
  /// Readable binding for `get_synced_pose_local_space_52b802163c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_synced_pose_local_space<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
  ) -> core::result::Result<*mut crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf, crate::native::support::CallError>{
    unsafe { Self::get_synced_pose_local_space_52b802163c::<P>(receiver, context) }
  }
}
impl crate::native::havok::animation::rig::hkaPose {
  /// Readable binding for `get_synced_pose_model_space_4a45e31726`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_synced_pose_model_space<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
  ) -> core::result::Result<*mut crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf, crate::native::support::CallError>{
    unsafe { Self::get_synced_pose_model_space_4a45e31726::<P>(receiver, context) }
  }
}
impl crate::native::havok::animation::rig::hkaPose {
  /// Readable binding for `set_pose_local_space_73450403ec`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_pose_local_space<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_pose_local_space_73450403ec::<P>(receiver, context, arg0) }
  }
}
impl crate::native::havok::animation::rig::hkaPose {
  /// Readable binding for `set_pose_model_space_30e4d66d1c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_pose_model_space<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_pose_model_space_30e4d66d1c::<P>(receiver, context, arg0) }
  }
}
impl crate::native::havok::animation::rig::hkaPose {
  /// Readable binding for `set_to_reference_pose_00669fc7a3`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_to_reference_pose<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_to_reference_pose_00669fc7a3::<P>(receiver, context) }
  }
}
impl crate::native::havok::animation::rig::hkaPose {
  /// Readable binding for `sync_local_space_4cdad16439`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn sync_local_space<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::sync_local_space_4cdad16439::<P>(receiver, context) }
  }
}
impl crate::native::havok::animation::rig::hkaPose {
  /// Readable binding for `sync_model_space_f7b98b7d93`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn sync_model_space<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::sync_model_space_f7b98b7d93::<P>(receiver, context) }
  }
}
impl crate::native::havok::animation::rig::hkaSkeletonUtils {
  /// Readable binding for `calc_aabb_6ed89513a3`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn calc_aabb<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
    arg2: *mut i16,
    arg3: *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
    arg4: *mut crate::native::havok::common::base::types::geometry::hkAabb
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::calc_aabb_6ed89513a3::<P>(context, arg0, arg1, arg2, arg3, arg4) }
  }
}
impl crate::native::havok::animation::rig::hkaSkeletonUtils {
  /// Readable binding for `enforce_pose_constraints_model_space_7ddafb6429`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn enforce_pose_constraints_model_space<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::havok::animation::rig::hkaSkeleton,
    arg1: *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
    arg2: *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::enforce_pose_constraints_model_space_7ddafb6429::<P>(context, arg0, arg1, arg2) }
  }
}
impl crate::native::havok::animation::rig::hkaSkeletonUtils {
  /// Readable binding for `get_ancestors_eb1db7ce4c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_ancestors<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::havok::animation::rig::hkaSkeleton,
    arg1: i16,
    arg2: *mut crate::native::havok::common::base::container::array::hkArray__short
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::get_ancestors_eb1db7ce4c::<P>(context, arg0, arg1, arg2) }
  }
}
impl crate::native::havok::animation::rig::hkaSkeletonUtils {
  /// Readable binding for `has_valid_partitions_ef480ab82e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn has_valid_partitions<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::havok::animation::rig::hkaSkeleton
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::has_valid_partitions_ef480ab82e::<P>(context, arg0) }
  }
}
impl crate::native::havok::animation::rig::hkaSkeletonUtils {
  /// Readable binding for `mark_descendants_c3c932953e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn mark_descendants<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::havok::animation::rig::hkaSkeleton,
    arg1: i32,
    arg2: *mut u8,
    arg3: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::mark_descendants_c3c932953e::<P>(context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::havok::animation::rig::hkaSkeletonUtils {
  /// Readable binding for `transform_local_pose_to_model_pose_cb9b9aa70a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn transform_local_pose_to_model_pose<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: *mut i16,
    arg2: *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
    arg3: *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::transform_local_pose_to_model_pose_cb9b9aa70a::<P>(context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::havok::animation::rig::hkaSkeletonUtils {
  /// Readable binding for `transform_local_pose_to_world_pose_09264dc9c7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn transform_local_pose_to_world_pose<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: *mut i16,
    arg2: *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
    arg3: *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
    arg4: *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::transform_local_pose_to_world_pose_09264dc9c7::<P>(context, arg0, arg1, arg2, arg3, arg4) }
  }
}
impl crate::native::havok::animation::rig::hkaSkeletonUtils {
  /// Readable binding for `transform_model_pose_to_local_pose_31d1f72c16`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn transform_model_pose_to_local_pose<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: *mut i16,
    arg2: *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
    arg3: *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::transform_model_pose_to_local_pose_31d1f72c16::<P>(context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::havok::animation::rig::hkaSkeletonUtils {
  /// Readable binding for `transform_world_pose_to_local_pose_d6736943d4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn transform_world_pose_to_local_pose<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: *mut i16,
    arg2: *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
    arg3: *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
    arg4: *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::transform_world_pose_to_local_pose_d6736943d4::<P>(context, arg0, arg1, arg2, arg3, arg4) }
  }
}
impl crate::native::havok::common::base::math::qs_transform::hkQsTransformf {
  /// Readable binding for `fast_renormalize_batch1_fa01ec75b3`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn fast_renormalize_batch1<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
    arg1: *mut f32,
    arg2: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::fast_renormalize_batch1_fa01ec75b3::<P>(context, arg0, arg1, arg2) }
  }
}
impl crate::native::havok::common::base::math::qs_transform::hkQsTransformf {
  /// Readable binding for `fast_renormalize_batch2_b6164f4626`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn fast_renormalize_batch2<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
    arg1: f32,
    arg2: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::fast_renormalize_batch2_b6164f4626::<P>(context, arg0, arg1, arg2) }
  }
}
impl crate::native::havok::common::base::math::qs_transform::hkQsTransformf {
  /// Readable binding for `fast_renormalize_quaternion_batch_1d4d74ae8d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn fast_renormalize_quaternion_batch<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
    arg1: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::fast_renormalize_quaternion_batch_1d4d74ae8d::<P>(context, arg0, arg1) }
  }
}
impl crate::native::havok::common::base::math::qs_transform::hkQsTransformf {
  /// Readable binding for `get4x4_column_major_e56cda70d0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get4x4_column_major<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut f32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::get4x4_column_major_e56cda70d0::<P>(receiver, context, arg0) }
  }
}
impl crate::native::havok::common::base::math::qs_transform::hkQsTransformf {
  /// Readable binding for `is_ok_b5bcb60768`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_ok<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: f32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_ok_b5bcb60768::<P>(receiver, context, arg0) }
  }
}
impl crate::native::havok::common::base::math::qs_transform::hkQsTransformf {
  /// Readable binding for `set_f31e864d16`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::havok::common::base::math::matrix::hkMatrix4f
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::set_f31e864d16::<P>(receiver, context, arg0) }
  }
}
impl crate::native::havok::common::base::math::qs_transform::hkQsTransformf {
  /// Readable binding for `set4x4_column_major_91042b3117`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set4x4_column_major<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut f32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::set4x4_column_major_91042b3117::<P>(receiver, context, arg0) }
  }
}
impl crate::native::havok::common::base::math::quaternion::hkQuaternionf {
  /// Readable binding for `is_ok_c0c69063ff`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_ok<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: f32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_ok_c0c69063ff::<P>(receiver, context, arg0) }
  }
}
impl crate::native::havok::common::base::math::quaternion::hkQuaternionf {
  /// Readable binding for `set_axis_angle1_9a715b9f82`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_axis_angle1<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::havok::common::base::math::vector::hkVector4f,
    arg1: f32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_axis_angle1_9a715b9f82::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::havok::common::base::math::quaternion::hkQuaternionf {
  /// Readable binding for `set_from_euler_angles1_2d83ff4077`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_from_euler_angles1<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: f32,
    arg1: f32,
    arg2: f32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_from_euler_angles1_2d83ff4077::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::havok::common::base::math::quaternion::hkQuaternionf {
  /// Readable binding for `set_from_euler_angles2_c4307aeeaa`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_from_euler_angles2<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::havok::common::base::math::vector::hkSimdFloat32,
    arg1: *mut crate::native::havok::common::base::math::vector::hkSimdFloat32,
    arg2: *mut crate::native::havok::common::base::math::vector::hkSimdFloat32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_from_euler_angles2_c4307aeeaa::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::havok::common::base::math::quaternion::hkQuaternionf {
  /// Readable binding for `set_slerp_700561b228`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_slerp<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::havok::common::base::math::quaternion::hkQuaternionf,
    arg1: *mut crate::native::havok::common::base::math::quaternion::hkQuaternionf,
    arg2: *mut crate::native::havok::common::base::math::vector::hkSimdFloat32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_slerp_700561b228::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::havok::common::base::object::hkBaseObject {
  /// Readable binding for `virt_dtor_3929af4a2c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn virt_dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<
    *mut crate::native::havok::common::base::object::hkBaseObject,
    crate::native::support::CallError
  > {
    unsafe { Self::virt_dtor_3929af4a2c::<P>(receiver, context, arg0) }
  }
}
impl crate::native::havok::common::base::object::hkReferencedObject {
  /// Readable binding for `remove_reference_45e46b7907`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn remove_reference<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::remove_reference_45e46b7907::<P>(receiver, context) }
  }
}
