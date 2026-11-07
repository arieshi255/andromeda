// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::system::memory::IMemoryModule {
  /// Readable binding for `free_f643ed3d86`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn free<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::free_f643ed3d86::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::memory::IMemorySpace {
  /// Readable binding for `aligned_free_ff9ad04a35`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn aligned_free<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::aligned_free_ff9ad04a35::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::memory::IMemorySpace {
  /// Readable binding for `aligned_malloc_89d22f02ac`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn aligned_malloc<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u64,
    arg1: u64
  ) -> core::result::Result<*mut core::ffi::c_void, crate::native::support::CallError> {
    unsafe { Self::aligned_malloc_89d22f02ac::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::system::memory::IMemorySpace {
  /// Readable binding for `aligned_realloc_99f97fb6db`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn aligned_realloc<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void,
    arg1: u64,
    arg2: u64
  ) -> core::result::Result<*mut core::ffi::c_void, crate::native::support::CallError> {
    unsafe { Self::aligned_realloc_99f97fb6db::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::system::memory::IMemorySpace {
  /// Readable binding for `create_memory_spaces_ef75aef6ff`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn create_memory_spaces<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::create_memory_spaces_ef75aef6ff::<P>(context) }
  }
}
impl crate::native::client::system::memory::IMemorySpace {
  /// Readable binding for `dtor_9e002d0255`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<*mut crate::native::client::system::memory::IMemorySpace, crate::native::support::CallError>
  {
    unsafe { Self::dtor_9e002d0255::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::memory::IMemorySpace {
  /// Readable binding for `free_1d6e585797`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn free<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void,
    arg1: u64
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::free_1d6e585797::<P>(context, arg0, arg1) }
  }
}
impl crate::native::client::system::memory::IMemorySpace {
  /// Readable binding for `get_animation_space_db8fa73649`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_animation_space<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::system::memory::IMemorySpace, crate::native::support::CallError>
  {
    unsafe { Self::get_animation_space_db8fa73649::<P>(context) }
  }
}
impl crate::native::client::system::memory::IMemorySpace {
  /// Readable binding for `get_apricot_space_52727d9a57`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_apricot_space<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::system::memory::IMemorySpace, crate::native::support::CallError>
  {
    unsafe { Self::get_apricot_space_52727d9a57::<P>(context) }
  }
}
impl crate::native::client::system::memory::IMemorySpace {
  /// Readable binding for `get_default_space_27a9420692`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_default_space<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::system::memory::IMemorySpace, crate::native::support::CallError>
  {
    unsafe { Self::get_default_space_27a9420692::<P>(context) }
  }
}
impl crate::native::client::system::memory::IMemorySpace {
  /// Readable binding for `get_memory_module_8bf38f8b9e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_memory_module<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::system::memory::IMemoryModule, crate::native::support::CallError>
  {
    unsafe { Self::get_memory_module_8bf38f8b9e::<P>(receiver, context) }
  }
}
impl crate::native::client::system::memory::IMemorySpace {
  /// Readable binding for `get_sound_space_a7521fec2a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_sound_space<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::system::memory::IMemorySpace, crate::native::support::CallError>
  {
    unsafe { Self::get_sound_space_a7521fec2a::<P>(context) }
  }
}
impl crate::native::client::system::memory::IMemorySpace {
  /// Readable binding for `get_ui_space_593cab33c8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_ui_space<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::system::memory::IMemorySpace, crate::native::support::CallError>
  {
    unsafe { Self::get_ui_space_593cab33c8::<P>(context) }
  }
}
impl crate::native::client::system::memory::IMemorySpace {
  /// Readable binding for `malloc_0ab9926822`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn malloc<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u64,
    arg1: u64
  ) -> core::result::Result<*mut core::ffi::c_void, crate::native::support::CallError> {
    unsafe { Self::malloc_0ab9926822::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::system::memory::IMemorySpace {
  /// Readable binding for `memset_f7b260cba3`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn memset<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void,
    arg1: i32,
    arg2: u64
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::memset_f7b260cba3::<P>(context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::system::memory::IMemorySpace {
  /// Readable binding for `static_aligned_free_98cc25876c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn static_aligned_free<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::static_aligned_free_98cc25876c::<P>(context, arg0) }
  }
}
impl crate::native::client::system::memory::IMemorySpace {
  /// Readable binding for `static_aligned_malloc_254bef7426`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn static_aligned_malloc<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u64,
    arg1: u64
  ) -> core::result::Result<*mut core::ffi::c_void, crate::native::support::CallError> {
    unsafe { Self::static_aligned_malloc_254bef7426::<P>(context, arg0, arg1) }
  }
}
impl crate::native::client::system::memory::MemoryPool {
  /// Readable binding for `alloc_c661730bf1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn alloc<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u64
  ) -> core::result::Result<*mut core::ffi::c_void, crate::native::support::CallError> {
    unsafe { Self::alloc_c661730bf1::<P>(context, arg0) }
  }
}
impl crate::native::client::system::memory::MemoryPool {
  /// Readable binding for `free_fe398ef45f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn free<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::free_fe398ef45f::<P>(context, arg0) }
  }
}
impl crate::native::client::system::photo::ScreenShot {
  /// Readable binding for `instance_15939208c7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_15939208c7::<P>(context) }
  }
}
impl crate::native::client::system::photo::ScreenShot {
  /// Readable binding for `schedule_screen_shot_c3bee097f1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn schedule_screen_shot<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: Option<unsafe extern "win64" fn(*mut core::ffi::c_void, i32) -> ()>,
    arg1: *mut core::ffi::c_void
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::schedule_screen_shot_c3bee097f1::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::system::resource::handle::MaterialResourceHandle {
  /// Readable binding for `load_shpk_files_557bd8174c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn load_shpk_files<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::load_shpk_files_557bd8174c::<P>(receiver, context) }
  }
}
impl crate::native::client::system::resource::handle::MaterialResourceHandle {
  /// Readable binding for `load_tex_files_5f8ffdb50d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn load_tex_files<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::load_tex_files_5f8ffdb50d::<P>(receiver, context) }
  }
}
impl crate::native::client::system::resource::handle::MaterialResourceHandle {
  /// Readable binding for `prepare_color_table_879792757a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn prepare_color_table<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8,
    arg1: u8
  ) -> core::result::Result<*mut crate::native::client::graphics::kernel::Texture, crate::native::support::CallError>
  {
    unsafe { Self::prepare_color_table_879792757a::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::system::resource::handle::MaterialResourceHandle {
  /// Readable binding for `read_staining_template_48df02a5ca`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn read_staining_template<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut u16,
    arg1: u8,
    arg2: *mut crate::native::interop::framework::Half,
    arg3: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::read_staining_template_48df02a5ca::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::client::system::resource::handle::ModelResourceHandle {
  /// Readable binding for `load_materials_d4fa9b9192`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn load_materials<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::load_materials_d4fa9b9192::<P>(receiver, context) }
  }
}
impl crate::native::client::system::resource::handle::ResourceHandle {
  /// Readable binding for `close_726e1691fc`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn close<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::close_726e1691fc::<P>(receiver, context) }
  }
}
impl crate::native::client::system::resource::handle::ResourceHandle {
  /// Readable binding for `dec_ref_091e36c86e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dec_ref<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::dec_ref_091e36c86e::<P>(receiver, context) }
  }
}
impl crate::native::client::system::resource::handle::ResourceHandle {
  /// Readable binding for `finish_load_36ddfb6c13`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn finish_load<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::file::FileDescriptor,
    arg1: u8,
    arg2: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::finish_load_36ddfb6c13::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::system::resource::handle::ResourceHandle {
  /// Readable binding for `get_blob_alignment_b21f9ab4b2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_blob_alignment<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u64, crate::native::support::CallError> {
    unsafe { Self::get_blob_alignment_b21f9ab4b2::<P>(receiver, context) }
  }
}
impl crate::native::client::system::resource::handle::ResourceHandle {
  /// Readable binding for `get_data_2cc1b2bb26`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut u8, crate::native::support::CallError> {
    unsafe { Self::get_data_2cc1b2bb26::<P>(receiver, context) }
  }
}
impl crate::native::client::system::resource::handle::ResourceHandle {
  /// Readable binding for `get_handle_size_a0a1d17527`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_handle_size<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u64, crate::native::support::CallError> {
    unsafe { Self::get_handle_size_a0a1d17527::<P>(receiver, context) }
  }
}
