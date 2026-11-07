// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `set_layer_f4e155b588`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_layer<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::layout_engine::layer::LayerManager
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_layer_f4e155b588::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `set_properties_506d78954a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_properties<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::layout_engine::FileLayerGroupInstance
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_properties_506d78954a::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `set_rotation_impl_6e92f4c68b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_rotation_impl<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::interop::framework::Quaternion
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_rotation_impl_6e92f4c68b::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `set_scale_impl_3cd0b09de6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_scale_impl<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::interop::framework::Vector3
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_scale_impl_3cd0b09de6::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `set_transform_36a62dddaf`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_transform<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::layout_engine::Transform
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_transform_36a62dddaf::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `set_transform_impl_c924c93a52`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_transform_impl<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::layout_engine::Transform
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_transform_impl_c924c93a52::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `set_translation_impl_25e9fcc03b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_translation_impl<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::interop::framework::Vector3
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_translation_impl_25e9fcc03b::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `update_collider_771b664a6d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_collider<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_collider_771b664a6d::<P>(receiver, context) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `want_to_be_active_5ced91b296`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn want_to_be_active<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::want_to_be_active_5ced91b296::<P>(receiver, context) }
  }
}
impl crate::native::client::layout_engine::IManagerBase {
  /// Readable binding for `deinitialize_df787c7147`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn deinitialize<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::deinitialize_df787c7147::<P>(receiver, context) }
  }
}
impl crate::native::client::layout_engine::IManagerBase {
  /// Readable binding for `dtor_54c39ae985`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<*mut crate::native::client::layout_engine::IManagerBase, crate::native::support::CallError>
  {
    unsafe { Self::dtor_54c39ae985::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::IManagerBase {
  /// Readable binding for `initialize_e1ac12aa36`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn initialize<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::initialize_e1ac12aa36::<P>(receiver, context) }
  }
}
impl crate::native::client::layout_engine::IManagerBase {
  /// Readable binding for `update_787110b102`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut f32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_787110b102::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::layer::CharacterLayoutInstance {
  /// Readable binding for `get_base_id_2235416262`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_base_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_base_id_2235416262::<P>(receiver, context) }
  }
}
impl crate::native::client::layout_engine::layer::CharacterLayoutInstance {
  /// Readable binding for `get_character_5436c050ac`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_character<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::game::character::Character, crate::native::support::CallError>
  {
    unsafe { Self::get_character_5436c050ac::<P>(receiver, context) }
  }
}
impl crate::native::client::layout_engine::layer::CharacterLayoutInstance {
  /// Readable binding for `get_name_id_759ea89f13`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_name_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_name_id_759ea89f13::<P>(receiver, context) }
  }
}
impl crate::native::client::layout_engine::layer::CharacterLayoutInstance {
  /// Readable binding for `get_object_index_bec54e347c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_object_index<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_object_index_bec54e347c::<P>(receiver, context) }
  }
}
impl crate::native::client::layout_engine::layer::CharacterLayoutInstance {
  /// Readable binding for `get_quantized_position_077b5fca1f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_quantized_position<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::client::layout_engine::layer::QuantizedCharacterPosition,
    crate::native::support::CallError
  > {
    unsafe { Self::get_quantized_position_077b5fca1f::<P>(receiver, context) }
  }
}
impl crate::native::client::layout_engine::layer::LayerManager {
  /// Readable binding for `create_timeline_instance_7d0fc193b8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn create_timeline_instance<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::layout_engine::group::SharedGroupLayoutInstance,
    arg1: i32,
    arg2: i32,
    arg3: u8,
    arg4: u8,
    arg5: *mut crate::native::client::layout_engine::FileSceneTimeline,
    arg6: *mut crate::native::client::system::scheduler::instance::LayoutSharedGroupObject
  ) -> core::result::Result<
    *mut crate::native::client::layout_engine::group::TimeLineLayoutInstance,
    crate::native::support::CallError
  > {
    unsafe {
      Self::create_timeline_instance_7d0fc193b8::<P>(receiver, context, arg0, arg1, arg2, arg3, arg4, arg5, arg6)
    }
  }
}
impl crate::native::client::layout_engine::layer::TriggerBoxLayoutInstance {
  /// Readable binding for `get_layer_mask_456a1cd485`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_layer_mask<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u64, crate::native::support::CallError> {
    unsafe { Self::get_layer_mask_456a1cd485::<P>(receiver, context) }
  }
}
impl crate::native::client::layout_engine::LayoutManager {
  /// Readable binding for `set_active_festivals_4d41291a8a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_active_festivals<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::game_main_members::Festival
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_active_festivals_4d41291a8a::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::LayoutManager {
  /// Readable binding for `set_outdoor_plot_exterior_65673ebdf9`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_outdoor_plot_exterior<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: *mut crate::native::client::layout_engine::OutdoorPlotExteriorData,
    arg2: Option<unsafe extern "win64" fn(u32) -> ()>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_outdoor_plot_exterior_65673ebdf9::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::layout_engine::LayoutWorld {
  /// Readable binding for `add_rsf_entry_c2fc6dc726`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn add_rsf_entry<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u64,
    arg1: *mut u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::add_rsf_entry_c2fc6dc726::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::layout_engine::LayoutWorld {
  /// Readable binding for `instance_a93537496b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_a93537496b::<P>(context) }
  }
}
impl crate::native::client::layout_engine::LayoutWorld {
  /// Readable binding for `resolve_rsf_entry_28603368d5`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn resolve_rsf_entry<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u64
  ) -> core::result::Result<*mut u8, crate::native::support::CallError> {
    unsafe { Self::resolve_rsf_entry_28603368d5::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::LayoutWorld {
  /// Readable binding for `set_interior_fixture_4b3ae6de15`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_interior_fixture<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32,
    arg2: i16,
    arg3: i32,
    arg4: i8
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::set_interior_fixture_4b3ae6de15::<P>(context, arg0, arg1, arg2, arg3, arg4) }
  }
}
impl crate::native::client::layout_engine::LayoutWorld {
  /// Readable binding for `unload_prefetch_layout_34af4d4566`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn unload_prefetch_layout<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::unload_prefetch_layout_34af4d4566::<P>(context) }
  }
}
impl crate::native::client::layout_engine::node::ChildNodeContainer {
  /// Readable binding for `apply_transforms_8587032fd3`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn apply_transforms<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::apply_transforms_8587032fd3::<P>(receiver, context) }
  }
}
impl crate::native::client::layout_engine::node::ChildNodeContainer {
  /// Readable binding for `dtor_75566dd828`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<
    *mut crate::native::client::layout_engine::node::ChildNodeContainer,
    crate::native::support::CallError
  > {
    unsafe { Self::dtor_75566dd828::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::node::ChildNodeContainer {
  /// Readable binding for `set_colliders_active_1ad1ced1ae`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_colliders_active<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_colliders_active_1ad1ced1ae::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::node::ChildNodeInstance {
  /// Readable binding for `dtor_7c67f636f2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<
    *mut crate::native::client::layout_engine::node::ChildNodeInstance,
    crate::native::support::CallError
  > {
    unsafe { Self::dtor_7c67f636f2::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::OutdoorAreaLayoutData {
  /// Readable binding for `set_fixture_d3df26f5d7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_fixture<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32,
    arg2: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_fixture_d3df26f5d7::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
