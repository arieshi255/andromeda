// Generated from accepted wrapper signatures; do not edit.
impl crate::native::component::excel::IExcelRowWrapper {
  /// Readable binding for `dtor_56fef9e96a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<*mut crate::native::component::excel::IExcelRowWrapper, crate::native::support::CallError>
  {
    unsafe { Self::dtor_56fef9e96a::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::exd::ExdModule {
  /// Readable binding for `get_banner_condition_by_index_9aff65008e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_banner_condition_by_index<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<*mut core::ffi::c_void, crate::native::support::CallError> {
    unsafe { Self::get_banner_condition_by_index_9aff65008e::<P>(context, arg0) }
  }
}
impl crate::native::component::exd::ExdModule {
  /// Readable binding for `get_banner_condition_unlock_state_036ed43326`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_banner_condition_unlock_state<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_banner_condition_unlock_state_036ed43326::<P>(context, arg0) }
  }
}
impl crate::native::component::exd::ExdModule {
  /// Readable binding for `get_enabled_zone_shared_group_requirement_index_c73d9905af`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_enabled_zone_shared_group_requirement_index<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_enabled_zone_shared_group_requirement_index_c73d9905af::<P>(context, arg0) }
  }
}
impl crate::native::component::exd::ExdModule {
  /// Readable binding for `get_item_row_by_id_a884623c8f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_item_row_by_id<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<*mut core::ffi::c_void, crate::native::support::CallError> {
    unsafe { Self::get_item_row_by_id_a884623c8f::<P>(context, arg0) }
  }
}
impl crate::native::component::exd::ExdModule {
  /// Readable binding for `get_role_for_class_job_id_c73b26887e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_role_for_class_job_id<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_role_for_class_job_id_c73b26887e::<P>(context, arg0) }
  }
}
impl crate::native::component::exd::ExdModule {
  /// Readable binding for `get_row_by_sheet_and_row_id_e5b0959b9e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_row_by_sheet_and_row_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::common::component::excel::ExcelSheet,
    arg1: u32
  ) -> core::result::Result<*mut crate::native::component::excel::ExcelRow, crate::native::support::CallError> {
    unsafe { Self::get_row_by_sheet_and_row_id_e5b0959b9e::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::exd::ExdModule {
  /// Readable binding for `get_row_by_sheet_and_row_index_27bf5b5b93`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_row_by_sheet_and_row_index<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::common::component::excel::ExcelSheet,
    arg1: u32
  ) -> core::result::Result<*mut crate::native::component::excel::ExcelRow, crate::native::support::CallError> {
    unsafe { Self::get_row_by_sheet_and_row_index_27bf5b5b93::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::exd::ExdModule {
  /// Readable binding for `get_row_by_sheet_index_and_row_id_34eecf3ea1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_row_by_sheet_index_and_row_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32
  ) -> core::result::Result<*mut crate::native::component::excel::ExcelRow, crate::native::support::CallError> {
    unsafe { Self::get_row_by_sheet_index_and_row_id_34eecf3ea1::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::exd::ExdModule {
  /// Readable binding for `get_row_by_sheet_index_and_row_index_a93eef0253`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_row_by_sheet_index_and_row_index<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32
  ) -> core::result::Result<*mut crate::native::component::excel::ExcelRow, crate::native::support::CallError> {
    unsafe { Self::get_row_by_sheet_index_and_row_index_a93eef0253::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::exd::ExdModule {
  /// Readable binding for `get_row_count_by_sheet_579a0c82fd`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_row_count_by_sheet<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::common::component::excel::ExcelSheet
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_row_count_by_sheet_579a0c82fd::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::exd::ExdModule {
  /// Readable binding for `get_row_count_by_sheet_index_8585f0a443`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_row_count_by_sheet_index<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_row_count_by_sheet_index_8585f0a443::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::exd::ExdModule {
  /// Readable binding for `get_sheet_by_index_f180f6866b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_sheet_by_index<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<*mut crate::native::common::component::excel::ExcelSheet, crate::native::support::CallError>
  {
    unsafe { Self::get_sheet_by_index_f180f6866b::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::exd::ExdModule {
  /// Readable binding for `is_column_rsv_27550d5338`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_column_rsv<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32,
    arg2: u32,
    arg3: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_column_rsv_27550d5338::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::component::gui::AtkArrayDataHolder {
  /// Readable binding for `get_extend_array_data_4235230633`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_extend_array_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<*mut crate::native::component::gui::ExtendArrayData, crate::native::support::CallError> {
    unsafe { Self::get_extend_array_data_4235230633::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkArrayDataHolder {
  /// Readable binding for `get_number_array_data_a06392f2ad`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_number_array_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<*mut crate::native::component::gui::NumberArrayData, crate::native::support::CallError> {
    unsafe { Self::get_number_array_data_a06392f2ad::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkArrayDataHolder {
  /// Readable binding for `get_string_array_data_3c9bc44e0f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_string_array_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<*mut crate::native::component::gui::StringArrayData, crate::native::support::CallError> {
    unsafe { Self::get_string_array_data_3c9bc44e0f::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkComponentBase {
  /// Readable binding for `clear_cursor_navigation_info_3cfc4355b1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn clear_cursor_navigation_info<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::clear_cursor_navigation_info_3cfc4355b1::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkComponentBase {
  /// Readable binding for `copy_cursor_navigation_info_from_f36b268a2e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn copy_cursor_navigation_info_from<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::gui::AtkComponentBase
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::copy_cursor_navigation_info_from_f36b268a2e::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkComponentBase {
  /// Readable binding for `ctor_6929a55d0f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::component::gui::AtkComponentBase, crate::native::support::CallError> {
    unsafe { Self::ctor_6929a55d0f::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkComponentBase {
  /// Readable binding for `deinitialize_d3f710c38c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn deinitialize<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::deinitialize_d3f710c38c::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkComponentBase {
  /// Readable binding for `draw_49816d0043`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn draw<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::draw_49816d0043::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkComponentBase {
  /// Readable binding for `get_atk_res_node_d2ed1a38a7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_atk_res_node<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::component::gui::AtkResNode, crate::native::support::CallError> {
    unsafe { Self::get_atk_res_node_d2ed1a38a7::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkComponentBase {
  /// Readable binding for `get_collision_node_at_coords_ca0d91d691`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_collision_node_at_coords<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i16,
    arg1: i16
  ) -> core::result::Result<*mut crate::native::component::gui::AtkResNode, crate::native::support::CallError> {
    unsafe { Self::get_collision_node_at_coords_ca0d91d691::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::gui::AtkComponentBase {
  /// Readable binding for `get_component_by_id_4801b5e011`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_component_by_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<*mut crate::native::component::gui::AtkComponentBase, crate::native::support::CallError> {
    unsafe { Self::get_component_by_id_4801b5e011::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkComponentBase {
  /// Readable binding for `get_component_item_renderer_by_id_df9d22e083`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_component_item_renderer_by_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<
    *mut crate::native::component::gui::AtkComponentListItemRenderer,
    crate::native::support::CallError
  > {
    unsafe { Self::get_component_item_renderer_by_id_df9d22e083::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkComponentBase {
  /// Readable binding for `get_focus_node_2e12bbd6c1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_focus_node<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::component::gui::AtkResNode, crate::native::support::CallError> {
    unsafe { Self::get_focus_node_2e12bbd6c1::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkComponentBase {
  /// Readable binding for `get_image_node_by_id_03e8c34631`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_image_node_by_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<*mut crate::native::component::gui::AtkImageNode, crate::native::support::CallError> {
    unsafe { Self::get_image_node_by_id_03e8c34631::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkComponentBase {
  /// Readable binding for `get_node_by_id_1753cc98be`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_node_by_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<*mut crate::native::component::gui::AtkResNode, crate::native::support::CallError> {
    unsafe { Self::get_node_by_id_1753cc98be::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkComponentBase {
  /// Readable binding for `get_text_node_by_id_3cac3e8251`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_text_node_by_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<*mut crate::native::component::gui::AtkTextNode, crate::native::support::CallError> {
    unsafe { Self::get_text_node_by_id_3cac3e8251::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkComponentBase {
  /// Readable binding for `get_uld_asset_by_image_node_id_d107142701`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_uld_asset_by_image_node_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<*mut crate::native::component::gui::AtkUldAsset, crate::native::support::CallError> {
    unsafe { Self::get_uld_asset_by_image_node_id_d107142701::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkComponentBase {
  /// Readable binding for `initialize_02d105579b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn initialize<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::initialize_02d105579b::<P>(receiver, context) }
  }
}
