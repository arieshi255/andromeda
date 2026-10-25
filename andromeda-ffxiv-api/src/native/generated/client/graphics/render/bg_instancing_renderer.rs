// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.Graphics.Render.BGInstancingRenderer: missing-layout-oracle
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct BGInstancingRenderer;
pub struct BGInstancingRendererView<'a> {
  bytes: &'a [u8]
}
impl<'a> BGInstancingRendererView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field BaseRenderer at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.Graphics.Render.BGInstancingRenderer.Inheritance.InteropGenerator.g.cs
impl<'a> BGInstancingRendererView<'a> {
  pub fn base_renderer(&self) -> Option<crate::native::client::graphics::render::BaseRenderer> {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field PrepareJobList at source offset 98808; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Render/BGInstancingRenderer.cs
impl<'a> BGInstancingRendererView<'a> {
  pub fn prepare_job_list(&self) -> Option<crate::native::client::system::framework::JobListNoArg> {
    let bytes = self.bytes.get(98808..98808 + 152)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Wireframe at source offset 99640; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Render/BGInstancingRenderer.cs
impl<'a> BGInstancingRendererView<'a> {
  pub fn wireframe(&self) -> Option<u8> {
    let bytes = self.bytes.get(99640..99640 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
