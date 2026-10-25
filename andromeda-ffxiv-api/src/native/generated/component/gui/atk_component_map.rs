// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkComponentMap {
  pub __storage: [u8; 1056]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: AtkComponentBase"]
  pub const ATK_COMPONENT_BASE_OFFSET: usize = 0;
  #[doc = "source-name: AtkComponentBase"]
  pub unsafe fn atk_component_base(&self) -> crate::native::component::gui::AtkComponentBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_COMPONENT_BASE_OFFSET).cast())
  }
  #[doc = "source-name: AtkComponentBase"]
  pub unsafe fn set_atk_component_base(&mut self, value: crate::native::component::gui::AtkComponentBase) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_COMPONENT_BASE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: BaseMapImage"]
  pub const BASE_MAP_IMAGE_OFFSET: usize = 200;
  #[doc = "source-name: BaseMapImage"]
  pub unsafe fn base_map_image(&self) -> *mut crate::native::component::gui::AtkImageNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BASE_MAP_IMAGE_OFFSET).cast())
  }
  #[doc = "source-name: BaseMapImage"]
  pub unsafe fn set_base_map_image(&mut self, value: *mut crate::native::component::gui::AtkImageNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BASE_MAP_IMAGE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: DiscoveryPartsImage"]
  pub const DISCOVERY_PARTS_IMAGE_OFFSET: usize = 208;
  #[doc = "source-name: DiscoveryPartsImage"]
  pub unsafe fn discovery_parts_image(&self) -> *mut crate::native::component::gui::AtkImageNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DISCOVERY_PARTS_IMAGE_OFFSET).cast())
  }
  #[doc = "source-name: DiscoveryPartsImage"]
  pub unsafe fn set_discovery_parts_image(&mut self, value: *mut crate::native::component::gui::AtkImageNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DISCOVERY_PARTS_IMAGE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: DiscoveryPartsTexture"]
  pub const DISCOVERY_PARTS_TEXTURE_OFFSET: usize = 784;
  #[doc = "source-name: DiscoveryPartsTexture"]
  pub unsafe fn discovery_parts_texture(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DISCOVERY_PARTS_TEXTURE_OFFSET).cast())
  }
  #[doc = "source-name: DiscoveryPartsTexture"]
  pub unsafe fn set_discovery_parts_texture(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DISCOVERY_PARTS_TEXTURE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: DiscoveryRenderTexture"]
  pub const DISCOVERY_RENDER_TEXTURE_OFFSET: usize = 616;
  #[doc = "source-name: DiscoveryRenderTexture"]
  pub unsafe fn discovery_render_texture(&self) -> crate::native::component::gui::AtkRenderTexture {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::DISCOVERY_RENDER_TEXTURE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: DiscoveryRenderTexture"]
  pub unsafe fn set_discovery_render_texture(&mut self, value: crate::native::component::gui::AtkRenderTexture) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DISCOVERY_RENDER_TEXTURE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: Grid"]
  pub const GRID_OFFSET: usize = 1000;
  #[doc = "source-name: Grid"]
  pub unsafe fn grid(&self) -> crate::native::component::gui::AtkGrid {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GRID_OFFSET).cast())
  }
  #[doc = "source-name: Grid"]
  pub unsafe fn set_grid(&mut self, value: crate::native::component::gui::AtkGrid) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::GRID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: MapFrameImage"]
  pub const MAP_FRAME_IMAGE_OFFSET: usize = 192;
  #[doc = "source-name: MapFrameImage"]
  pub unsafe fn map_frame_image(&self) -> *mut crate::native::component::gui::AtkImageNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAP_FRAME_IMAGE_OFFSET).cast())
  }
  #[doc = "source-name: MapFrameImage"]
  pub unsafe fn set_map_frame_image(&mut self, value: *mut crate::native::component::gui::AtkImageNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MAP_FRAME_IMAGE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: MapHeight"]
  pub const MAP_HEIGHT_OFFSET: usize = 912;
  #[doc = "source-name: MapHeight"]
  pub unsafe fn map_height(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAP_HEIGHT_OFFSET).cast())
  }
  #[doc = "source-name: MapHeight"]
  pub unsafe fn set_map_height(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAP_HEIGHT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: MapOffsetX"]
  pub const MAP_OFFSET_X_OFFSET: usize = 900;
  #[doc = "source-name: MapOffsetX"]
  pub unsafe fn map_offset_x(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAP_OFFSET_X_OFFSET).cast())
  }
  #[doc = "source-name: MapOffsetX"]
  pub unsafe fn set_map_offset_x(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAP_OFFSET_X_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: MapOffsetY"]
  pub const MAP_OFFSET_Y_OFFSET: usize = 904;
  #[doc = "source-name: MapOffsetY"]
  pub unsafe fn map_offset_y(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAP_OFFSET_Y_OFFSET).cast())
  }
  #[doc = "source-name: MapOffsetY"]
  pub unsafe fn set_map_offset_y(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAP_OFFSET_Y_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: MapScale"]
  pub const MAP_SCALE_OFFSET: usize = 884;
  #[doc = "source-name: MapScale"]
  pub unsafe fn map_scale(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAP_SCALE_OFFSET).cast())
  }
  #[doc = "source-name: MapScale"]
  pub unsafe fn set_map_scale(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAP_SCALE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: MapWidth"]
  pub const MAP_WIDTH_OFFSET: usize = 908;
  #[doc = "source-name: MapWidth"]
  pub unsafe fn map_width(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAP_WIDTH_OFFSET).cast())
  }
  #[doc = "source-name: MapWidth"]
  pub unsafe fn set_map_width(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAP_WIDTH_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: MarkerNodeContainerMemoryType0"]
  pub const MARKER_NODE_CONTAINER_MEMORY_TYPE0_OFFSET: usize = 960;
  #[doc = "source-name: MarkerNodeContainerMemoryType0"]
  pub unsafe fn marker_node_container_memory_type0(
    &self
  ) -> *mut crate::native::component::gui::MapMarkerNodeContainer {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::MARKER_NODE_CONTAINER_MEMORY_TYPE0_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: MarkerNodeContainerMemoryType0"]
  pub unsafe fn set_marker_node_container_memory_type0(
    &mut self,
    value: *mut crate::native::component::gui::MapMarkerNodeContainer
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MARKER_NODE_CONTAINER_MEMORY_TYPE0_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: MarkerNodeContainerMemoryType1"]
  pub const MARKER_NODE_CONTAINER_MEMORY_TYPE1_OFFSET: usize = 968;
  #[doc = "source-name: MarkerNodeContainerMemoryType1"]
  pub unsafe fn marker_node_container_memory_type1(
    &self
  ) -> *mut crate::native::component::gui::MapMarkerNodeContainer {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::MARKER_NODE_CONTAINER_MEMORY_TYPE1_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: MarkerNodeContainerMemoryType1"]
  pub unsafe fn set_marker_node_container_memory_type1(
    &mut self,
    value: *mut crate::native::component::gui::MapMarkerNodeContainer
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MARKER_NODE_CONTAINER_MEMORY_TYPE1_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: MarkerNodeContainerMemoryType2"]
  pub const MARKER_NODE_CONTAINER_MEMORY_TYPE2_OFFSET: usize = 976;
  #[doc = "source-name: MarkerNodeContainerMemoryType2"]
  pub unsafe fn marker_node_container_memory_type2(
    &self
  ) -> *mut crate::native::component::gui::MapMarkerNodeContainer {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::MARKER_NODE_CONTAINER_MEMORY_TYPE2_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: MarkerNodeContainerMemoryType2"]
  pub unsafe fn set_marker_node_container_memory_type2(
    &mut self,
    value: *mut crate::native::component::gui::MapMarkerNodeContainer
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MARKER_NODE_CONTAINER_MEMORY_TYPE2_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: MarkerNodeContainerMemoryType3"]
  pub const MARKER_NODE_CONTAINER_MEMORY_TYPE3_OFFSET: usize = 984;
  #[doc = "source-name: MarkerNodeContainerMemoryType3"]
  pub unsafe fn marker_node_container_memory_type3(
    &self
  ) -> *mut crate::native::component::gui::MapMarkerNodeContainer {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::MARKER_NODE_CONTAINER_MEMORY_TYPE3_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: MarkerNodeContainerMemoryType3"]
  pub unsafe fn set_marker_node_container_memory_type3(
    &mut self,
    value: *mut crate::native::component::gui::MapMarkerNodeContainer
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MARKER_NODE_CONTAINER_MEMORY_TYPE3_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: MarkerNodeContainerMemoryType4"]
  pub const MARKER_NODE_CONTAINER_MEMORY_TYPE4_OFFSET: usize = 992;
  #[doc = "source-name: MarkerNodeContainerMemoryType4"]
  pub unsafe fn marker_node_container_memory_type4(
    &self
  ) -> *mut crate::native::component::gui::MapMarkerNodeContainer {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::MARKER_NODE_CONTAINER_MEMORY_TYPE4_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: MarkerNodeContainerMemoryType4"]
  pub unsafe fn set_marker_node_container_memory_type4(
    &mut self,
    value: *mut crate::native::component::gui::MapMarkerNodeContainer
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MARKER_NODE_CONTAINER_MEMORY_TYPE4_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: MarkerTemplate2"]
  pub const MARKER_TEMPLATE2_OFFSET: usize = 264;
  #[doc = "source-name: MarkerTemplate2"]
  pub unsafe fn marker_template2(&self) -> *mut crate::native::component::gui::AtkComponentNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MARKER_TEMPLATE2_OFFSET).cast())
  }
  #[doc = "source-name: MarkerTemplate2"]
  pub unsafe fn set_marker_template2(&mut self, value: *mut crate::native::component::gui::AtkComponentNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MARKER_TEMPLATE2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: MarkerTemplate3"]
  pub const MARKER_TEMPLATE3_OFFSET: usize = 256;
  #[doc = "source-name: MarkerTemplate3"]
  pub unsafe fn marker_template3(&self) -> *mut crate::native::component::gui::AtkComponentNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MARKER_TEMPLATE3_OFFSET).cast())
  }
  #[doc = "source-name: MarkerTemplate3"]
  pub unsafe fn set_marker_template3(&mut self, value: *mut crate::native::component::gui::AtkComponentNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MARKER_TEMPLATE3_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: MarkerTemplate4"]
  pub const MARKER_TEMPLATE4_OFFSET: usize = 248;
  #[doc = "source-name: MarkerTemplate4"]
  pub unsafe fn marker_template4(&self) -> *mut crate::native::component::gui::AtkComponentNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MARKER_TEMPLATE4_OFFSET).cast())
  }
  #[doc = "source-name: MarkerTemplate4"]
  pub unsafe fn set_marker_template4(&mut self, value: *mut crate::native::component::gui::AtkComponentNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MARKER_TEMPLATE4_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: MarkerTemplate5"]
  pub const MARKER_TEMPLATE5_OFFSET: usize = 232;
  #[doc = "source-name: MarkerTemplate5"]
  pub unsafe fn marker_template5(&self) -> *mut crate::native::component::gui::AtkComponentNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MARKER_TEMPLATE5_OFFSET).cast())
  }
  #[doc = "source-name: MarkerTemplate5"]
  pub unsafe fn set_marker_template5(&mut self, value: *mut crate::native::component::gui::AtkComponentNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MARKER_TEMPLATE5_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: MarkerTemplate6"]
  pub const MARKER_TEMPLATE6_OFFSET: usize = 240;
  #[doc = "source-name: MarkerTemplate6"]
  pub unsafe fn marker_template6(&self) -> *mut crate::native::component::gui::AtkComponentNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MARKER_TEMPLATE6_OFFSET).cast())
  }
  #[doc = "source-name: MarkerTemplate6"]
  pub unsafe fn set_marker_template6(&mut self, value: *mut crate::native::component::gui::AtkComponentNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MARKER_TEMPLATE6_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: MarkerTemplate8"]
  pub const MARKER_TEMPLATE8_OFFSET: usize = 272;
  #[doc = "source-name: MarkerTemplate8"]
  pub unsafe fn marker_template8(&self) -> *mut crate::native::component::gui::AtkComponentNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MARKER_TEMPLATE8_OFFSET).cast())
  }
  #[doc = "source-name: MarkerTemplate8"]
  pub unsafe fn set_marker_template8(&mut self, value: *mut crate::native::component::gui::AtkComponentNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MARKER_TEMPLATE8_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: NumMarkersType0"]
  pub const NUM_MARKERS_TYPE0_OFFSET: usize = 940;
  #[doc = "source-name: NumMarkersType0"]
  pub unsafe fn num_markers_type0(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUM_MARKERS_TYPE0_OFFSET).cast())
  }
  #[doc = "source-name: NumMarkersType0"]
  pub unsafe fn set_num_markers_type0(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NUM_MARKERS_TYPE0_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: NumMarkersType1"]
  pub const NUM_MARKERS_TYPE1_OFFSET: usize = 944;
  #[doc = "source-name: NumMarkersType1"]
  pub unsafe fn num_markers_type1(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUM_MARKERS_TYPE1_OFFSET).cast())
  }
  #[doc = "source-name: NumMarkersType1"]
  pub unsafe fn set_num_markers_type1(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NUM_MARKERS_TYPE1_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: NumMarkersType2"]
  pub const NUM_MARKERS_TYPE2_OFFSET: usize = 948;
  #[doc = "source-name: NumMarkersType2"]
  pub unsafe fn num_markers_type2(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUM_MARKERS_TYPE2_OFFSET).cast())
  }
  #[doc = "source-name: NumMarkersType2"]
  pub unsafe fn set_num_markers_type2(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NUM_MARKERS_TYPE2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: NumMarkersType3"]
  pub const NUM_MARKERS_TYPE3_OFFSET: usize = 952;
  #[doc = "source-name: NumMarkersType3"]
  pub unsafe fn num_markers_type3(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUM_MARKERS_TYPE3_OFFSET).cast())
  }
  #[doc = "source-name: NumMarkersType3"]
  pub unsafe fn set_num_markers_type3(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NUM_MARKERS_TYPE3_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: NumMarkersType4"]
  pub const NUM_MARKERS_TYPE4_OFFSET: usize = 956;
  #[doc = "source-name: NumMarkersType4"]
  pub unsafe fn num_markers_type4(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUM_MARKERS_TYPE4_OFFSET).cast())
  }
  #[doc = "source-name: NumMarkersType4"]
  pub unsafe fn set_num_markers_type4(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NUM_MARKERS_TYPE4_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: PlayerCone"]
  pub const PLAYER_CONE_OFFSET: usize = 224;
  #[doc = "source-name: PlayerCone"]
  pub unsafe fn player_cone(&self) -> *mut crate::native::component::gui::AtkImageNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PLAYER_CONE_OFFSET).cast())
  }
  #[doc = "source-name: PlayerCone"]
  pub unsafe fn set_player_cone(&mut self, value: *mut crate::native::component::gui::AtkImageNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PLAYER_CONE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: ResourceRendererManager"]
  pub const RESOURCE_RENDERER_MANAGER_OFFSET: usize = 312;
  #[doc = "source-name: ResourceRendererManager"]
  pub unsafe fn resource_renderer_manager(&self) -> crate::native::component::gui::AtkResourceRendererManager {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::RESOURCE_RENDERER_MANAGER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ResourceRendererManager"]
  pub unsafe fn set_resource_renderer_manager(
    &mut self,
    value: crate::native::component::gui::AtkResourceRendererManager
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RESOURCE_RENDERER_MANAGER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::component::gui::atk_component_map_members::AtkComponentMapVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::gui::atk_component_map_members::AtkComponentMapVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: m_DiscoveryRenderer"]
  pub const M_DISCOVERY_RENDERER_OFFSET: usize = 592;
  #[doc = "source-name: m_DiscoveryRenderer"]
  pub unsafe fn m_discovery_renderer(
    &self
  ) -> crate::native::component::gui::atk_component_map_members::DiscoveryRenderer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::M_DISCOVERY_RENDERER_OFFSET).cast())
  }
  #[doc = "source-name: m_DiscoveryRenderer"]
  pub unsafe fn set_m_discovery_renderer(
    &mut self,
    value: crate::native::component::gui::atk_component_map_members::DiscoveryRenderer
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::M_DISCOVERY_RENDERER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: AtkComponentBase.AtkEventListener"]
  pub const BASE_ATK_COMPONENT_BASE_ATK_EVENT_LISTENER_OFFSET: usize = 0;
  #[doc = "source-name: AtkComponentBase.AtkEventListener"]
  pub unsafe fn base_atk_component_base_atk_event_listener_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkEventListener {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_ATK_EVENT_LISTENER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: AtkComponentBase.AtkResNode"]
  pub const BASE_ATK_COMPONENT_BASE_ATK_RES_NODE_OFFSET: usize = 160;
  #[doc = "source-name: AtkComponentBase.AtkResNode"]
  pub unsafe fn base_atk_component_base_atk_res_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_ATK_RES_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: AtkComponentBase.ComponentFlags"]
  pub const BASE_ATK_COMPONENT_BASE_COMPONENT_FLAGS_OFFSET: usize = 152;
  #[doc = "source-name: AtkComponentBase.ComponentFlags"]
  pub unsafe fn base_atk_component_base_component_flags_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_COMPONENT_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: AtkComponentBase.CursorNavigationInfo"]
  pub const BASE_ATK_COMPONENT_BASE_CURSOR_NAVIGATION_INFO_OFFSET: usize = 180;
  #[doc = "source-name: AtkComponentBase.CursorNavigationInfo"]
  pub unsafe fn base_atk_component_base_cursor_navigation_info_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkCursorNavigationInfo {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_CURSOR_NAVIGATION_INFO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: AtkComponentBase.OwnerNode"]
  pub const BASE_ATK_COMPONENT_BASE_OWNER_NODE_OFFSET: usize = 168;
  #[doc = "source-name: AtkComponentBase.OwnerNode"]
  pub unsafe fn base_atk_component_base_owner_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkComponentNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_OWNER_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: AtkComponentBase.SoundEffectId"]
  pub const BASE_ATK_COMPONENT_BASE_SOUND_EFFECT_ID_OFFSET: usize = 176;
  #[doc = "source-name: AtkComponentBase.SoundEffectId"]
  pub unsafe fn base_atk_component_base_sound_effect_id_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_SOUND_EFFECT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: AtkComponentBase.UldManager"]
  pub const BASE_ATK_COMPONENT_BASE_ULD_MANAGER_OFFSET: usize = 8;
  #[doc = "source-name: AtkComponentBase.UldManager"]
  pub unsafe fn base_atk_component_base_uld_manager_ptr(&self) -> *const crate::native::component::gui::AtkUldManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_ULD_MANAGER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentMap {
  #[doc = "source-name: AtkComponentBase.VirtualTable"]
  pub const BASE_ATK_COMPONENT_BASE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AtkComponentBase.VirtualTable"]
  pub unsafe fn base_atk_component_base_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_component_base_members::AtkComponentBaseVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct MapMarkerNodeContainer {
  pub __pad_0: [u8; 128],
  #[doc = "source-name: Unk80"]
  pub unk80: u8,
  pub __tail: [u8; 7]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentMap {
  /// source-name: Ctor
  /// Generated native callable for Ctor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn ctor_93d4d01ee1<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkComponentMap, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_93d4d01ee1a3>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      ) -> *mut crate::native::component::gui::AtkComponentMap =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentMap {
  /// source-name: SetMapOffset
  /// Generated native callable for SetMapOffset.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_map_offset_f5899b0a48<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    x: f32,
    y: f32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f5899b0a481f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, f32, f32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, x, y) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentMap {
  /// source-name: SetMapScale
  /// Generated native callable for SetMapScale.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_map_scale_e740bb8e6e<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    scale: f32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e740bb8e6ec6>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, f32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, scale) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentMap {
  /// source-name: SetMapSize
  /// Generated native callable for SetMapSize.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_map_size_e4905401f9<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    width: f32,
    height: f32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e4905401f947>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, f32, f32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, width, height) });
    }
  }
}