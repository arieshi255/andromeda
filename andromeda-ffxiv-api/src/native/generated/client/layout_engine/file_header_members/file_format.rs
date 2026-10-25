// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.LayoutEngine.FileHeader.Enumerator: missing-layout-oracle
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct Enumerator;
pub struct EnumeratorView<'a> {
  bytes: &'a [u8]
}
impl<'a> EnumeratorView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field _current at source offset 16; provenance: FFXIVClientStructs/FFXIV/Client/LayoutEngine/FileFormat.cs
impl<'a> EnumeratorView<'a> {
  pub fn _current(&self) -> Option<*mut crate::native::client::layout_engine::FileSectionHeader> {
    let bytes = self.bytes.get(16..16 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _header at source offset 0; provenance: FFXIVClientStructs/FFXIV/Client/LayoutEngine/FileFormat.cs
impl<'a> EnumeratorView<'a> {
  pub fn _header(&self) -> Option<*mut crate::native::client::layout_engine::FileHeader> {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _next at source offset 8; provenance: FFXIVClientStructs/FFXIV/Client/LayoutEngine/FileFormat.cs
impl<'a> EnumeratorView<'a> {
  pub fn _next(&self) -> Option<*mut crate::native::client::layout_engine::FileSectionHeader> {
    let bytes = self.bytes.get(8..8 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _nextIndex at source offset 24; provenance: FFXIVClientStructs/FFXIV/Client/LayoutEngine/FileFormat.cs
impl<'a> EnumeratorView<'a> {
  pub fn _next_index(&self) -> Option<i32> {
    let bytes = self.bytes.get(24..24 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
