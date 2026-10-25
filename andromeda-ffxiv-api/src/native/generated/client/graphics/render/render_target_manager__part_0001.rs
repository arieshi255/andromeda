// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::graphics::render::render_target_manager_members::RenderTargetManagerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::graphics::render::render_target_manager_members::RenderTargetManagerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: _charaViewGBuffers"]
  pub const _CHARA_VIEW_G_BUFFERS_OFFSET: usize = 776;
  #[doc = "source-name: _charaViewGBuffers"]
  pub unsafe fn _chara_view_g_buffers(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture; 5] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_CHARA_VIEW_G_BUFFERS_OFFSET).cast())
  }
  #[doc = "source-name: _charaViewGBuffers"]
  pub unsafe fn set__chara_view_g_buffers(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture; 5]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_CHARA_VIEW_G_BUFFERS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: _charaViewSemitransparentGBuffers"]
  pub const _CHARA_VIEW_SEMITRANSPARENT_G_BUFFERS_OFFSET: usize = 888;
  #[doc = "source-name: _charaViewSemitransparentGBuffers"]
  pub unsafe fn _chara_view_semitransparent_g_buffers(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture; 5] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_CHARA_VIEW_SEMITRANSPARENT_G_BUFFERS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _charaViewSemitransparentGBuffers"]
  pub unsafe fn set__chara_view_semitransparent_g_buffers(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture; 5]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_CHARA_VIEW_SEMITRANSPARENT_G_BUFFERS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: _charaViewTextures"]
  pub const _CHARA_VIEW_TEXTURES_OFFSET: usize = 712;
  #[doc = "source-name: _charaViewTextures"]
  pub unsafe fn _chara_view_textures(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture; 8] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_CHARA_VIEW_TEXTURES_OFFSET).cast())
  }
  #[doc = "source-name: _charaViewTextures"]
  pub unsafe fn set__chara_view_textures(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture; 8]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_CHARA_VIEW_TEXTURES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: _gBuffers"]
  pub const _G_BUFFERS_OFFSET: usize = 32;
  #[doc = "source-name: _gBuffers"]
  pub unsafe fn _g_buffers(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture; 5] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_G_BUFFERS_OFFSET).cast())
  }
  #[doc = "source-name: _gBuffers"]
  pub unsafe fn set__g_buffers(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture; 5]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_G_BUFFERS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: _semitransparentGBuffers"]
  pub const _SEMITRANSPARENT_G_BUFFERS_OFFSET: usize = 152;
  #[doc = "source-name: _semitransparentGBuffers"]
  pub unsafe fn _semitransparent_g_buffers(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture; 5] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_SEMITRANSPARENT_G_BUFFERS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _semitransparentGBuffers"]
  pub unsafe fn set__semitransparent_g_buffers(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture; 5]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_SEMITRANSPARENT_G_BUFFERS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: _unk160"]
  pub const _UNK160_OFFSET: usize = 352;
  #[doc = "source-name: _unk160"]
  pub unsafe fn _unk160(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture; 4] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_UNK160_OFFSET).cast())
  }
  #[doc = "source-name: _unk160"]
  pub unsafe fn set__unk160(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture; 4]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_UNK160_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: _unk188"]
  pub const _UNK188_OFFSET: usize = 392;
  #[doc = "source-name: _unk188"]
  pub unsafe fn _unk188(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture; 20] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_UNK188_OFFSET).cast())
  }
  #[doc = "source-name: _unk188"]
  pub unsafe fn set__unk188(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture; 20]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_UNK188_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: _unk230"]
  pub const _UNK230_OFFSET: usize = 560;
  #[doc = "source-name: _unk230"]
  pub unsafe fn _unk230(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture; 4] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_UNK230_OFFSET).cast())
  }
  #[doc = "source-name: _unk230"]
  pub unsafe fn set__unk230(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture; 4]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_UNK230_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: _unk2A0"]
  pub const _UNK2A0_OFFSET: usize = 672;
  #[doc = "source-name: _unk2A0"]
  pub unsafe fn _unk2a0(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_UNK2A0_OFFSET).cast())
  }
  #[doc = "source-name: _unk2A0"]
  pub unsafe fn set__unk2a0(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture; 3]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_UNK2A0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: _unk2B8"]
  pub const _UNK2B8_OFFSET: usize = 696;
  #[doc = "source-name: _unk2B8"]
  pub unsafe fn _unk2b8(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture; 2] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_UNK2B8_OFFSET).cast())
  }
  #[doc = "source-name: _unk2B8"]
  pub unsafe fn set__unk2b8(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture; 2]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_UNK2B8_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: _unk3E8"]
  pub const _UNK3E8_OFFSET: usize = 1000;
  #[doc = "source-name: _unk3E8"]
  pub unsafe fn _unk3e8(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture; 2] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_UNK3E8_OFFSET).cast())
  }
  #[doc = "source-name: _unk3E8"]
  pub unsafe fn set__unk3e8(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture; 2]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_UNK3E8_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: _unk3F8"]
  pub const _UNK3F8_OFFSET: usize = 1016;
  #[doc = "source-name: _unk3F8"]
  pub unsafe fn _unk3f8(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture; 2] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_UNK3F8_OFFSET).cast())
  }
  #[doc = "source-name: _unk3F8"]
  pub unsafe fn set__unk3f8(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture; 2]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_UNK3F8_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: _unk408"]
  pub const _UNK408_OFFSET: usize = 1032;
  #[doc = "source-name: _unk408"]
  pub unsafe fn _unk408(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_UNK408_OFFSET).cast())
  }
  #[doc = "source-name: _unk408"]
  pub unsafe fn set__unk408(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture; 3]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_UNK408_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Notifier.Next"]
  pub const BASE_NOTIFIER_NEXT_OFFSET: usize = 8;
  #[doc = "source-name: Notifier.Next"]
  pub unsafe fn base_notifier_next_ptr(&self) -> *const *mut crate::native::client::graphics::kernel::Notifier {
    (self as *const Self as *const u8)
      .add(Self::BASE_NOTIFIER_NEXT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Notifier.NotifierBase"]
  pub const BASE_NOTIFIER_NOTIFIER_BASE_OFFSET: usize = 0;
  #[doc = "source-name: Notifier.NotifierBase"]
  pub unsafe fn base_notifier_notifier_base_ptr(&self) -> *const crate::native::client::graphics::kernel::NotifierBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_NOTIFIER_NOTIFIER_BASE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Notifier.Prev"]
  pub const BASE_NOTIFIER_PREV_OFFSET: usize = 16;
  #[doc = "source-name: Notifier.Prev"]
  pub unsafe fn base_notifier_prev_ptr(&self) -> *const *mut crate::native::client::graphics::kernel::Notifier {
    (self as *const Self as *const u8)
      .add(Self::BASE_NOTIFIER_PREV_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Notifier.VirtualTable"]
  pub const BASE_NOTIFIER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: Notifier.VirtualTable"]
  pub unsafe fn base_notifier_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::kernel::notifier_members::NotifierVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_NOTIFIER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::render::RenderTargetManager {
  /// source-name: GetCharaViewTexture
  /// Generated native callable for GetCharaViewTexture.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_chara_view_texture_2154bbbb47<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    client_object_index: u32
  ) -> Result<*mut crate::native::client::graphics::kernel::Texture, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2154bbbb478c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32
      )
        -> *mut crate::native::client::graphics::kernel::Texture =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, client_object_index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::render::RenderTargetManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_3406fd02f1<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_3406fd02f105>()?;
    __andromeda_prepared.revalidate(context)
  }
}