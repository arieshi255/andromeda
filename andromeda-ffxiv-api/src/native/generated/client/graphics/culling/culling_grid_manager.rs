// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.Graphics.Culling.CullingGridManager: missing-layout-oracle
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct CullingGridManager;
pub struct CullingGridManagerView<'a> {
  bytes: &'a [u8]
}
impl<'a> CullingGridManagerView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field CellCount at source offset 0; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Culling/CullingGridManager.cs
impl<'a> CullingGridManagerView<'a> {
  pub fn cell_count(&self) -> Option<u16> {
    let bytes = self.bytes.get(0..0 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Cells at source offset 8; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Culling/CullingGridManager.cs
impl<'a> CullingGridManagerView<'a> {
  pub fn cells(&self) -> Option<*mut core::ffi::c_void> {
    let bytes = self.bytes.get(8..8 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field GridJobs at source offset 3277072; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Culling/CullingGridManager.cs
impl<'a> CullingGridManagerView<'a> {
  pub fn grid_jobs(&self) -> Option<crate::native::client::graphics::JobSystem> {
    let bytes = self.bytes.get(3277072..3277072 + 192)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LevelCount at source offset 40; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Culling/CullingGridManager.cs
impl<'a> CullingGridManagerView<'a> {
  pub fn level_count(&self) -> Option<u8> {
    let bytes = self.bytes.get(40..40 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Lock at source offset 144; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Culling/CullingGridManager.cs
impl<'a> CullingGridManagerView<'a> {
  pub fn lock(&self) -> Option<*mut u8> {
    let bytes = self.bytes.get(144..144 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
