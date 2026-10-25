// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.QuadtreeNode.Enumerator: missing-layout-oracle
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
// pending field _current at source offset 16; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Quadtree.cs
impl<'a> EnumeratorView<'a> {
  pub fn _current(&self) -> Option<*mut crate::native::common::component::bg_collision::Collider> {
    let bytes = self.bytes.get(16..16 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _head at source offset 0; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Quadtree.cs
impl<'a> EnumeratorView<'a> {
  pub fn _head(&self) -> Option<*mut crate::native::common::component::bg_collision::QuadtreeNode> {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _next at source offset 8; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Quadtree.cs
impl<'a> EnumeratorView<'a> {
  pub fn _next(&self) -> Option<*mut crate::native::common::component::bg_collision::Collider> {
    let bytes = self.bytes.get(8..8 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
