// Generated from accepted wrapper signatures; do not edit.
impl crate::native::common::component::bg_collision::SceneWrapper {
  /// Readable binding for `add_collider_plane_two_sided_076bd70669`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn add_collider_plane_two_sided<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u64,
    arg1: *mut crate::native::interop::framework::Vector3,
    arg2: *mut crate::native::interop::framework::Vector3,
    arg3: *mut crate::native::interop::framework::Vector3
  ) -> core::result::Result<
    *mut crate::native::common::component::bg_collision::ColliderPlane,
    crate::native::support::CallError
  > {
    unsafe { Self::add_collider_plane_two_sided_076bd70669::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::common::component::bg_collision::SceneWrapper {
  /// Readable binding for `add_collider_sphere_b52efc2856`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn add_collider_sphere<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u64,
    arg1: *mut crate::native::interop::framework::Vector3,
    arg2: *mut crate::native::interop::framework::Vector3,
    arg3: *mut crate::native::interop::framework::Vector3
  ) -> core::result::Result<
    *mut crate::native::common::component::bg_collision::ColliderSphere,
    crate::native::support::CallError
  > {
    unsafe { Self::add_collider_sphere_b52efc2856::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::common::component::bg_collision::SceneWrapper {
  /// Readable binding for `add_collider_streamed_cd89716978`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn add_collider_streamed<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u64,
    arg1: *mut u8,
    arg2: u8
  ) -> core::result::Result<
    *mut crate::native::common::component::bg_collision::ColliderStreamed,
    crate::native::support::CallError
  > {
    unsafe { Self::add_collider_streamed_cd89716978::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::common::component::bg_collision::SceneWrapper {
  /// Readable binding for `clear_2752bd9898`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn clear<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::clear_2752bd9898::<P>(receiver, context) }
  }
}
impl crate::native::common::component::bg_collision::SceneWrapper {
  /// Readable binding for `execute_for_each_intersecting_82da705de9`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn execute_for_each_intersecting<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void,
    arg1: u64,
    arg2: *mut crate::native::common::component::bg_collision::RaycastMaterialFilter,
    arg3: *mut crate::native::interop::framework::Vector3,
    arg4: *mut crate::native::interop::framework::Vector3,
    arg5: f32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe {
      Self::execute_for_each_intersecting_82da705de9::<P>(receiver, context, arg0, arg1, arg2, arg3, arg4, arg5)
    }
  }
}
impl crate::native::common::component::bg_collision::SceneWrapper {
  /// Readable binding for `find_containing_colliders_84dd94b08e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn find_containing_colliders<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::common::component::bg_collision::scene_wrapper_members::ColliderList,
    arg1: *mut crate::native::interop::framework::Vector3
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::find_containing_colliders_84dd94b08e::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::common::component::bg_collision::SceneWrapper {
  /// Readable binding for `find_containing_colliders_check_layer_f7b7225f44`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn find_containing_colliders_check_layer<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::common::component::bg_collision::scene_wrapper_members::ColliderList,
    arg1: u64,
    arg2: *mut crate::native::interop::framework::Vector3
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::find_containing_colliders_check_layer_f7b7225f44::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::common::component::bg_collision::SceneWrapper {
  /// Readable binding for `has_loading_colliders_a9dce6c5ab`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn has_loading_colliders<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::has_loading_colliders_a9dce6c5ab::<P>(receiver, context) }
  }
}
impl crate::native::common::component::bg_collision::SceneWrapper {
  /// Readable binding for `raycast_cc5f7d43b0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn raycast<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::common::component::bg_collision::RaycastHit,
    arg1: u64,
    arg2: *mut crate::native::common::component::bg_collision::RaycastParams
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::raycast_cc5f7d43b0::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::common::component::bg_collision::SceneWrapper {
  /// Readable binding for `remove_collider_acc51c13db`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn remove_collider<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::common::component::bg_collision::Collider
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::remove_collider_acc51c13db::<P>(receiver, context, arg0) }
  }
}
impl crate::native::common::component::bg_collision::SceneWrapper {
  /// Readable binding for `set_streaming_sphere_1c0e58eddd`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_streaming_sphere<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: f32,
    arg1: f32,
    arg2: f32,
    arg3: f32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_streaming_sphere_1c0e58eddd::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::common::component::bg_collision::SceneWrapper {
  /// Readable binding for `update_colliders_6cc923504f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_colliders<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_colliders_6cc923504f::<P>(receiver, context) }
  }
}
impl crate::native::common::component::environment::AllocatorInterface {
  /// Readable binding for `dtor_6986368933`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<
    *mut crate::native::common::component::environment::AllocatorInterface,
    crate::native::support::CallError
  > {
    unsafe { Self::dtor_6986368933::<P>(receiver, context, arg0) }
  }
}
impl crate::native::common::component::environment::AllocatorInterface {
  /// Readable binding for `free_2061579472`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn free<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void
  ) -> core::result::Result<*mut core::ffi::c_void, crate::native::support::CallError> {
    unsafe { Self::free_2061579472::<P>(receiver, context, arg0) }
  }
}
impl crate::native::common::component::environment::AllocatorInterface {
  /// Readable binding for `mem_alloc_f4686caec3`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn mem_alloc<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u64
  ) -> core::result::Result<*mut core::ffi::c_void, crate::native::support::CallError> {
    unsafe { Self::mem_alloc_f4686caec3::<P>(receiver, context, arg0) }
  }
}
impl crate::native::common::component::environment::DebugInterface {
  /// Readable binding for `dtor_8889d61f54`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<
    *mut crate::native::common::component::environment::DebugInterface,
    crate::native::support::CallError
  > {
    unsafe { Self::dtor_8889d61f54::<P>(receiver, context, arg0) }
  }
}
impl crate::native::common::component::environment::ResourceInterface {
  /// Readable binding for `dtor_9dcb27656a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<
    *mut crate::native::common::component::environment::ResourceInterface,
    crate::native::support::CallError
  > {
    unsafe { Self::dtor_9dcb27656a::<P>(receiver, context, arg0) }
  }
}
impl crate::native::common::component::environment::resource_interface_members::ResourceHandleInterface {
  /// Readable binding for `dtor_49acafb5ff`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<
    *mut crate::native::common::component::environment::resource_interface_members::ResourceHandleInterface,
    crate::native::support::CallError
  > {
    unsafe { Self::dtor_49acafb5ff::<P>(receiver, context, arg0) }
  }
}
impl crate::native::common::component::environment::resource_interface_members::ResourceHandleInterface {
  /// Readable binding for `get_data_cf83084307`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut u8, crate::native::support::CallError> {
    unsafe { Self::get_data_cf83084307::<P>(receiver, context) }
  }
}
impl crate::native::common::component::environment::resource_interface_members::ResourceHandleInterface {
  /// Readable binding for `get_size_868fa73824`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_size<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_size_868fa73824::<P>(receiver, context) }
  }
}
impl crate::native::common::component::environment::resource_interface_members::ResourceHandleInterface {
  /// Readable binding for `is_load_fail_12f5d3f6a3`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_load_fail<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_load_fail_12f5d3f6a3::<P>(receiver, context) }
  }
}
impl crate::native::common::component::environment::resource_interface_members::ResourceHandleInterface {
  /// Readable binding for `is_load_succeed_f16b96e5b4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_load_succeed<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_load_succeed_f16b96e5b4::<P>(receiver, context) }
  }
}
impl crate::native::common::component::excel::ExcelResourceListener {
  /// Readable binding for `dtor_137a517170`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<
    *mut crate::native::common::component::excel::ExcelResourceListener,
    crate::native::support::CallError
  > {
    unsafe { Self::dtor_137a517170::<P>(receiver, context, arg0) }
  }
}
impl crate::native::common::component::excel::ExcelResourceListener {
  /// Readable binding for `on_resource_load_29ef8b8429`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn on_resource_load<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: isize
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::on_resource_load_29ef8b8429::<P>(receiver, context, arg0) }
  }
}
impl crate::native::common::component::excel::ExcelSheet {
  /// Readable binding for `add_waiter_c06a808c64`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn add_waiter<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::common::component::excel::ExcelSheetWaiter
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::add_waiter_c06a808c64::<P>(receiver, context, arg0) }
  }
}
impl crate::native::common::component::excel::ExcelSheet {
  /// Readable binding for `get_allocated_row_count_e34373e3df`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_allocated_row_count<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_allocated_row_count_e34373e3df::<P>(receiver, context) }
  }
}
impl crate::native::common::component::excel::ExcelSheet {
  /// Readable binding for `get_row_by_descriptor_8d70b6c679`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_row_by_descriptor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::excel::ExcelRowDescriptor,
    arg1: *mut u32
  ) -> core::result::Result<*mut crate::native::component::excel::IExcelRowWrapper, crate::native::support::CallError>
  {
    unsafe { Self::get_row_by_descriptor_8d70b6c679::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::common::component::excel::ExcelSheet {
  /// Readable binding for `get_row_by_id_52a0373ad6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_row_by_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut u32
  ) -> core::result::Result<*mut crate::native::component::excel::IExcelRowWrapper, crate::native::support::CallError>
  {
    unsafe { Self::get_row_by_id_52a0373ad6::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::common::component::excel::ExcelSheet {
  /// Readable binding for `get_row_by_index_02545cace1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_row_by_index<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::component::excel::ExcelRowDescriptor
  ) -> core::result::Result<*mut crate::native::component::excel::IExcelRowWrapper, crate::native::support::CallError>
  {
    unsafe { Self::get_row_by_index_02545cace1::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::common::component::excel::ExcelSheet {
  /// Readable binding for `get_sub_row_by_descriptor_284be1415f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_sub_row_by_descriptor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::excel::ExcelRowDescriptor,
    arg1: *mut u32
  ) -> core::result::Result<*mut crate::native::component::excel::IExcelRowWrapper, crate::native::support::CallError>
  {
    unsafe { Self::get_sub_row_by_descriptor_284be1415f::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::common::component::excel::ExcelSheet {
  /// Readable binding for `remove_waiter_cd5347871e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn remove_waiter<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::common::component::excel::ExcelSheetWaiter
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::remove_waiter_cd5347871e::<P>(receiver, context, arg0) }
  }
}
impl crate::native::common::component::excel::ExcelSheetWaiter {
  /// Readable binding for `dtor_6acde312f1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<
    *mut crate::native::common::component::excel::ExcelSheetWaiter,
    crate::native::support::CallError
  > {
    unsafe { Self::dtor_6acde312f1::<P>(receiver, context, arg0) }
  }
}
