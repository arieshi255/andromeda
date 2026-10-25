// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.ThreadLocals: missing-layout-oracle
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct ThreadLocals;
pub struct ThreadLocalsView<'a> {
  bytes: &'a [u8]
}
impl<'a> ThreadLocalsView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field GraphicsKernelContext at source offset 568; provenance: FFXIVClientStructs/Interop/ThreadLocals.cs
impl<'a> ThreadLocalsView<'a> {
  pub fn graphics_kernel_context(&self) -> Option<*mut crate::native::client::graphics::kernel::Context> {
    let bytes = self.bytes.get(568..568 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field IsInitialized at source offset 132036; provenance: FFXIVClientStructs/Interop/ThreadLocals.cs
impl<'a> ThreadLocalsView<'a> {
  pub fn is_initialized(&self) -> Option<u8> {
    let bytes = self.bytes.get(132036..132036 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
