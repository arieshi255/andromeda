// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::game::InventoryItem {
  /// Readable binding for `set_spiritbond_or_collectability_99162680d1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_spiritbond_or_collectability_native<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_spiritbond_or_collectability_99162680d1::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::InventoryManager {
  /// Readable binding for `can_equip_8628b84d0c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn can_equip<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u8,
    arg2: u8,
    arg3: u16,
    arg4: u8,
    arg5: u8,
    arg6: u8,
    arg7: *mut core::ffi::c_void
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::can_equip_8628b84d0c::<P>(context, arg0, arg1, arg2, arg3, arg4, arg5, arg6, arg7) }
  }
}
impl crate::native::client::game::InventoryManager {
  /// Readable binding for `get_allied_seals_75a2f2769b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_allied_seals<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_allied_seals_75a2f2769b::<P>(receiver, context) }
  }
}
impl crate::native::client::game::InventoryManager {
  /// Readable binding for `get_company_seals_3e7e926d04`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_company_seals<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_company_seals_3e7e926d04::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::InventoryManager {
  /// Readable binding for `get_empty_slots_in_bag_c684fef680`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_empty_slots_in_bag<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_empty_slots_in_bag_c684fef680::<P>(receiver, context) }
  }
}
impl crate::native::client::game::InventoryManager {
  /// Readable binding for `get_equipped_item_id_for_slot_a49e84d8b5`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_equipped_item_id_for_slot<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_equipped_item_id_for_slot_a49e84d8b5::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::InventoryManager {
  /// Readable binding for `get_free_company_gil_a5afcdb38a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_free_company_gil<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_free_company_gil_a5afcdb38a::<P>(receiver, context) }
  }
}
impl crate::native::client::game::InventoryManager {
  /// Readable binding for `get_gil_d7bb7bb682`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_gil<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_gil_d7bb7bb682::<P>(receiver, context) }
  }
}
impl crate::native::client::game::InventoryManager {
  /// Readable binding for `get_gold_saucer_coin_03ab3711f5`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_gold_saucer_coin<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_gold_saucer_coin_03ab3711f5::<P>(receiver, context) }
  }
}
impl crate::native::client::game::InventoryManager {
  /// Readable binding for `get_inventory_item_count_2ca0c5a57c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_inventory_item_count<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u8,
    arg2: u8,
    arg3: u8,
    arg4: i16
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_inventory_item_count_2ca0c5a57c::<P>(receiver, context, arg0, arg1, arg2, arg3, arg4) }
  }
}
impl crate::native::client::game::InventoryManager {
  /// Readable binding for `get_limited_tomestone_count_be20416ec6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_limited_tomestone_count<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_limited_tomestone_count_be20416ec6::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::InventoryManager {
  /// Readable binding for `get_limited_tomestone_weekly_limit_4673c60ffc`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_limited_tomestone_weekly_limit<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_limited_tomestone_weekly_limit_4673c60ffc::<P>(context) }
  }
}
impl crate::native::client::game::InventoryManager {
  /// Readable binding for `get_max_company_seals_737b8e7b6e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_max_company_seals<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_max_company_seals_737b8e7b6e::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::InventoryManager {
  /// Readable binding for `get_permitted_gearset_count_094b06839e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_permitted_gearset_count<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_permitted_gearset_count_094b06839e::<P>(receiver, context) }
  }
}
impl crate::native::client::game::InventoryManager {
  /// Readable binding for `get_retainer_gil_dbec970e63`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_retainer_gil<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_retainer_gil_dbec970e63::<P>(receiver, context) }
  }
}
impl crate::native::client::game::InventoryManager {
  /// Readable binding for `get_retainer_market_price_ede9b1459f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_retainer_market_price<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i16
  ) -> core::result::Result<u64, crate::native::support::CallError> {
    unsafe { Self::get_retainer_market_price_ede9b1459f::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::InventoryManager {
  /// Readable binding for `get_special_item_id_ab334a3ce6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_special_item_id<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_special_item_id_ab334a3ce6::<P>(context, arg0) }
  }
}
impl crate::native::client::game::InventoryManager {
  /// Readable binding for `get_tomestone_count_b4e9bcf1a8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_tomestone_count<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_tomestone_count_b4e9bcf1a8::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::InventoryManager {
  /// Readable binding for `get_wolf_marks_7e37b43cd9`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_wolf_marks<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_wolf_marks_7e37b43cd9::<P>(receiver, context) }
  }
}
impl crate::native::client::game::InventoryManager {
  /// Readable binding for `instance_07d8381eed`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_07d8381eed::<P>(context) }
  }
}
impl crate::native::client::game::InventoryManager {
  /// Readable binding for `refuse_trade_d2b747cb5f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn refuse_trade<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::refuse_trade_d2b747cb5f::<P>(receiver, context) }
  }
}
impl crate::native::client::game::InventoryManager {
  /// Readable binding for `send_trade_request_41bba69779`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn send_trade_request<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::send_trade_request_41bba69779::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::InventoryManager {
  /// Readable binding for `set_retainer_market_price_a7f84442b7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_retainer_market_price<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i16,
    arg1: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_retainer_market_price_a7f84442b7::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::InventoryManager {
  /// Readable binding for `set_trade_gil_amount_055fca2f65`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_trade_gil_amount<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_trade_gil_amount_055fca2f65::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::JobGaugeManager {
  /// Readable binding for `instance_0932a31e2d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_0932a31e2d::<P>(context) }
  }
}
impl crate::native::client::game::mji::MJIFarmState {
  /// Readable binding for `collect_all_3a8e0dffed`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn collect_all<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::collect_all_3a8e0dffed::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::mji::MJIFarmState {
  /// Readable binding for `collect_single_98e492b733`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn collect_single<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::collect_single_98e492b733::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::mji::MJIFarmState {
  /// Readable binding for `collect_single_and_dismiss_9c6d89d263`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn collect_single_and_dismiss<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::collect_single_and_dismiss_9c6d89d263::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::mji::MJIFarmState {
  /// Readable binding for `dismiss_9d963ad82c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dismiss<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::dismiss_9d963ad82c::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::mji::MJIFarmState {
  /// Readable binding for `entrust_644366f578`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn entrust<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::entrust_644366f578::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::mji::MJIFarmState {
  /// Readable binding for `update_expected_total_yield_c6b81d169c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_expected_total_yield<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_expected_total_yield_c6b81d169c::<P>(receiver, context) }
  }
}
impl crate::native::client::game::mji::MJIGranariesState {
  /// Readable binding for `collect_resources_9fd1402a36`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn collect_resources<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::collect_resources_9fd1402a36::<P>(receiver, context, arg0) }
  }
}
