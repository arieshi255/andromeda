// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `destroy_primary_db5dd7b271`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn destroy_primary<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::destroy_primary_db5dd7b271::<P>(receiver, context) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `destroy_secondary_ea54797cd1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn destroy_secondary<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::destroy_secondary_ea54797cd1::<P>(receiver, context) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `dtor_ac90c812de`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<*mut crate::native::client::layout_engine::ILayoutInstance, crate::native::support::CallError>
  {
    unsafe { Self::dtor_ac90c812de::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `get_axis_aligned_bounds_impl_6595afca7c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_axis_aligned_bounds_impl<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::common::math::AxisAlignedBounds
  ) -> core::result::Result<*mut crate::native::common::math::AxisAlignedBounds, crate::native::support::CallError> {
    unsafe { Self::get_axis_aligned_bounds_impl_6595afca7c::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `get_bounding_sphere_impl_4595a01baa`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_bounding_sphere_impl<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::interop::framework::Vector4
  ) -> core::result::Result<*mut crate::native::interop::framework::Vector4, crate::native::support::CallError> {
    unsafe { Self::get_bounding_sphere_impl_4595a01baa::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `get_collider2_a9f4d77848`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_collider2<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::common::component::bg_collision::Collider,
    crate::native::support::CallError
  > {
    unsafe { Self::get_collider2_a9f4d77848::<P>(receiver, context) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `get_collider_6233d58888`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_collider<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::common::component::bg_collision::Collider,
    crate::native::support::CallError
  > {
    unsafe { Self::get_collider_6233d58888::<P>(receiver, context) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `get_color_c869537c0d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_color<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::interop::framework::Vector4
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::get_color_c869537c0d::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `get_graphics2_870d3bc4b6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_graphics2<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::graphics::scene::Object, crate::native::support::CallError> {
    unsafe { Self::get_graphics2_870d3bc4b6::<P>(receiver, context) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `get_graphics_e4b7fc82c9`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_graphics<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::graphics::scene::Object, crate::native::support::CallError> {
    unsafe { Self::get_graphics_e4b7fc82c9::<P>(receiver, context) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `get_oriented_bounds_impl_293214d0be`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_oriented_bounds_impl<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::common::math::OrientedBounds
  ) -> core::result::Result<*mut crate::native::common::math::OrientedBounds, crate::native::support::CallError> {
    unsafe { Self::get_oriented_bounds_impl_293214d0be::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `get_rotation_35f189a5d0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_rotation<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::interop::framework::Quaternion
  ) -> core::result::Result<*mut crate::native::interop::framework::Quaternion, crate::native::support::CallError> {
    unsafe { Self::get_rotation_35f189a5d0::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `get_rotation_impl_c28dd716dd`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_rotation_impl<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::interop::framework::Quaternion, crate::native::support::CallError> {
    unsafe { Self::get_rotation_impl_c28dd716dd::<P>(receiver, context) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `get_scale_ff08d57fe5`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_scale<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::interop::framework::Vector3
  ) -> core::result::Result<*mut crate::native::interop::framework::Vector3, crate::native::support::CallError> {
    unsafe { Self::get_scale_ff08d57fe5::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `get_scale_impl_218c50339c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_scale_impl<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::interop::framework::Vector3, crate::native::support::CallError> {
    unsafe { Self::get_scale_impl_218c50339c::<P>(receiver, context) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `get_size_of_ede7d5302b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_size_of<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_size_of_ede7d5302b::<P>(receiver, context) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `get_sphere_bounds_362884784f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_sphere_bounds<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::common::math::SphereBounds
  ) -> core::result::Result<*mut crate::native::common::math::SphereBounds, crate::native::support::CallError> {
    unsafe { Self::get_sphere_bounds_362884784f::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `get_transform_b65e8066cf`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_transform<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::layout_engine::Transform
  ) -> core::result::Result<*mut crate::native::client::layout_engine::Transform, crate::native::support::CallError> {
    unsafe { Self::get_transform_b65e8066cf::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `get_transform_impl_e911d77bee`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_transform_impl<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::layout_engine::Transform, crate::native::support::CallError> {
    unsafe { Self::get_transform_impl_e911d77bee::<P>(receiver, context) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `get_translation_55c9088287`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_translation<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::interop::framework::Vector3
  ) -> core::result::Result<*mut crate::native::interop::framework::Vector3, crate::native::support::CallError> {
    unsafe { Self::get_translation_55c9088287::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `get_translation_impl_44e1dcb9a8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_translation_impl<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::interop::framework::Vector3, crate::native::support::CallError> {
    unsafe { Self::get_translation_impl_44e1dcb9a8::<P>(receiver, context) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `have_primary_69da980e99`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn have_primary<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::have_primary_69da980e99::<P>(receiver, context) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `have_secondary_f819c00ec7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn have_secondary<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::have_secondary_f819c00ec7::<P>(receiver, context) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `init_34271ca9c2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn init<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void,
    arg1: *mut u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::init_34271ca9c2::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `is_collider_active_78e0c63f1b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_collider_active<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_collider_active_78e0c63f1b::<P>(receiver, context) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `is_collider_loaded_1753eab82b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_collider_loaded<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_collider_loaded_1753eab82b::<P>(receiver, context) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `is_primary_loaded_5b5c6eee56`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_primary_loaded<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_primary_loaded_5b5c6eee56::<P>(receiver, context) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `is_primary_ready_f7276877a6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_primary_ready<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_primary_ready_f7276877a6::<P>(receiver, context) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `set_active_d1fa499e9c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_active<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_active_d1fa499e9c::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `set_collider_active_6ceb4a3986`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_collider_active<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_collider_active_6ceb4a3986::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `set_color_35311e7ac9`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_color<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::interop::framework::Vector4
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_color_35311e7ac9::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `set_graphics_b6686e6553`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_graphics<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::scene::Object,
    arg1: *mut crate::native::client::layout_engine::Transform
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_graphics_b6686e6553::<P>(receiver, context, arg0, arg1) }
  }
}
