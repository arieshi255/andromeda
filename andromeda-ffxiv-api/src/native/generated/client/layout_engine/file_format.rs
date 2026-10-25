// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.LayoutEngine.FileHeader: by-value-target-layout-evidence-missing
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct FileHeader;
pub struct FileHeaderView<'a> {
  bytes: &'a [u8]
}
impl<'a> FileHeaderView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field Magic at source offset 0; provenance: FFXIVClientStructs/FFXIV/Client/LayoutEngine/FileFormat.cs
impl<'a> FileHeaderView<'a> {
  pub fn magic(&self) -> Option<u32> {
    let bytes = self.bytes.get(0..0 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field NumSections at source offset 8; provenance: FFXIVClientStructs/FFXIV/Client/LayoutEngine/FileFormat.cs
impl<'a> FileHeaderView<'a> {
  pub fn num_sections(&self) -> Option<u32> {
    let bytes = self.bytes.get(8..8 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TotalSize at source offset 4; provenance: FFXIVClientStructs/FFXIV/Client/LayoutEngine/FileFormat.cs
impl<'a> FileHeaderView<'a> {
  pub fn total_size(&self) -> Option<u32> {
    let bytes = self.bytes.get(4..4 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct FileLayerGroupAnalyticCollider {
  #[doc = "source-name: MaterialMask"]
  pub material_mask: u32,
  #[doc = "source-name: MaterialId"]
  pub material_id: u32,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: ColliderType"]
  pub collider_type: crate::native::client::layout_engine::file_layer_group_analytic_collider_members::Type,
  #[doc = "source-name: Transform"]
  pub transform: crate::native::client::layout_engine::FileLayerGroupTransform,
  #[doc = "source-name: Bounds"]
  pub bounds: crate::native::common::component::bg_collision::math::AABB
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct FileLayerGroupHeader {
  #[doc = "source-name: Id"]
  pub id: i32,
  #[doc = "source-name: OffsetLayerGroupName"]
  pub offset_layer_group_name: i32,
  #[doc = "source-name: OffsetLayers"]
  pub offset_layers: i32,
  #[doc = "source-name: NumLayers"]
  pub num_layers: i32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct FileLayerGroupInstance {
  #[doc = "source-name: Type"]
  pub type_: crate::native::client::layout_engine::InstanceType,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: Key"]
  pub key: u32,
  #[doc = "source-name: OffsetName"]
  pub offset_name: i32,
  #[doc = "source-name: Transform"]
  pub transform: crate::native::client::layout_engine::FileLayerGroupTransform
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct FileLayerGroupInstanceBgPart {
  #[doc = "source-name: FileLayerGroupInstance"]
  pub file_layer_group_instance: crate::native::client::layout_engine::FileLayerGroupInstance,
  #[doc = "source-name: OffsetPathMdl"]
  pub offset_path_mdl: i32,
  #[doc = "source-name: OffsetPathPcb"]
  pub offset_path_pcb: i32,
  #[doc = "source-name: ColliderType"]
  pub collider_type: crate::native::client::layout_engine::file_layer_group_instance_bg_part_members::Collider,
  #[doc = "source-name: MaterialMaskLow"]
  pub material_mask_low: u32,
  #[doc = "source-name: MaterialIdLow"]
  pub material_id_low: u32,
  #[doc = "source-name: MaterialMaskHigh"]
  pub material_mask_high: u32,
  #[doc = "source-name: MaterialIdHigh"]
  pub material_id_high: u32,
  #[doc = "source-name: OffsetColliderAnalyticData"]
  pub offset_collider_analytic_data: i32,
  pub __tail: [u8; 12]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FileLayerGroupInstanceBgPart {
  #[doc = "source-name: FileLayerGroupInstance.Key"]
  pub const BASE_FILE_LAYER_GROUP_INSTANCE_KEY_OFFSET: usize = 4;
  #[doc = "source-name: FileLayerGroupInstance.Key"]
  pub unsafe fn base_file_layer_group_instance_key_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_FILE_LAYER_GROUP_INSTANCE_KEY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FileLayerGroupInstanceBgPart {
  #[doc = "source-name: FileLayerGroupInstance.OffsetName"]
  pub const BASE_FILE_LAYER_GROUP_INSTANCE_OFFSET_NAME_OFFSET: usize = 8;
  #[doc = "source-name: FileLayerGroupInstance.OffsetName"]
  pub unsafe fn base_file_layer_group_instance_offset_name_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_FILE_LAYER_GROUP_INSTANCE_OFFSET_NAME_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FileLayerGroupInstanceBgPart {
  #[doc = "source-name: FileLayerGroupInstance.Transform"]
  pub const BASE_FILE_LAYER_GROUP_INSTANCE_TRANSFORM_OFFSET: usize = 12;
  #[doc = "source-name: FileLayerGroupInstance.Transform"]
  pub unsafe fn base_file_layer_group_instance_transform_ptr(
    &self
  ) -> *const crate::native::client::layout_engine::FileLayerGroupTransform {
    (self as *const Self as *const u8)
      .add(Self::BASE_FILE_LAYER_GROUP_INSTANCE_TRANSFORM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FileLayerGroupInstanceBgPart {
  #[doc = "source-name: FileLayerGroupInstance.Type"]
  pub const BASE_FILE_LAYER_GROUP_INSTANCE_TYPE__OFFSET: usize = 0;
  #[doc = "source-name: FileLayerGroupInstance.Type"]
  pub unsafe fn base_file_layer_group_instance_type__ptr(
    &self
  ) -> *const crate::native::client::layout_engine::InstanceType {
    (self as *const Self as *const u8)
      .add(Self::BASE_FILE_LAYER_GROUP_INSTANCE_TYPE__OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct FileLayerGroupInstanceCollisionBox {
  #[doc = "source-name: FileLayerGroupInstanceTriggerBox"]
  pub file_layer_group_instance_trigger_box: crate::native::client::layout_engine::FileLayerGroupInstanceTriggerBox,
  #[doc = "source-name: MaterialMaskLow"]
  pub material_mask_low: u32,
  #[doc = "source-name: MaterialIdLow"]
  pub material_id_low: u32,
  #[doc = "source-name: MaterialMaskHigh"]
  pub material_mask_high: u32,
  #[doc = "source-name: MaterialIdHigh"]
  pub material_id_high: u32,
  #[doc = "source-name: Layer43h"]
  pub layer43h: u8,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: OffsetPath"]
  pub offset_path: i32
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FileLayerGroupInstanceCollisionBox {
  #[doc = "source-name: FileLayerGroupInstanceTriggerBox.ActiveByDefault"]
  pub const BASE_FILE_LAYER_GROUP_INSTANCE_TRIGGER_BOX_ACTIVE_BY_DEFAULT_OFFSET: usize = 54;
  #[doc = "source-name: FileLayerGroupInstanceTriggerBox.ActiveByDefault"]
  pub unsafe fn base_file_layer_group_instance_trigger_box_active_by_default_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_FILE_LAYER_GROUP_INSTANCE_TRIGGER_BOX_ACTIVE_BY_DEFAULT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FileLayerGroupInstanceCollisionBox {
  #[doc = "source-name: FileLayerGroupInstanceTriggerBox.ColliderType"]
  pub const BASE_FILE_LAYER_GROUP_INSTANCE_TRIGGER_BOX_COLLIDER_TYPE_OFFSET: usize = 48;
  #[doc = "source-name: FileLayerGroupInstanceTriggerBox.ColliderType"]
  pub unsafe fn base_file_layer_group_instance_trigger_box_collider_type_ptr(
    &self
  ) -> *const crate::native::client::layout_engine::layer::ColliderType {
    (self as *const Self as *const u8)
      .add(Self::BASE_FILE_LAYER_GROUP_INSTANCE_TRIGGER_BOX_COLLIDER_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FileLayerGroupInstanceCollisionBox {
  #[doc = "source-name: FileLayerGroupInstanceTriggerBox.FileLayerGroupInstance"]
  pub const BASE_FILE_LAYER_GROUP_INSTANCE_TRIGGER_BOX_FILE_LAYER_GROUP_INSTANCE_OFFSET: usize = 0;
  #[doc = "source-name: FileLayerGroupInstanceTriggerBox.FileLayerGroupInstance"]
  pub unsafe fn base_file_layer_group_instance_trigger_box_file_layer_group_instance_ptr(
    &self
  ) -> *const crate::native::client::layout_engine::FileLayerGroupInstance {
    (self as *const Self as *const u8)
      .add(Self::BASE_FILE_LAYER_GROUP_INSTANCE_TRIGGER_BOX_FILE_LAYER_GROUP_INSTANCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FileLayerGroupInstanceCollisionBox {
  #[doc = "source-name: FileLayerGroupInstanceTriggerBox.Key"]
  pub const BASE_FILE_LAYER_GROUP_INSTANCE_TRIGGER_BOX_KEY_OFFSET: usize = 4;
  #[doc = "source-name: FileLayerGroupInstanceTriggerBox.Key"]
  pub unsafe fn base_file_layer_group_instance_trigger_box_key_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_FILE_LAYER_GROUP_INSTANCE_TRIGGER_BOX_KEY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FileLayerGroupInstanceCollisionBox {
  #[doc = "source-name: FileLayerGroupInstanceTriggerBox.OffsetName"]
  pub const BASE_FILE_LAYER_GROUP_INSTANCE_TRIGGER_BOX_OFFSET_NAME_OFFSET: usize = 8;
  #[doc = "source-name: FileLayerGroupInstanceTriggerBox.OffsetName"]
  pub unsafe fn base_file_layer_group_instance_trigger_box_offset_name_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_FILE_LAYER_GROUP_INSTANCE_TRIGGER_BOX_OFFSET_NAME_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FileLayerGroupInstanceCollisionBox {
  #[doc = "source-name: FileLayerGroupInstanceTriggerBox.Transform"]
  pub const BASE_FILE_LAYER_GROUP_INSTANCE_TRIGGER_BOX_TRANSFORM_OFFSET: usize = 12;
  #[doc = "source-name: FileLayerGroupInstanceTriggerBox.Transform"]
  pub unsafe fn base_file_layer_group_instance_trigger_box_transform_ptr(
    &self
  ) -> *const crate::native::client::layout_engine::FileLayerGroupTransform {
    (self as *const Self as *const u8)
      .add(Self::BASE_FILE_LAYER_GROUP_INSTANCE_TRIGGER_BOX_TRANSFORM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FileLayerGroupInstanceCollisionBox {
  #[doc = "source-name: FileLayerGroupInstanceTriggerBox.Type"]
  pub const BASE_FILE_LAYER_GROUP_INSTANCE_TRIGGER_BOX_TYPE__OFFSET: usize = 0;
  #[doc = "source-name: FileLayerGroupInstanceTriggerBox.Type"]
  pub unsafe fn base_file_layer_group_instance_trigger_box_type__ptr(
    &self
  ) -> *const crate::native::client::layout_engine::InstanceType {
    (self as *const Self as *const u8)
      .add(Self::BASE_FILE_LAYER_GROUP_INSTANCE_TRIGGER_BOX_TYPE__OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct FileLayerGroupInstanceSharedGroup {
  #[doc = "source-name: FileLayerGroupInstance"]
  pub file_layer_group_instance: crate::native::client::layout_engine::FileLayerGroupInstance,
  #[doc = "source-name: OffsetPath"]
  pub offset_path: i32,
  pub __tail: [u8; 100]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FileLayerGroupInstanceSharedGroup {
  #[doc = "source-name: FileLayerGroupInstance.Key"]
  pub const BASE_FILE_LAYER_GROUP_INSTANCE_KEY_OFFSET: usize = 4;
  #[doc = "source-name: FileLayerGroupInstance.Key"]
  pub unsafe fn base_file_layer_group_instance_key_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_FILE_LAYER_GROUP_INSTANCE_KEY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FileLayerGroupInstanceSharedGroup {
  #[doc = "source-name: FileLayerGroupInstance.OffsetName"]
  pub const BASE_FILE_LAYER_GROUP_INSTANCE_OFFSET_NAME_OFFSET: usize = 8;
  #[doc = "source-name: FileLayerGroupInstance.OffsetName"]
  pub unsafe fn base_file_layer_group_instance_offset_name_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_FILE_LAYER_GROUP_INSTANCE_OFFSET_NAME_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FileLayerGroupInstanceSharedGroup {
  #[doc = "source-name: FileLayerGroupInstance.Transform"]
  pub const BASE_FILE_LAYER_GROUP_INSTANCE_TRANSFORM_OFFSET: usize = 12;
  #[doc = "source-name: FileLayerGroupInstance.Transform"]
  pub unsafe fn base_file_layer_group_instance_transform_ptr(
    &self
  ) -> *const crate::native::client::layout_engine::FileLayerGroupTransform {
    (self as *const Self as *const u8)
      .add(Self::BASE_FILE_LAYER_GROUP_INSTANCE_TRANSFORM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FileLayerGroupInstanceSharedGroup {
  #[doc = "source-name: FileLayerGroupInstance.Type"]
  pub const BASE_FILE_LAYER_GROUP_INSTANCE_TYPE__OFFSET: usize = 0;
  #[doc = "source-name: FileLayerGroupInstance.Type"]
  pub unsafe fn base_file_layer_group_instance_type__ptr(
    &self
  ) -> *const crate::native::client::layout_engine::InstanceType {
    (self as *const Self as *const u8)
      .add(Self::BASE_FILE_LAYER_GROUP_INSTANCE_TYPE__OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct FileLayerGroupInstanceTriggerBox {
  #[doc = "source-name: FileLayerGroupInstance"]
  pub file_layer_group_instance: crate::native::client::layout_engine::FileLayerGroupInstance,
  #[doc = "source-name: ColliderType"]
  pub collider_type: crate::native::client::layout_engine::layer::ColliderType,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: ActiveByDefault"]
  pub active_by_default: u8,
  pub __tail: [u8; 5]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FileLayerGroupInstanceTriggerBox {
  #[doc = "source-name: FileLayerGroupInstance.Key"]
  pub const BASE_FILE_LAYER_GROUP_INSTANCE_KEY_OFFSET: usize = 4;
  #[doc = "source-name: FileLayerGroupInstance.Key"]
  pub unsafe fn base_file_layer_group_instance_key_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_FILE_LAYER_GROUP_INSTANCE_KEY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FileLayerGroupInstanceTriggerBox {
  #[doc = "source-name: FileLayerGroupInstance.OffsetName"]
  pub const BASE_FILE_LAYER_GROUP_INSTANCE_OFFSET_NAME_OFFSET: usize = 8;
  #[doc = "source-name: FileLayerGroupInstance.OffsetName"]
  pub unsafe fn base_file_layer_group_instance_offset_name_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_FILE_LAYER_GROUP_INSTANCE_OFFSET_NAME_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FileLayerGroupInstanceTriggerBox {
  #[doc = "source-name: FileLayerGroupInstance.Transform"]
  pub const BASE_FILE_LAYER_GROUP_INSTANCE_TRANSFORM_OFFSET: usize = 12;
  #[doc = "source-name: FileLayerGroupInstance.Transform"]
  pub unsafe fn base_file_layer_group_instance_transform_ptr(
    &self
  ) -> *const crate::native::client::layout_engine::FileLayerGroupTransform {
    (self as *const Self as *const u8)
      .add(Self::BASE_FILE_LAYER_GROUP_INSTANCE_TRANSFORM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FileLayerGroupInstanceTriggerBox {
  #[doc = "source-name: FileLayerGroupInstance.Type"]
  pub const BASE_FILE_LAYER_GROUP_INSTANCE_TYPE__OFFSET: usize = 0;
  #[doc = "source-name: FileLayerGroupInstance.Type"]
  pub unsafe fn base_file_layer_group_instance_type__ptr(
    &self
  ) -> *const crate::native::client::layout_engine::InstanceType {
    (self as *const Self as *const u8)
      .add(Self::BASE_FILE_LAYER_GROUP_INSTANCE_TYPE__OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct FileLayerGroupLayer {
  #[doc = "source-name: Key"]
  pub key: u16,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: OffsetLayerName"]
  pub offset_layer_name: i32,
  #[doc = "source-name: OffsetInstances"]
  pub offset_instances: i32,
  #[doc = "source-name: NumInstances"]
  pub num_instances: i32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: OffsetFilter"]
  pub offset_filter: i32,
  #[doc = "source-name: Festival"]
  pub festival: crate::native::client::game::game_main_members::Festival,
  pub __tail: [u8; 24]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct FileLayerGroupLayerFilter {
  #[doc = "source-name: Operation"]
  pub operation: crate::native::client::layout_engine::file_layer_group_layer_filter_members::Op,
  #[doc = "source-name: OffsetListEntries"]
  pub offset_list_entries: i32,
  #[doc = "source-name: NumListEntries"]
  pub num_list_entries: i32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct FileLayerGroupTransform {
  #[doc = "source-name: Translation"]
  pub translation: crate::native::interop::framework::Vector3,
  #[doc = "source-name: Rotation"]
  pub rotation: crate::native::interop::framework::Vector3,
  #[doc = "source-name: Scale"]
  pub scale: crate::native::interop::framework::Vector3
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct FileSceneFilter {
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Key"]
  pub key: u32,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: TerritoryTypeId"]
  pub territory_type_id: u16,
  #[doc = "source-name: CfcId"]
  pub cfc_id: u16,
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct FileSceneFilterList {
  #[doc = "source-name: OffsetEntries"]
  pub offset_entries: i32,
  #[doc = "source-name: NumEntries"]
  pub num_entries: i32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct FileSceneGeneral {
  #[doc = "source-name: HaveLayerGroups"]
  pub have_layer_groups: u8,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: OffsetPathTerrain"]
  pub offset_path_terrain: i32,
  #[doc = "source-name: OffsetEnvSpaces"]
  pub offset_env_spaces: i32,
  #[doc = "source-name: NumEnvSpaces"]
  pub num_env_spaces: i32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: OffsetPathSkyVisibility"]
  pub offset_path_sky_visibility: i32,
  pub __pad_2: [u8; 28],
  #[doc = "source-name: OffsetPathLCB"]
  pub offset_path_lcb: i32,
  pub __pad_3: [u8; 20],
  #[doc = "source-name: HaveLCBUW"]
  pub have_lcbuw: u8,
  pub __tail: [u8; 11]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct FileSceneHeader {
  #[doc = "source-name: OffsetEmbeddedLayerGroups"]
  pub offset_embedded_layer_groups: i32,
  #[doc = "source-name: NumEmbeddedLayerGroups"]
  pub num_embedded_layer_groups: i32,
  #[doc = "source-name: OffsetGeneral"]
  pub offset_general: i32,
  #[doc = "source-name: OffsetFilters"]
  pub offset_filters: i32,
  #[doc = "source-name: OffsetTimelines"]
  pub offset_timelines: i32,
  #[doc = "source-name: OffsetLayerGroupResources"]
  pub offset_layer_group_resources: i32,
  #[doc = "source-name: NumLayerGroupResources"]
  pub num_layer_group_resources: i32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: OffsetAnimationHandlers"]
  pub offset_animation_handlers: i32,
  pub __tail: [u8; 28]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct FileSceneTimeline {
  #[doc = "source-name: SubId"]
  pub sub_id: u32,
  #[doc = "source-name: OffsetType"]
  pub offset_type: i32,
  #[doc = "source-name: OffsetInstances"]
  pub offset_instances: i32,
  #[doc = "source-name: NumInstances"]
  pub num_instances: i32,
  #[doc = "source-name: OffsetActionTimelineKey"]
  pub offset_action_timeline_key: i32,
  #[doc = "source-name: OffsetTmlb"]
  pub offset_tmlb: i32,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: AutoPlay"]
  pub auto_play: u8,
  #[doc = "source-name: Loop"]
  pub loop_: u8,
  pub __tail: [u8; 10]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct FileSceneTimelineDescription {
  #[doc = "source-name: Tag"]
  pub tag: i32,
  #[doc = "source-name: Size"]
  pub size: i32,
  #[doc = "source-name: NumElements"]
  pub num_elements: i32,
  #[doc = "source-name: First"]
  pub first: crate::native::client::layout_engine::FileSceneTimelineNode
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct FileSceneTimelineInstance {
  #[doc = "source-name: Unknown"]
  pub unknown: i32,
  #[doc = "source-name: SubId"]
  pub sub_id: i32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct FileSceneTimelineList {
  #[doc = "source-name: OffsetEntries"]
  pub offset_entries: i32,
  #[doc = "source-name: NumEntries"]
  pub num_entries: i32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct FileSceneTimelineNode {
  #[doc = "source-name: Tag"]
  pub tag: i32,
  #[doc = "source-name: Size"]
  pub size: i32,
  #[doc = "source-name: Data"]
  pub data: crate::native::client::layout_engine::FileSceneTimelineNodeData
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FileSceneTimelineNodeData {
  #[doc = "source-name: Start"]
  pub start: u8,
  pub __tail: [u8; 7]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct FileSectionHeader {
  #[doc = "source-name: Magic"]
  pub magic: u32,
  #[doc = "source-name: TotalSize"]
  pub total_size: u32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::FileSceneTimelineDescription {
  /// source-name: GetC010Data
  /// Generated native callable for GetC010Data.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_c010_data_a2bd5c6793<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a2bd5c679365>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}