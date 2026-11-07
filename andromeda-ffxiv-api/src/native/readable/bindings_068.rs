// Generated from accepted wrapper signatures; do not edit.
impl crate::native::common::component::excel::ExcelSheetWaiter {
  /// Readable binding for `enqueue_row_lookup_af4e5bf1a2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn enqueue_row_lookup<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::enqueue_row_lookup_af4e5bf1a2::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::common::component::excel::ExcelSheetWaiter {
  /// Readable binding for `prepare_f8044f547e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn prepare<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::prepare_f8044f547e::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::common::component::excel::ExcelSheetWaiter {
  /// Readable binding for `reset_99ffd796ce`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn reset<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::reset_99ffd796ce::<P>(receiver, context) }
  }
}
impl crate::native::common::component::excel::ExcelSheetWaiter {
  /// Readable binding for `set_row_descriptor_ffed31ec58`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_row_descriptor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::component::excel::ExcelRowDescriptor
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_row_descriptor_ffed31ec58::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::common::component::excel::ExcelSheetWaiter {
  /// Readable binding for `set_sheet_index_fab37a9ee3`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_sheet_index<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i64
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_sheet_index_fab37a9ee3::<P>(receiver, context, arg0) }
  }
}
impl crate::native::common::component::excel::LinkList_ee793e6c {
  /// Readable binding for `dtor_1b10b7acc8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<
    *mut crate::native::common::component::excel::LinkList_ee793e6c,
    crate::native::support::CallError
  > {
    unsafe { Self::dtor_1b10b7acc8::<P>(receiver, context, arg0) }
  }
}
impl crate::native::common::configuration::ConfigBase {
  /// Readable binding for `get_config_option_44857b4841`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_config_option<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<*mut crate::native::common::configuration::ConfigEntry, crate::native::support::CallError>
  {
    unsafe { Self::get_config_option_44857b4841::<P>(receiver, context, arg0) }
  }
}
impl crate::native::common::lua::LuaThread {
  /// Readable binding for `resume_with_bool_b4c77b009b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn resume_with_bool<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::resume_with_bool_b4c77b009b::<P>(receiver, context, arg0) }
  }
}
impl crate::native::common::math::QuantizedTransform {
  /// Readable binding for `dequantize_57864fc409`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dequantize<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::common::math::QuantizedTransform,
    arg1: *mut crate::native::client::graphics::Transform
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::dequantize_57864fc409::<P>(context, arg0, arg1) }
  }
}
impl crate::native::common::math::QuantizedTransform {
  /// Readable binding for `dequantize_rotation_de5b79a434`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dequantize_rotation<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::common::math::QuantizedTransform,
    arg1: *mut crate::native::common::math::Quaternion
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::dequantize_rotation_de5b79a434::<P>(context, arg0, arg1) }
  }
}
impl crate::native::common::math::QuantizedTransform {
  /// Readable binding for `quantize_e48306f44b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn quantize<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::common::math::QuantizedTransform,
    arg1: *mut crate::native::client::graphics::Transform
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::quantize_e48306f44b::<P>(context, arg0, arg1) }
  }
}
impl crate::native::common::math::QuantizedValue {
  /// Readable binding for `dequantize_angle_value_3858029aa8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dequantize_angle_value<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<f32, crate::native::support::CallError> {
    unsafe { Self::dequantize_angle_value_3858029aa8::<P>(context, arg0) }
  }
}
impl crate::native::common::math::QuantizedValue {
  /// Readable binding for `dequantize_position_value_2a0b44376c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dequantize_position_value<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<f32, crate::native::support::CallError> {
    unsafe { Self::dequantize_position_value_2a0b44376c::<P>(context, arg0) }
  }
}
impl crate::native::component::completion::CategoryData {
  /// Readable binding for `ctor_d9834c4d74`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8,
    arg1: u8
  ) -> core::result::Result<*mut crate::native::component::completion::CategoryData, crate::native::support::CallError>
  {
    unsafe { Self::ctor_d9834c4d74::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::completion::CategoryData {
  /// Readable binding for `sort_entries_77c598e1b3`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn sort_entries<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::sort_entries_77c598e1b3::<P>(receiver, context) }
  }
}
impl crate::native::component::completion::CompletionModule {
  /// Readable binding for `clear_completion_data_bdec7bea75`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn clear_completion_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::clear_completion_data_bdec7bea75::<P>(receiver, context) }
  }
}
impl crate::native::component::completion::CompletionModule {
  /// Readable binding for `get_selection_0c0e4b6158`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_selection<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::completion::category_data_members::CompletionDataStruct,
    arg1: i32,
    arg2: *mut crate::native::client::system::string::Utf8String,
    arg3: *mut crate::native::client::system::string::Utf8String
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_selection_0c0e4b6158::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::component::completion::CompletionModule {
  /// Readable binding for `update_0f48881e07`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::string::Utf8String,
    arg1: *mut crate::native::client::system::string::Utf8String,
    arg2: *mut crate::native::client::system::string::Utf8String,
    arg3: isize
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_0f48881e07::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::component::excel::ExcelModuleInterface {
  /// Readable binding for `get_language_27614a49eb`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_language<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::component::excel::excel_module_interface_members::ExcelLanguage,
    crate::native::support::CallError
  > {
    unsafe { Self::get_language_27614a49eb::<P>(receiver, context) }
  }
}
impl crate::native::component::excel::ExcelPage {
  /// Readable binding for `contains_row_id_f97fcfced0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn contains_row_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::excel::ExcelRowDescriptor
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::contains_row_id_f97fcfced0::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::excel::ExcelRow {
  /// Readable binding for `get_column_ptr_21ab737ee2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_column_ptr<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<*mut core::ffi::c_void, crate::native::support::CallError> {
    unsafe { Self::get_column_ptr_21ab737ee2::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::excel::ExcelRow {
  /// Readable binding for `is_column_rsv_fc1d06deb6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_column_rsv<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_column_rsv_fc1d06deb6::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::excel::ExcelRow {
  /// Readable binding for `resolve_string_column_indirection_ad5bb4bec9`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn resolve_string_column_indirection<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void
  ) -> core::result::Result<*mut core::ffi::c_void, crate::native::support::CallError> {
    unsafe { Self::resolve_string_column_indirection_ad5bb4bec9::<P>(context, arg0) }
  }
}
impl crate::native::component::excel::ExcelRowDescriptor {
  /// Readable binding for `assign_individual_f9ae726c70`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn assign_individual<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: *mut i16,
    arg2: i16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::assign_individual_f9ae726c70::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::component::excel::IExcelPageRowResolver {
  /// Readable binding for `clear_af45a24ab3`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn clear<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::clear_af45a24ab3::<P>(receiver, context) }
  }
}
impl crate::native::component::excel::IExcelPageRowResolver {
  /// Readable binding for `dtor_8d85d02b44`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<
    *mut crate::native::component::excel::IExcelPageRowResolver,
    crate::native::support::CallError
  > {
    unsafe { Self::dtor_8d85d02b44::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::excel::IExcelPageRowResolver {
  /// Readable binding for `get_allocated_row_count_56f349dcc3`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_allocated_row_count<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_allocated_row_count_56f349dcc3::<P>(receiver, context) }
  }
}
impl crate::native::component::excel::IExcelPageRowResolver {
  /// Readable binding for `get_row_by_descriptor_af4cc9908f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_row_by_descriptor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::excel::ExcelRowDescriptor
  ) -> core::result::Result<*mut crate::native::component::excel::IExcelRowWrapper, crate::native::support::CallError>
  {
    unsafe { Self::get_row_by_descriptor_af4cc9908f::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::excel::IExcelPageRowResolver {
  /// Readable binding for `get_row_by_index_3e9620c3de`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_row_by_index<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::component::excel::ExcelRowDescriptor
  ) -> core::result::Result<*mut crate::native::component::excel::IExcelRowWrapper, crate::native::support::CallError>
  {
    unsafe { Self::get_row_by_index_3e9620c3de::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::excel::IExcelPageRowResolver {
  /// Readable binding for `set_desired_capacity_ebc17fc560`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_desired_capacity<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_desired_capacity_ebc17fc560::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::excel::IExcelPageRowResolver {
  /// Readable binding for `store_row_7a638ad36b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn store_row<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::excel::ExcelRowDescriptor,
    arg1: *mut crate::native::component::excel::ExcelRow
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::store_row_7a638ad36b::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::excel::IExcelRowWrapper {
  /// Readable binding for `dec_ref_730bd41b3c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dec_ref<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::dec_ref_730bd41b3c::<P>(receiver, context) }
  }
}
