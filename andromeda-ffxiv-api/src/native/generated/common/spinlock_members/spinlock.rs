// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Common.Spinlock.Scope: missing-layout-oracle
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct Scope;
pub struct ScopeView<'a> {
  bytes: &'a [u8]
}
impl<'a> ScopeView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field _sentinel at source offset 0; provenance: FFXIVClientStructs/FFXIV/Common/Spinlock.cs
impl<'a> ScopeView<'a> {
  pub fn _sentinel(&self) -> Option<u32> {
    let bytes = self.bytes.get(0..0 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
