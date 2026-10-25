// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct IndoorAreaLayoutData {
  pub __pad_0: [u8; 40],
  #[doc = "source-name: Floor0"]
  pub floor0: crate::native::client::layout_engine::IndoorFloorLayoutData,
  #[doc = "source-name: Floor1"]
  pub floor1: crate::native::client::layout_engine::IndoorFloorLayoutData,
  #[doc = "source-name: Floor2"]
  pub floor2: crate::native::client::layout_engine::IndoorFloorLayoutData,
  #[doc = "source-name: Exterior"]
  pub exterior: crate::native::client::layout_engine::IndoorFloorLayoutData,
  #[doc = "source-name: _exteriorStains"]
  pub _exterior_stains: [u8; 5],
  pub __pad_1: [u8; 3],
  #[doc = "source-name: LightLevel"]
  pub light_level: f32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct IndoorFloorLayoutData {
  #[doc = "source-name: Part0"]
  pub part0: i32,
  #[doc = "source-name: Part1"]
  pub part1: i32,
  #[doc = "source-name: Part2"]
  pub part2: i32,
  #[doc = "source-name: Part3"]
  pub part3: i32,
  #[doc = "source-name: Part4"]
  pub part4: i32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LayoutManager {
  pub __storage: [u8; 3168]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: CfcId"]
  pub const CFC_ID_OFFSET: usize = 36;
  #[doc = "source-name: CfcId"]
  pub unsafe fn cfc_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CFC_ID_OFFSET).cast())
  }
  #[doc = "source-name: CfcId"]
  pub unsafe fn set_cfc_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CFC_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: CrcToAnalyticShapeData"]
  pub const CRC_TO_ANALYTIC_SHAPE_DATA_OFFSET: usize = 648;
  #[doc = "source-name: CrcToAnalyticShapeData"]
  pub unsafe fn crc_to_analytic_shape_data(&self) -> crate::native::std::StdMap__ffxivclientstructs_ffxiv_client_layoutengine_layoutmanager_analyticshapedatakey__ffxivclientstructs_ffxiv_client_layoute_063b8e64{
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CRC_TO_ANALYTIC_SHAPE_DATA_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CrcToAnalyticShapeData"]
  pub unsafe fn set_crc_to_analytic_shape_data(
    &mut self,
    value: crate::native::std::StdMap__ffxivclientstructs_ffxiv_client_layoutengine_layoutmanager_analyticshapedatakey__ffxivclientstructs_ffxiv_client_layoute_063b8e64
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CRC_TO_ANALYTIC_SHAPE_DATA_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: CrcToPath"]
  pub const CRC_TO_PATH_OFFSET: usize = 632;
  #[doc = "source-name: CrcToPath"]
  pub unsafe fn crc_to_path(&self) -> crate::native::std::StdMap__uint__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_layoutengine_refcountedstring{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CRC_TO_PATH_OFFSET).cast())
  }
  #[doc = "source-name: CrcToPath"]
  pub unsafe fn set_crc_to_path(
    &mut self,
    value: crate::native::std::StdMap__uint__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_layoutengine_refcountedstring
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CRC_TO_PATH_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: Environment"]
  pub const ENVIRONMENT_OFFSET: usize = 144;
  #[doc = "source-name: Environment"]
  pub unsafe fn environment(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENVIRONMENT_OFFSET).cast())
  }
  #[doc = "source-name: Environment"]
  pub unsafe fn set_environment(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ENVIRONMENT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: FestivalLayersAddTimer"]
  pub const FESTIVAL_LAYERS_ADD_TIMER_OFFSET: usize = 128;
  #[doc = "source-name: FestivalLayersAddTimer"]
  pub unsafe fn festival_layers_add_timer(&self) -> f32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::FESTIVAL_LAYERS_ADD_TIMER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: FestivalLayersAddTimer"]
  pub unsafe fn set_festival_layers_add_timer(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FESTIVAL_LAYERS_ADD_TIMER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: FestivalLayersRemoveTimer"]
  pub const FESTIVAL_LAYERS_REMOVE_TIMER_OFFSET: usize = 132;
  #[doc = "source-name: FestivalLayersRemoveTimer"]
  pub unsafe fn festival_layers_remove_timer(&self) -> f32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::FESTIVAL_LAYERS_REMOVE_TIMER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: FestivalLayersRemoveTimer"]
  pub unsafe fn set_festival_layers_remove_timer(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FESTIVAL_LAYERS_REMOVE_TIMER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: FestivalLayersToAdd"]
  pub const FESTIVAL_LAYERS_TO_ADD_OFFSET: usize = 592;
  #[doc = "source-name: FestivalLayersToAdd"]
  pub unsafe fn festival_layers_to_add(&self) -> crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_layoutengine_layer_layermanager{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FESTIVAL_LAYERS_TO_ADD_OFFSET).cast())
  }
  #[doc = "source-name: FestivalLayersToAdd"]
  pub unsafe fn set_festival_layers_to_add(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_layoutengine_layer_layermanager
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FESTIVAL_LAYERS_TO_ADD_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: FestivalLayersToRemove"]
  pub const FESTIVAL_LAYERS_TO_REMOVE_OFFSET: usize = 568;
  #[doc = "source-name: FestivalLayersToRemove"]
  pub unsafe fn festival_layers_to_remove(&self) -> crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_layoutengine_layer_layermanager{
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::FESTIVAL_LAYERS_TO_REMOVE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: FestivalLayersToRemove"]
  pub unsafe fn set_festival_layers_to_remove(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_layoutengine_layer_layermanager
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FESTIVAL_LAYERS_TO_REMOVE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: FestivalStatus"]
  pub const FESTIVAL_STATUS_OFFSET: usize = 56;
  #[doc = "source-name: FestivalStatus"]
  pub unsafe fn festival_status(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FESTIVAL_STATUS_OFFSET).cast())
  }
  #[doc = "source-name: FestivalStatus"]
  pub unsafe fn set_festival_status(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FESTIVAL_STATUS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: Filters"]
  pub const FILTERS_OFFSET: usize = 664;
  #[doc = "source-name: Filters"]
  pub unsafe fn filters(&self) -> crate::native::std::StdMap__uint__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_layoutengine_layoutmanager_filter{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FILTERS_OFFSET).cast())
  }
  #[doc = "source-name: Filters"]
  pub unsafe fn set_filters(
    &mut self,
    value: crate::native::std::StdMap__uint__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_layoutengine_layoutmanager_filter
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FILTERS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: ForceUpdateAllStreaming"]
  pub const FORCE_UPDATE_ALL_STREAMING_OFFSET: usize = 252;
  #[doc = "source-name: ForceUpdateAllStreaming"]
  pub unsafe fn force_update_all_streaming(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::FORCE_UPDATE_ALL_STREAMING_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ForceUpdateAllStreaming"]
  pub unsafe fn set_force_update_all_streaming(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FORCE_UPDATE_ALL_STREAMING_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: ForcedStreamingOrigin"]
  pub const FORCED_STREAMING_ORIGIN_OFFSET: usize = 288;
  #[doc = "source-name: ForcedStreamingOrigin"]
  pub unsafe fn forced_streaming_origin(&self) -> crate::native::interop::framework::Vector3 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FORCED_STREAMING_ORIGIN_OFFSET).cast())
  }
  #[doc = "source-name: ForcedStreamingOrigin"]
  pub unsafe fn set_forced_streaming_origin(&mut self, value: crate::native::interop::framework::Vector3) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FORCED_STREAMING_ORIGIN_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: HousingLayoutDataUpdatePending"]
  pub const HOUSING_LAYOUT_DATA_UPDATE_PENDING_OFFSET: usize = 260;
  #[doc = "source-name: HousingLayoutDataUpdatePending"]
  pub unsafe fn housing_layout_data_update_pending(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::HOUSING_LAYOUT_DATA_UPDATE_PENDING_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: HousingLayoutDataUpdatePending"]
  pub unsafe fn set_housing_layout_data_update_pending(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HOUSING_LAYOUT_DATA_UPDATE_PENDING_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: HousingType"]
  pub const HOUSING_TYPE_OFFSET: usize = 400;
  #[doc = "source-name: HousingType"]
  pub unsafe fn housing_type(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HOUSING_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: HousingType"]
  pub unsafe fn set_housing_type(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HOUSING_TYPE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: IManagerBase"]
  pub const I_MANAGER_BASE_OFFSET: usize = 0;
  #[doc = "source-name: IManagerBase"]
  pub unsafe fn i_manager_base(&self) -> crate::native::client::layout_engine::IManagerBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::I_MANAGER_BASE_OFFSET).cast())
  }
  #[doc = "source-name: IManagerBase"]
  pub unsafe fn set_i_manager_base(&mut self, value: crate::native::client::layout_engine::IManagerBase) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::I_MANAGER_BASE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: IndoorAreaData"]
  pub const INDOOR_AREA_DATA_OFFSET: usize = 176;
  #[doc = "source-name: IndoorAreaData"]
  pub unsafe fn indoor_area_data(&self) -> *mut crate::native::client::layout_engine::IndoorAreaLayoutData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INDOOR_AREA_DATA_OFFSET).cast())
  }
  #[doc = "source-name: IndoorAreaData"]
  pub unsafe fn set_indoor_area_data(
    &mut self,
    value: *mut crate::native::client::layout_engine::IndoorAreaLayoutData
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::INDOOR_AREA_DATA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: InitState"]
  pub const INIT_STATE_OFFSET: usize = 24;
  #[doc = "source-name: InitState"]
  pub unsafe fn init_state(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INIT_STATE_OFFSET).cast())
  }
  #[doc = "source-name: InitState"]
  pub unsafe fn set_init_state(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::INIT_STATE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: InsideFestivalTransitionLayerUpdate"]
  pub const INSIDE_FESTIVAL_TRANSITION_LAYER_UPDATE_OFFSET: usize = 61;
  #[doc = "source-name: InsideFestivalTransitionLayerUpdate"]
  pub unsafe fn inside_festival_transition_layer_update(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::INSIDE_FESTIVAL_TRANSITION_LAYER_UPDATE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: InsideFestivalTransitionLayerUpdate"]
  pub unsafe fn set_inside_festival_transition_layer_update(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INSIDE_FESTIVAL_TRANSITION_LAYER_UPDATE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: InstancesByType"]
  pub const INSTANCES_BY_TYPE_OFFSET: usize = 616;
  #[doc = "source-name: InstancesByType"]
  pub unsafe fn instances_by_type(&self) -> crate::native::std::StdMap__ffxivclientstructs_ffxiv_client_layoutengine_instancetype__ffxivclientstructs_interop_pointer_ffxivclientstructs_std_std_3b182c3b{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INSTANCES_BY_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: InstancesByType"]
  pub unsafe fn set_instances_by_type(
    &mut self,
    value: crate::native::std::StdMap__ffxivclientstructs_ffxiv_client_layoutengine_instancetype__ffxivclientstructs_interop_pointer_ffxivclientstructs_std_std_3b182c3b
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::INSTANCES_BY_TYPE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: LastUpdateDT"]
  pub const LAST_UPDATE_DT_OFFSET: usize = 420;
  #[doc = "source-name: LastUpdateDT"]
  pub unsafe fn last_update_dt(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LAST_UPDATE_DT_OFFSET).cast())
  }
  #[doc = "source-name: LastUpdateDT"]
  pub unsafe fn set_last_update_dt(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LAST_UPDATE_DT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: LastUpdateOdd"]
  pub const LAST_UPDATE_ODD_OFFSET: usize = 424;
  #[doc = "source-name: LastUpdateOdd"]
  pub unsafe fn last_update_odd(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LAST_UPDATE_ODD_OFFSET).cast())
  }
  #[doc = "source-name: LastUpdateOdd"]
  pub unsafe fn set_last_update_odd(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LAST_UPDATE_ODD_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: LastUpdatedStreamingOrigin"]
  pub const LAST_UPDATED_STREAMING_ORIGIN_OFFSET: usize = 320;
  #[doc = "source-name: LastUpdatedStreamingOrigin"]
  pub unsafe fn last_updated_streaming_origin(&self) -> crate::native::interop::framework::Vector3 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::LAST_UPDATED_STREAMING_ORIGIN_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: LastUpdatedStreamingOrigin"]
  pub unsafe fn set_last_updated_streaming_origin(&mut self, value: crate::native::interop::framework::Vector3) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LAST_UPDATED_STREAMING_ORIGIN_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: LayerEntryType"]
  pub const LAYER_ENTRY_TYPE_OFFSET: usize = 266;
  #[doc = "source-name: LayerEntryType"]
  pub unsafe fn layer_entry_type(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LAYER_ENTRY_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: LayerEntryType"]
  pub unsafe fn set_layer_entry_type(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LAYER_ENTRY_TYPE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: LayerFilterKey"]
  pub const LAYER_FILTER_KEY_OFFSET: usize = 40;
  #[doc = "source-name: LayerFilterKey"]
  pub unsafe fn layer_filter_key(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LAYER_FILTER_KEY_OFFSET).cast())
  }
  #[doc = "source-name: LayerFilterKey"]
  pub unsafe fn set_layer_filter_key(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LAYER_FILTER_KEY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: LayerGroupResourceHandles"]
  pub const LAYER_GROUP_RESOURCE_HANDLES_OFFSET: usize = 488;
  #[doc = "source-name: LayerGroupResourceHandles"]
  pub unsafe fn layer_group_resource_handles(&self) -> crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_resource_handle_resourcehandle{
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::LAYER_GROUP_RESOURCE_HANDLES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: LayerGroupResourceHandles"]
  pub unsafe fn set_layer_group_resource_handles(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_resource_handle_resourcehandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LAYER_GROUP_RESOURCE_HANDLES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: Layers"]
  pub const LAYERS_OFFSET: usize = 552;
  #[doc = "source-name: Layers"]
  pub unsafe fn layers(&self) -> crate::native::std::StdMap__ushort__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_layoutengine_layer_layermanager{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LAYERS_OFFSET).cast())
  }
  #[doc = "source-name: Layers"]
  pub unsafe fn set_layers(
    &mut self,
    value: crate::native::std::StdMap__ushort__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_layoutengine_layer_layermanager
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LAYERS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: LcbResourceHandle"]
  pub const LCB_RESOURCE_HANDLE_OFFSET: usize = 784;
  #[doc = "source-name: LcbResourceHandle"]
  pub unsafe fn lcb_resource_handle(&self) -> *mut crate::native::client::system::resource::handle::ResourceHandle {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LCB_RESOURCE_HANDLE_OFFSET).cast())
  }
  #[doc = "source-name: LcbResourceHandle"]
  pub unsafe fn set_lcb_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::ResourceHandle
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LCB_RESOURCE_HANDLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: LevelId"]
  pub const LEVEL_ID_OFFSET: usize = 268;
  #[doc = "source-name: LevelId"]
  pub unsafe fn level_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LEVEL_ID_OFFSET).cast())
  }
  #[doc = "source-name: LevelId"]
  pub unsafe fn set_level_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LEVEL_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: LvbResourceHandle"]
  pub const LVB_RESOURCE_HANDLE_OFFSET: usize = 480;
  #[doc = "source-name: LvbResourceHandle"]
  pub unsafe fn lvb_resource_handle(&self) -> *mut crate::native::client::system::resource::handle::ResourceHandle {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LVB_RESOURCE_HANDLE_OFFSET).cast())
  }
  #[doc = "source-name: LvbResourceHandle"]
  pub unsafe fn set_lvb_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::ResourceHandle
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LVB_RESOURCE_HANDLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: OBSetManager"]
  pub const OB_SET_MANAGER_OFFSET: usize = 152;
  #[doc = "source-name: OBSetManager"]
  pub unsafe fn ob_set_manager(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OB_SET_MANAGER_OFFSET).cast())
  }
  #[doc = "source-name: OBSetManager"]
  pub unsafe fn set_ob_set_manager(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::OB_SET_MANAGER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: OutdoorAreaData"]
  pub const OUTDOOR_AREA_DATA_OFFSET: usize = 160;
  #[doc = "source-name: OutdoorAreaData"]
  pub unsafe fn outdoor_area_data(&self) -> *mut crate::native::client::layout_engine::OutdoorAreaLayoutData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OUTDOOR_AREA_DATA_OFFSET).cast())
  }
  #[doc = "source-name: OutdoorAreaData"]
  pub unsafe fn set_outdoor_area_data(
    &mut self,
    value: *mut crate::native::client::layout_engine::OutdoorAreaLayoutData
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::OUTDOOR_AREA_DATA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: OutdoorAreaDataUpdated"]
  pub const OUTDOOR_AREA_DATA_UPDATED_OFFSET: usize = 261;
  #[doc = "source-name: OutdoorAreaDataUpdated"]
  pub unsafe fn outdoor_area_data_updated(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::OUTDOOR_AREA_DATA_UPDATED_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: OutdoorAreaDataUpdated"]
  pub unsafe fn set_outdoor_area_data_updated(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::OUTDOOR_AREA_DATA_UPDATED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: OutdoorExteriorData"]
  pub const OUTDOOR_EXTERIOR_DATA_OFFSET: usize = 168;
  #[doc = "source-name: OutdoorExteriorData"]
  pub unsafe fn outdoor_exterior_data(&self) -> *mut crate::native::client::layout_engine::OutdoorExteriorLayoutData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OUTDOOR_EXTERIOR_DATA_OFFSET).cast())
  }
  #[doc = "source-name: OutdoorExteriorData"]
  pub unsafe fn set_outdoor_exterior_data(
    &mut self,
    value: *mut crate::native::client::layout_engine::OutdoorExteriorLayoutData
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::OUTDOOR_EXTERIOR_DATA_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: PVPData"]
  pub const PVP_DATA_OFFSET: usize = 232;
  #[doc = "source-name: PVPData"]
  pub unsafe fn pvp_data(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PVP_DATA_OFFSET).cast())
  }
  #[doc = "source-name: PVPData"]
  pub unsafe fn set_pvp_data(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PVP_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: ResourcePaths"]
  pub const RESOURCE_PATHS_OFFSET: usize = 448;
  #[doc = "source-name: ResourcePaths"]
  pub unsafe fn resource_paths(&self) -> crate::native::client::layout_engine::StringTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RESOURCE_PATHS_OFFSET).cast())
  }
  #[doc = "source-name: ResourcePaths"]
  pub unsafe fn set_resource_paths(&mut self, value: crate::native::client::layout_engine::StringTable) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RESOURCE_PATHS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: SkipAddingTerrainCollider"]
  pub const SKIP_ADDING_TERRAIN_COLLIDER_OFFSET: usize = 258;
  #[doc = "source-name: SkipAddingTerrainCollider"]
  pub unsafe fn skip_adding_terrain_collider(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SKIP_ADDING_TERRAIN_COLLIDER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SkipAddingTerrainCollider"]
  pub unsafe fn set_skip_adding_terrain_collider(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SKIP_ADDING_TERRAIN_COLLIDER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: StreamingManager"]
  pub const STREAMING_MANAGER_OFFSET: usize = 136;
  #[doc = "source-name: StreamingManager"]
  pub unsafe fn streaming_manager(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STREAMING_MANAGER_OFFSET).cast())
  }
  #[doc = "source-name: StreamingManager"]
  pub unsafe fn set_streaming_manager(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::STREAMING_MANAGER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: StreamingOriginType"]
  pub const STREAMING_ORIGIN_TYPE_OFFSET: usize = 272;
  #[doc = "source-name: StreamingOriginType"]
  pub unsafe fn streaming_origin_type(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STREAMING_ORIGIN_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: StreamingOriginType"]
  pub unsafe fn set_streaming_origin_type(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::STREAMING_ORIGIN_TYPE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: SvbResourceHandle"]
  pub const SVB_RESOURCE_HANDLE_OFFSET: usize = 776;
  #[doc = "source-name: SvbResourceHandle"]
  pub unsafe fn svb_resource_handle(&self) -> *mut crate::native::client::system::resource::handle::ResourceHandle {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SVB_RESOURCE_HANDLE_OFFSET).cast())
  }
  #[doc = "source-name: SvbResourceHandle"]
  pub unsafe fn set_svb_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::ResourceHandle
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SVB_RESOURCE_HANDLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: Terrains"]
  pub const TERRAINS_OFFSET: usize = 536;
  #[doc = "source-name: Terrains"]
  pub unsafe fn terrains(&self) -> crate::native::std::StdMap__uint__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_layoutengine_terrain_terrainmanager{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TERRAINS_OFFSET).cast())
  }
  #[doc = "source-name: Terrains"]
  pub unsafe fn set_terrains(
    &mut self,
    value: crate::native::std::StdMap__uint__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_layoutengine_terrain_terrainmanager
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TERRAINS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: TerritoryTypeId"]
  pub const TERRITORY_TYPE_ID_OFFSET: usize = 32;
  #[doc = "source-name: TerritoryTypeId"]
  pub unsafe fn territory_type_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TERRITORY_TYPE_ID_OFFSET).cast())
  }
  #[doc = "source-name: TerritoryTypeId"]
  pub unsafe fn set_territory_type_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TERRITORY_TYPE_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: Type"]
  pub const TYPE__OFFSET: usize = 28;
  #[doc = "source-name: Type"]
  pub unsafe fn type_(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TYPE__OFFSET).cast())
  }
  #[doc = "source-name: Type"]
  pub unsafe fn set_type_(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TYPE__OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: UwbResourceHandle"]
  pub const UWB_RESOURCE_HANDLE_OFFSET: usize = 792;
  #[doc = "source-name: UwbResourceHandle"]
  pub unsafe fn uwb_resource_handle(&self) -> *mut crate::native::client::system::resource::handle::ResourceHandle {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UWB_RESOURCE_HANDLE_OFFSET).cast())
  }
  #[doc = "source-name: UwbResourceHandle"]
  pub unsafe fn set_uwb_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::ResourceHandle
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UWB_RESOURCE_HANDLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::layout_engine::layout_manager_members::LayoutManagerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::layout_engine::layout_manager_members::LayoutManagerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: _activeFestivals"]
  pub const _ACTIVE_FESTIVALS_OFFSET: usize = 64;
  #[doc = "source-name: _activeFestivals"]
  pub unsafe fn _active_festivals(&self) -> [crate::native::client::game::game_main_members::Festival; 8] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ACTIVE_FESTIVALS_OFFSET).cast())
  }
  #[doc = "source-name: _activeFestivals"]
  pub unsafe fn set__active_festivals(&mut self, value: [crate::native::client::game::game_main_members::Festival; 8]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_ACTIVE_FESTIVALS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: _newFestivals"]
  pub const _NEW_FESTIVALS_OFFSET: usize = 96;
  #[doc = "source-name: _newFestivals"]
  pub unsafe fn _new_festivals(&self) -> [crate::native::client::game::game_main_members::Festival; 8] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_NEW_FESTIVALS_OFFSET).cast())
  }
  #[doc = "source-name: _newFestivals"]
  pub unsafe fn set__new_festivals(&mut self, value: [crate::native::client::game::game_main_members::Festival; 8]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_NEW_FESTIVALS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: IManagerBase.Id"]
  pub const BASE_I_MANAGER_BASE_ID_OFFSET: usize = 16;
  #[doc = "source-name: IManagerBase.Id"]
  pub unsafe fn base_i_manager_base_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_MANAGER_BASE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: IManagerBase.Owner"]
  pub const BASE_I_MANAGER_BASE_OWNER_OFFSET: usize = 8;
  #[doc = "source-name: IManagerBase.Owner"]
  pub unsafe fn base_i_manager_base_owner_ptr(&self) -> *const *mut crate::native::client::layout_engine::IManagerBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_MANAGER_BASE_OWNER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutManager {
  #[doc = "source-name: IManagerBase.VirtualTable"]
  pub const BASE_I_MANAGER_BASE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: IManagerBase.VirtualTable"]
  pub unsafe fn base_i_manager_base_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::layout_engine::i_manager_base_members::IManagerBaseVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_MANAGER_BASE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct OutdoorAreaLayoutData {
  pub __storage: [u8; 28800]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OutdoorAreaLayoutData {
  #[doc = "source-name: _plots"]
  pub const _PLOTS_OFFSET: usize = 496;
  #[doc = "source-name: _plots"]
  pub unsafe fn _plots(&self) -> [crate::native::client::layout_engine::OutdoorPlotLayoutData; 60] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_PLOTS_OFFSET).cast())
  }
  #[doc = "source-name: _plots"]
  pub unsafe fn set__plots(&mut self, value: [crate::native::client::layout_engine::OutdoorPlotLayoutData; 60]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_PLOTS_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct OutdoorExteriorLayoutData {
  #[doc = "source-name: _plots"]
  pub _plots: [crate::native::client::layout_engine::OutdoorPlotExteriorData; 60],
  #[doc = "source-name: LoadedCallback"]
  pub loaded_callback: u64,
  #[doc = "source-name: LoadedCallbackPlotIndex"]
  pub loaded_callback_plot_index: u32,
  pub __tail: [u8; 4]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OutdoorExteriorLayoutData {
  pub const LOADED_CALLBACK_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:uint)->void";
  pub const LOADED_CALLBACK_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct OutdoorPlotExteriorData {
  #[doc = "source-name: Size"]
  pub size: crate::native::client::game::PlotSize,
  #[doc = "source-name: _stainIds"]
  pub _stain_ids: [i8; 8],
  pub __pad_0: [u8; 1],
  #[doc = "source-name: _housingExteriorIds"]
  pub _housing_exterior_ids: [i16; 8],
  pub __tail: [u8; 14]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct OutdoorPlotFixtureData {
  #[doc = "source-name: FixtureId"]
  pub fixture_id: u16,
  #[doc = "source-name: StainId"]
  pub stain_id: u8,
  pub __tail: [u8; 37]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct OutdoorPlotLayoutData {
  pub __pad_0: [u8; 40],
  #[doc = "source-name: _fixture"]
  pub _fixture: [crate::native::client::layout_engine::OutdoorPlotFixtureData; 8],
  pub __pad_1: [u8; 40],
  #[doc = "source-name: EntrancePosition"]
  pub entrance_position: crate::native::interop::framework::Vector3,
  pub __tail: [u8; 52]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::LayoutManager {
  /// source-name: SetActiveFestivals
  /// Generated native callable for SetActiveFestivals.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_active_festivals_4d41291a8a<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    festivals: *mut crate::native::client::game::game_main_members::Festival
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4d41291a8a04>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::game::game_main_members::Festival
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, festivals) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::LayoutManager {
  /// source-name: SetOutdoorPlotExterior
  /// Generated native callable for SetOutdoorPlotExterior.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  /// Function-pointer values are nullable Win64 callbacks; callback code, state, userdata, and backing modules must remain valid for every later native use, including uses after registration returns.
  /// The caller must explicitly unregister and quiesce native retention before releasing callback resources; no automatic lifetime or unwind guarantee is provided.
  pub unsafe fn set_outdoor_plot_exterior_65673ebdf9<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    plot_index: i32,
    data: *mut crate::native::client::layout_engine::OutdoorPlotExteriorData,
    loaded_callback: Option<unsafe extern "win64" fn(u32) -> ()>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_65673ebdf905>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        i32,
        *mut crate::native::client::layout_engine::OutdoorPlotExteriorData,
        Option<unsafe extern "win64" fn(u32) -> ()>
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, plot_index, data, loaded_callback) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::OutdoorAreaLayoutData {
  /// source-name: SetFixture
  /// Generated native callable for SetFixture.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_fixture_d3df26f5d7<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    plot: u32,
    part: u32,
    fixture_id: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d3df26f5d7f7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u32, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, plot, part, fixture_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::OutdoorAreaLayoutData {
  /// source-name: SetFixtureStain
  /// Generated native callable for SetFixtureStain.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_fixture_stain_e8e747497b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    plot: u32,
    part: u32,
    stain: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e8e747497b17>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u32, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, plot, part, stain) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::OutdoorPlotLayoutData {
  /// source-name: SetFixture
  /// Generated native callable for SetFixture.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_fixture_2abfd10aed<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    part: u32,
    fixture: u32,
    a4: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2abfd10aed6f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u32, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, part, fixture, a4) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::OutdoorPlotLayoutData {
  /// source-name: SetFixtureStain
  /// Generated native callable for SetFixtureStain.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_fixture_stain_1e66039098<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    part: u32,
    stain: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_1e6603909881>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, part, stain) });
    }
  }
}