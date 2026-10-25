// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct Release {
  pub __storage: [u8; 88]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Release {
  #[doc = "source-name: ContextCount"]
  pub const CONTEXT_COUNT_OFFSET: usize = 24;
  #[doc = "source-name: ContextCount"]
  pub unsafe fn context_count(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTEXT_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: ContextCount"]
  pub unsafe fn set_context_count(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTEXT_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Release {
  #[doc = "source-name: NextContext"]
  pub const NEXT_CONTEXT_OFFSET: usize = 28;
  #[doc = "source-name: NextContext"]
  pub unsafe fn next_context(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NEXT_CONTEXT_OFFSET).cast())
  }
  #[doc = "source-name: NextContext"]
  pub unsafe fn set_next_context(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NEXT_CONTEXT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Release {
  #[doc = "source-name: _servers"]
  pub const _SERVERS_OFFSET: usize = 8;
  #[doc = "source-name: _servers"]
  pub unsafe fn _servers(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_primitive_server; 2] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_SERVERS_OFFSET).cast())
  }
  #[doc = "source-name: _servers"]
  pub unsafe fn set__servers(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_primitive_server; 2]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_SERVERS_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::primitive::Release {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_d2d11561fa<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_d2d11561fa3a>()?;
    __andromeda_prepared.revalidate(context)
  }
}