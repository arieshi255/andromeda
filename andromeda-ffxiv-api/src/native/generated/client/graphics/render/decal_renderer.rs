// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DecalRenderer {
    #[doc = "source-name: BaseRenderer"]
    pub base_renderer: crate::native::client::graphics::render::BaseRenderer,
    pub __pad_0: [u8; 320],
    #[doc = "source-name: DecalJobs"]
    pub decal_jobs: crate::native::client::graphics::JobSystem,
    #[doc = "source-name: Decals"]
    pub decals: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_render_decal,
    pub __tail: [u8; 16],
}
