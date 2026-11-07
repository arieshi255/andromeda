// Generated from accepted wrapper signatures; do not edit.
impl crate::native::havok::common::base::system::io::i_stream::hkIstream {
  /// Readable binding for `ctor1_8c30c53586`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor1<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::havok::common::base::system::io::reader::hkStreamReader
  ) -> core::result::Result<
    *mut crate::native::havok::common::base::system::io::i_stream::hkIstream,
    crate::native::support::CallError
  > {
    unsafe { Self::ctor1_8c30c53586::<P>(receiver, context, arg0) }
  }
}
impl crate::native::havok::common::base::system::io::i_stream::hkIstream {
  /// Readable binding for `ctor3_7efd61190c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor3<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void,
    arg1: i32
  ) -> core::result::Result<
    *mut crate::native::havok::common::base::system::io::i_stream::hkIstream,
    crate::native::support::CallError
  > {
    unsafe { Self::ctor3_7efd61190c::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::havok::common::base::system::io::i_stream::hkIstream {
  /// Readable binding for `dtor_4e89475263`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::dtor_4e89475263::<P>(receiver, context) }
  }
}
impl crate::native::havok::common::base::system::io::i_stream::hkIstream {
  /// Readable binding for `is_ok_073633536e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_ok<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_ok_073633536e::<P>(receiver, context) }
  }
}
impl crate::native::havok::common::base::system::io::o_stream::hkOstream {
  /// Readable binding for `dtor_5886ac5ab0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::dtor_5886ac5ab0::<P>(receiver, context) }
  }
}
impl crate::native::havok::common::base::types::hkRefVariant {
  /// Readable binding for `get_class_98bb1d125c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_class<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::havok::common::base::reflection::hkClass,
    crate::native::support::CallError
  > {
    unsafe { Self::get_class_98bb1d125c::<P>(receiver, context) }
  }
}
impl crate::native::havok::common::base::types::hkRefVariant {
  /// Readable binding for `set_819395476e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void,
    arg1: *mut crate::native::havok::common::base::reflection::hkClass
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_819395476e::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::havok::common::serialize::util::hkBuiltinTypeRegistry {
  /// Readable binding for `get_class_name_registry_9500e2e8a9`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_class_name_registry<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::havok::common::base::reflection::registry::hkClassNameRegistry,
    crate::native::support::CallError
  > {
    unsafe { Self::get_class_name_registry_9500e2e8a9::<P>(receiver, context) }
  }
}
impl crate::native::havok::common::serialize::util::hkBuiltinTypeRegistry {
  /// Readable binding for `get_type_info_registry_02f1f0033d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_type_info_registry<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::havok::common::base::reflection::registry::hkTypeInfoRegistry,
    crate::native::support::CallError
  > {
    unsafe { Self::get_type_info_registry_02f1f0033d::<P>(receiver, context) }
  }
}
impl crate::native::havok::common::serialize::util::hkBuiltinTypeRegistry {
  /// Readable binding for `instance_adf29a3074`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_adf29a3074::<P>(context) }
  }
}
impl crate::native::havok::common::serialize::util::hkLoader {
  /// Readable binding for `load_de3e2c3330`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn load<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::havok::common::base::system::io::reader::hkStreamReader
  ) -> core::result::Result<
    *mut crate::native::havok::common::serialize::util::hkRootLevelContainer,
    crate::native::support::CallError
  > {
    unsafe { Self::load_de3e2c3330::<P>(receiver, context, arg0) }
  }
}
impl crate::native::havok::common::serialize::util::hkSerializeUtil {
  /// Readable binding for `load_19142839ae`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn load<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::havok::common::base::system::io::reader::hkStreamReader,
    arg1: *mut crate::native::havok::common::serialize::util::hk_serialize_util_members::ErrorDetails,
    arg2: *mut crate::native::havok::common::serialize::util::hk_serialize_util_members::LoadOptions
  ) -> core::result::Result<
    *mut crate::native::havok::common::serialize::resource::hkResource,
    crate::native::support::CallError
  > {
    unsafe { Self::load_19142839ae::<P>(context, arg0, arg1, arg2) }
  }
}
impl crate::native::havok::common::serialize::util::hkSerializeUtil {
  /// Readable binding for `load_from_buffer_d4b3fd93a1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn load_from_buffer<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void,
    arg1: i32,
    arg2: *mut crate::native::havok::common::serialize::util::hk_serialize_util_members::ErrorDetails,
    arg3: *mut crate::native::havok::common::serialize::util::hk_serialize_util_members::LoadOptions
  ) -> core::result::Result<
    *mut crate::native::havok::common::serialize::resource::hkResource,
    crate::native::support::CallError
  > {
    unsafe { Self::load_from_buffer_d4b3fd93a1::<P>(context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::sqex::c_dev::engine::sd::driver::SoundController {
  /// Readable binding for `set_is_non_positional_c7646d0d29`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_is_non_positional<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_is_non_positional_c7646d0d29::<P>(receiver, context, arg0) }
  }
}
impl crate::native::sqex::c_dev::engine::sd::driver::SoundController {
  /// Readable binding for `set_position_2a22fb2be8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_position<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::common::math::Vector4
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_position_2a22fb2be8::<P>(receiver, context, arg0) }
  }
}
