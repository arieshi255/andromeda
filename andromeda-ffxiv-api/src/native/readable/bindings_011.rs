// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::game::InventoryContainer {
  /// Readable binding for `get_inventory_slot_097db35205`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_inventory_slot<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<*mut crate::native::client::game::InventoryItem, crate::native::support::CallError> {
    unsafe { Self::get_inventory_slot_097db35205::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::InventoryContainer {
  /// Readable binding for `get_size_dcccc5a3cd`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_size<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_size_dcccc5a3cd::<P>(receiver, context) }
  }
}
impl crate::native::client::game::InventoryItem {
  /// Readable binding for `clear_1f0bcd196b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn clear<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::clear_1f0bcd196b::<P>(receiver, context) }
  }
}
impl crate::native::client::game::InventoryItem {
  /// Readable binding for `copy_cfd1b20d1d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn copy<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::InventoryItem
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::copy_cfd1b20d1d::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::InventoryItem {
  /// Readable binding for `ctor_327715ec50`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::game::InventoryItem, crate::native::support::CallError> {
    unsafe { Self::ctor_327715ec50::<P>(receiver, context) }
  }
}
impl crate::native::client::game::InventoryItem {
  /// Readable binding for `dtor_419c87541e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<*mut crate::native::client::game::InventoryItem, crate::native::support::CallError> {
    unsafe { Self::dtor_419c87541e::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::InventoryItem {
  /// Readable binding for `equal_to_176d09132e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn equal_to<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::InventoryItem
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::equal_to_176d09132e::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::InventoryItem {
  /// Readable binding for `get_base_item_id_a5d97fffbc`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_base_item_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_base_item_id_a5d97fffbc::<P>(receiver, context) }
  }
}
impl crate::native::client::game::InventoryItem {
  /// Readable binding for `get_collectability_7b633b47ea`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_collectability<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u16, crate::native::support::CallError> {
    unsafe { Self::get_collectability_7b633b47ea::<P>(receiver, context) }
  }
}
impl crate::native::client::game::InventoryItem {
  /// Readable binding for `get_condition_percentage_cc66ab9759`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_condition_percentage<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_condition_percentage_cc66ab9759::<P>(receiver, context) }
  }
}
impl crate::native::client::game::InventoryItem {
  /// Readable binding for `get_condition_aba4361eb1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_condition<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u16, crate::native::support::CallError> {
    unsafe { Self::get_condition_aba4361eb1::<P>(receiver, context) }
  }
}
impl crate::native::client::game::InventoryItem {
  /// Readable binding for `get_crafter_content_id_271a2aa34a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_crafter_content_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u64, crate::native::support::CallError> {
    unsafe { Self::get_crafter_content_id_271a2aa34a::<P>(receiver, context) }
  }
}
impl crate::native::client::game::InventoryItem {
  /// Readable binding for `get_glamour_id_5936e88690`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_glamour_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_glamour_id_5936e88690::<P>(receiver, context) }
  }
}
impl crate::native::client::game::InventoryItem {
  /// Readable binding for `get_item_id_f905a6869a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_item_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_item_id_f905a6869a::<P>(receiver, context) }
  }
}
impl crate::native::client::game::InventoryItem {
  /// Readable binding for `get_linked_item_077d0f3134`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_linked_item<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::game::InventoryItem, crate::native::support::CallError> {
    unsafe { Self::get_linked_item_077d0f3134::<P>(receiver, context) }
  }
}
impl crate::native::client::game::InventoryItem {
  /// Readable binding for `get_materia_count_4752385cec`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_materia_count<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_materia_count_4752385cec::<P>(receiver, context) }
  }
}
impl crate::native::client::game::InventoryItem {
  /// Readable binding for `get_materia_grade_7828c236f9`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_materia_grade<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_materia_grade_7828c236f9::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::InventoryItem {
  /// Readable binding for `get_materia_id_f7ce292492`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_materia_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<u16, crate::native::support::CallError> {
    unsafe { Self::get_materia_id_f7ce292492::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::InventoryItem {
  /// Readable binding for `get_parameter_max_value_f1b346c4bd`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_parameter_max_value<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut core::ffi::c_void
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_parameter_max_value_f1b346c4bd::<P>(context, arg0, arg1) }
  }
}
impl crate::native::client::game::InventoryItem {
  /// Readable binding for `get_parameter_value_b8e4222f14`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_parameter_value<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::client::game::InventoryItem,
    arg2: u8,
    arg3: u8,
    arg4: u8,
    arg5: u8
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_parameter_value_b8e4222f14::<P>(context, arg0, arg1, arg2, arg3, arg4, arg5) }
  }
}
impl crate::native::client::game::InventoryItem {
  /// Readable binding for `get_quantity_d2f2a28272`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_quantity<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_quantity_d2f2a28272::<P>(receiver, context) }
  }
}
impl crate::native::client::game::InventoryItem {
  /// Readable binding for `get_slot_0e7ca221f8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_slot<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u16, crate::native::support::CallError> {
    unsafe { Self::get_slot_0e7ca221f8::<P>(receiver, context) }
  }
}
impl crate::native::client::game::InventoryItem {
  /// Readable binding for `get_spiritbond_or_collectability_34749be768`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_spiritbond_or_collectability<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u16, crate::native::support::CallError> {
    unsafe { Self::get_spiritbond_or_collectability_34749be768::<P>(receiver, context) }
  }
}
impl crate::native::client::game::InventoryItem {
  /// Readable binding for `get_stain_04a65832ff`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_stain<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_stain_04a65832ff::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::InventoryItem {
  /// Readable binding for `is_collectable_e00efb7658`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_collectable<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_collectable_e00efb7658::<P>(receiver, context) }
  }
}
impl crate::native::client::game::InventoryItem {
  /// Readable binding for `is_empty_71115de5e0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_empty<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_empty_71115de5e0::<P>(receiver, context) }
  }
}
impl crate::native::client::game::InventoryItem {
  /// Readable binding for `is_high_quality_9957548a4e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_high_quality<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_high_quality_9957548a4e::<P>(receiver, context) }
  }
}
impl crate::native::client::game::InventoryItem {
  /// Readable binding for `set_collectability_9d5e1ca717`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_collectability<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_collectability_9d5e1ca717::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::InventoryItem {
  /// Readable binding for `set_is_high_quality_85a89430ba`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_is_high_quality<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_is_high_quality_85a89430ba::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::InventoryItem {
  /// Readable binding for `set_item_id_55ec1c4f23`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_item_id_native<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_item_id_55ec1c4f23::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::InventoryItem {
  /// Readable binding for `set_quantity_97897b1fad`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_quantity_native<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_quantity_97897b1fad::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::InventoryItem {
  /// Readable binding for `set_slot_f5609e636a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_slot_native<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_slot_f5609e636a::<P>(receiver, context, arg0) }
  }
}
