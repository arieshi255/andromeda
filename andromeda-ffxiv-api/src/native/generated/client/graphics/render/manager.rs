// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.Graphics.Render.Manager: missing-layout-oracle
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct Manager;
pub struct ManagerView<'a> {
  bytes: &'a [u8]
}
impl<'a> ManagerView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field BGInstancingRenderer at source offset 69440; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Render/Manager.cs
// getter omitted: verified descriptor transport is unavailable; pending metadata is retained
// pending field CloudRenderer at source offset 222784; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Render/Manager.cs
impl<'a> ManagerView<'a> {
  pub fn cloud_renderer(&self) -> Option<crate::native::client::graphics::render::CloudRenderer> {
    let bytes = self.bytes.get(222784..222784 + 1152)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field DecalRenderer at source offset 188768; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Render/Manager.cs
impl<'a> ManagerView<'a> {
  pub fn decal_renderer(&self) -> Option<crate::native::client::graphics::render::DecalRenderer> {
    let bytes = self.bytes.get(188768..188768 + 560)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field DustRenderer at source offset 224416; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Render/Manager.cs
impl<'a> ManagerView<'a> {
  pub fn dust_renderer(&self) -> Option<crate::native::client::graphics::render::WeatherRenderer> {
    let bytes = self.bytes.get(224416..224416 + 240)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FigureRenderer at source offset 225080; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Render/Manager.cs
impl<'a> ManagerView<'a> {
  pub fn figure_renderer(&self) -> Option<crate::native::client::graphics::render::FigureRenderer> {
    let bytes = self.bytes.get(225080..225080 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Footprint at source offset 225512; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Render/Manager.cs
impl<'a> ManagerView<'a> {
  pub fn footprint(&self) -> Option<crate::native::client::graphics::render::Footprint> {
    let bytes = self.bytes.get(225512..225512 + 64)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field GrassRenderer at source offset 191312; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Render/Manager.cs
impl<'a> ManagerView<'a> {
  pub fn grass_renderer(&self) -> Option<crate::native::client::graphics::render::GrassRenderer> {
    let bytes = self.bytes.get(191312..191312 + 31264)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field InitializationFlags at source offset 230220; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Render/Manager.cs
impl<'a> ManagerView<'a> {
  pub fn initialization_flags(&self) -> Option<u32> {
    let bytes = self.bytes.get(230220..230220 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Is3DRenderingDisabled at source offset 230232; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Render/Manager.cs
impl<'a> ManagerView<'a> {
  pub fn is3d_rendering_disabled(&self) -> Option<u8> {
    let bytes = self.bytes.get(230232..230232 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LightShaftRenderer at source offset 191080; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Render/Manager.cs
impl<'a> ManagerView<'a> {
  pub fn light_shaft_renderer(&self) -> Option<crate::native::client::graphics::render::LightShaftRenderer> {
    let bytes = self.bytes.get(191080..191080 + 224)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ManagerJobSystem at source offset 34808; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Render/Manager.cs
impl<'a> ManagerView<'a> {
  pub fn manager_job_system(&self) -> Option<crate::native::client::graphics::JobSystem> {
    let bytes = self.bytes.get(34808..34808 + 192)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ModelRenderer at source offset 68344; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Render/Manager.cs
impl<'a> ManagerView<'a> {
  pub fn model_renderer(&self) -> Option<crate::native::client::graphics::render::ModelRenderer> {
    let bytes = self.bytes.get(68344..68344 + 1096)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field PostBoneDeformerBaseUpdater at source offset 35000; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Render/Manager.cs
impl<'a> ManagerView<'a> {
  pub fn post_bone_deformer_base_updater(
    &self
  ) -> Option<crate::native::client::graphics::render::PostBoneDeformerBaseUpdater> {
    let bytes = self.bytes.get(35000..35000 + 32848)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field RainRenderer at source offset 223936; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Render/Manager.cs
impl<'a> ManagerView<'a> {
  pub fn rain_renderer(&self) -> Option<crate::native::client::graphics::render::WeatherRenderer> {
    let bytes = self.bytes.get(223936..223936 + 240)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Raindrop at source offset 225576; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Render/Manager.cs
impl<'a> ManagerView<'a> {
  pub fn raindrop(&self) -> Option<crate::native::client::graphics::render::Raindrop> {
    let bytes = self.bytes.get(225576..225576 + 64)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ShaderManager at source offset 67848; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Render/Manager.cs
impl<'a> ManagerView<'a> {
  pub fn shader_manager(&self) -> Option<crate::native::client::graphics::render::ShaderManager> {
    let bytes = self.bytes.get(67848..67848 + 496)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ShadowMaskRenderer at source offset 224656; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Render/Manager.cs
impl<'a> ManagerView<'a> {
  pub fn shadow_mask_renderer(&self) -> Option<crate::native::client::graphics::render::ShadowMaskRenderer> {
    let bytes = self.bytes.get(224656..224656 + 424)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field StarRenderer at source offset 222576; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Render/Manager.cs
impl<'a> ManagerView<'a> {
  pub fn star_renderer(&self) -> Option<crate::native::client::graphics::render::StarRenderer> {
    let bytes = self.bytes.get(222576..222576 + 208)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TerrainRenderer at source offset 171328; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Render/Manager.cs
impl<'a> ManagerView<'a> {
  pub fn terrain_renderer(&self) -> Option<crate::native::client::graphics::render::TerrainRenderer> {
    let bytes = self.bytes.get(171328..171328 + 17440)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UnkWeatherRenderer at source offset 224176; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Render/Manager.cs
impl<'a> ManagerView<'a> {
  pub fn unk_weather_renderer(&self) -> Option<crate::native::client::graphics::render::WeatherRenderer> {
    let bytes = self.bytes.get(224176..224176 + 240)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field VerticalFogRenderer at source offset 190736; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Render/Manager.cs
impl<'a> ManagerView<'a> {
  pub fn vertical_fog_renderer(&self) -> Option<crate::native::client::graphics::render::VerticalFogRenderer> {
    let bytes = self.bytes.get(190736..190736 + 344)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field WaterRenderer at source offset 189328; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Render/Manager.cs
impl<'a> ManagerView<'a> {
  pub fn water_renderer(&self) -> Option<crate::native::client::graphics::render::WaterRenderer> {
    let bytes = self.bytes.get(189328..189328 + 1408)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _views at source offset 8; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Render/Manager.cs
impl<'a> ManagerView<'a> {
  pub fn _views(&self) -> Option<[crate::native::client::graphics::render::View; 87]> {
    let bytes = self.bytes.get(8..8 + 34800)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
