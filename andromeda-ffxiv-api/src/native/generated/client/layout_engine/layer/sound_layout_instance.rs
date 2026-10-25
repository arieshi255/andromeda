// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SoundLayoutInstance {
  pub __storage: [u8; 224]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundLayoutInstance {
  #[doc = "source-name: Handle"]
  pub const HANDLE_OFFSET: usize = 72;
  #[doc = "source-name: Handle"]
  pub unsafe fn handle(&self) -> *mut crate::native::client::system::resource::handle::ResourceHandle {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HANDLE_OFFSET).cast())
  }
  #[doc = "source-name: Handle"]
  pub unsafe fn set_handle(&mut self, value: *mut crate::native::client::system::resource::handle::ResourceHandle) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HANDLE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundLayoutInstance {
  #[doc = "source-name: ILayoutInstance"]
  pub const I_LAYOUT_INSTANCE_OFFSET: usize = 0;
  #[doc = "source-name: ILayoutInstance"]
  pub unsafe fn i_layout_instance(&self) -> crate::native::client::layout_engine::ILayoutInstance {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::I_LAYOUT_INSTANCE_OFFSET).cast())
  }
  #[doc = "source-name: ILayoutInstance"]
  pub unsafe fn set_i_layout_instance(&mut self, value: crate::native::client::layout_engine::ILayoutInstance) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::I_LAYOUT_INSTANCE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundLayoutInstance {
  #[doc = "source-name: Instances"]
  pub const INSTANCES_OFFSET: usize = 176;
  #[doc = "source-name: Instances"]
  pub unsafe fn instances(&self) -> crate::native::client::layout_engine::node::ChildNodeContainer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INSTANCES_OFFSET).cast())
  }
  #[doc = "source-name: Instances"]
  pub unsafe fn set_instances(&mut self, value: crate::native::client::layout_engine::node::ChildNodeContainer) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::INSTANCES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundLayoutInstance {
  #[doc = "source-name: PathCrc"]
  pub const PATH_CRC_OFFSET: usize = 64;
  #[doc = "source-name: PathCrc"]
  pub unsafe fn path_crc(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PATH_CRC_OFFSET).cast())
  }
  #[doc = "source-name: PathCrc"]
  pub unsafe fn set_path_crc(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PATH_CRC_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundLayoutInstance {
  #[doc = "source-name: QuantizedTransform"]
  pub const QUANTIZED_TRANSFORM_OFFSET: usize = 128;
  #[doc = "source-name: QuantizedTransform"]
  pub unsafe fn quantized_transform(&self) -> crate::native::common::math::QuantizedTransform {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::QUANTIZED_TRANSFORM_OFFSET).cast())
  }
  #[doc = "source-name: QuantizedTransform"]
  pub unsafe fn set_quantized_transform(&mut self, value: crate::native::common::math::QuantizedTransform) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::QUANTIZED_TRANSFORM_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundLayoutInstance {
  #[doc = "source-name: ResourceEventListener"]
  pub const RESOURCE_EVENT_LISTENER_OFFSET: usize = 48;
  #[doc = "source-name: ResourceEventListener"]
  pub unsafe fn resource_event_listener(&self) -> crate::native::client::system::resource::ResourceEventListener {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RESOURCE_EVENT_LISTENER_OFFSET).cast())
  }
  #[doc = "source-name: ResourceEventListener"]
  pub unsafe fn set_resource_event_listener(
    &mut self,
    value: crate::native::client::system::resource::ResourceEventListener
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RESOURCE_EVENT_LISTENER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundLayoutInstance {
  #[doc = "source-name: ResourceHandle"]
  pub const RESOURCE_HANDLE_OFFSET: usize = 72;
  #[doc = "source-name: ResourceHandle"]
  pub unsafe fn resource_handle(&self) -> *mut crate::native::client::system::resource::handle::SoundResourceHandle {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RESOURCE_HANDLE_OFFSET).cast())
  }
  #[doc = "source-name: ResourceHandle"]
  pub unsafe fn set_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::SoundResourceHandle
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RESOURCE_HANDLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundLayoutInstance {
  #[doc = "source-name: Rotation"]
  pub const ROTATION_OFFSET: usize = 96;
  #[doc = "source-name: Rotation"]
  pub unsafe fn rotation(&self) -> crate::native::interop::framework::Quaternion {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ROTATION_OFFSET).cast())
  }
  #[doc = "source-name: Rotation"]
  pub unsafe fn set_rotation(&mut self, value: crate::native::interop::framework::Quaternion) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ROTATION_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundLayoutInstance {
  #[doc = "source-name: Scale"]
  pub const SCALE_OFFSET: usize = 112;
  #[doc = "source-name: Scale"]
  pub unsafe fn scale(&self) -> crate::native::interop::framework::Vector3 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCALE_OFFSET).cast())
  }
  #[doc = "source-name: Scale"]
  pub unsafe fn set_scale(&mut self, value: crate::native::interop::framework::Vector3) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SCALE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundLayoutInstance {
  #[doc = "source-name: SoundData"]
  pub const SOUND_DATA_OFFSET: usize = 56;
  #[doc = "source-name: SoundData"]
  pub unsafe fn sound_data(&self) -> *mut crate::native::client::sound::SoundData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SOUND_DATA_OFFSET).cast())
  }
  #[doc = "source-name: SoundData"]
  pub unsafe fn set_sound_data(&mut self, value: *mut crate::native::client::sound::SoundData) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SOUND_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundLayoutInstance {
  #[doc = "source-name: SoundDataSize"]
  pub const SOUND_DATA_SIZE_OFFSET: usize = 160;
  #[doc = "source-name: SoundDataSize"]
  pub unsafe fn sound_data_size(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SOUND_DATA_SIZE_OFFSET).cast())
  }
  #[doc = "source-name: SoundDataSize"]
  pub unsafe fn set_sound_data_size(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SOUND_DATA_SIZE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundLayoutInstance {
  #[doc = "source-name: SoundLayoutOptions"]
  pub const SOUND_LAYOUT_OPTIONS_OFFSET: usize = 152;
  #[doc = "source-name: SoundLayoutOptions"]
  pub unsafe fn sound_layout_options(&self) -> *mut crate::native::client::sound::SoundLayoutOptions {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SOUND_LAYOUT_OPTIONS_OFFSET).cast())
  }
  #[doc = "source-name: SoundLayoutOptions"]
  pub unsafe fn set_sound_layout_options(&mut self, value: *mut crate::native::client::sound::SoundLayoutOptions) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SOUND_LAYOUT_OPTIONS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundLayoutInstance {
  #[doc = "source-name: Transform"]
  pub const TRANSFORM_OFFSET: usize = 80;
  #[doc = "source-name: Transform"]
  pub unsafe fn transform(&self) -> crate::native::client::layout_engine::Transform {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TRANSFORM_OFFSET).cast())
  }
  #[doc = "source-name: Transform"]
  pub unsafe fn set_transform(&mut self, value: crate::native::client::layout_engine::Transform) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TRANSFORM_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundLayoutInstance {
  #[doc = "source-name: Translation"]
  pub const TRANSLATION_OFFSET: usize = 80;
  #[doc = "source-name: Translation"]
  pub unsafe fn translation(&self) -> crate::native::interop::framework::Vector3 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TRANSLATION_OFFSET).cast())
  }
  #[doc = "source-name: Translation"]
  pub unsafe fn set_translation(&mut self, value: crate::native::interop::framework::Vector3) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TRANSLATION_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundLayoutInstance {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundLayoutInstance {
  #[doc = "source-name: ILayoutInstance.Flags1"]
  pub const BASE_I_LAYOUT_INSTANCE_FLAGS1_OFFSET: usize = 41;
  #[doc = "source-name: ILayoutInstance.Flags1"]
  pub unsafe fn base_i_layout_instance_flags1_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_LAYOUT_INSTANCE_FLAGS1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundLayoutInstance {
  #[doc = "source-name: ILayoutInstance.Flags2"]
  pub const BASE_I_LAYOUT_INSTANCE_FLAGS2_OFFSET: usize = 42;
  #[doc = "source-name: ILayoutInstance.Flags2"]
  pub unsafe fn base_i_layout_instance_flags2_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_LAYOUT_INSTANCE_FLAGS2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundLayoutInstance {
  #[doc = "source-name: ILayoutInstance.Flags3"]
  pub const BASE_I_LAYOUT_INSTANCE_FLAGS3_OFFSET: usize = 43;
  #[doc = "source-name: ILayoutInstance.Flags3"]
  pub unsafe fn base_i_layout_instance_flags3_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_LAYOUT_INSTANCE_FLAGS3_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundLayoutInstance {
  #[doc = "source-name: ILayoutInstance.Id"]
  pub const BASE_I_LAYOUT_INSTANCE_ID_OFFSET: usize = 24;
  #[doc = "source-name: ILayoutInstance.Id"]
  pub unsafe fn base_i_layout_instance_id_ptr(
    &self
  ) -> *const crate::native::client::layout_engine::i_layout_instance_members::Identifier {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_LAYOUT_INSTANCE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundLayoutInstance {
  #[doc = "source-name: ILayoutInstance.IndexInPool"]
  pub const BASE_I_LAYOUT_INSTANCE_INDEX_IN_POOL_OFFSET: usize = 36;
  #[doc = "source-name: ILayoutInstance.IndexInPool"]
  pub unsafe fn base_i_layout_instance_index_in_pool_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_LAYOUT_INSTANCE_INDEX_IN_POOL_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundLayoutInstance {
  #[doc = "source-name: ILayoutInstance.IndexInPrefab"]
  pub const BASE_I_LAYOUT_INSTANCE_INDEX_IN_PREFAB_OFFSET: usize = 40;
  #[doc = "source-name: ILayoutInstance.IndexInPrefab"]
  pub unsafe fn base_i_layout_instance_index_in_prefab_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_LAYOUT_INSTANCE_INDEX_IN_PREFAB_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundLayoutInstance {
  #[doc = "source-name: ILayoutInstance.Layer"]
  pub const BASE_I_LAYOUT_INSTANCE_LAYER_OFFSET: usize = 8;
  #[doc = "source-name: ILayoutInstance.Layer"]
  pub unsafe fn base_i_layout_instance_layer_ptr(
    &self
  ) -> *const *mut crate::native::client::layout_engine::layer::LayerManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_LAYOUT_INSTANCE_LAYER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundLayoutInstance {
  #[doc = "source-name: ILayoutInstance.Layout"]
  pub const BASE_I_LAYOUT_INSTANCE_LAYOUT_OFFSET: usize = 16;
  #[doc = "source-name: ILayoutInstance.Layout"]
  pub unsafe fn base_i_layout_instance_layout_ptr(
    &self
  ) -> *const *mut crate::native::client::layout_engine::LayoutManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_LAYOUT_INSTANCE_LAYOUT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundLayoutInstance {
  #[doc = "source-name: ILayoutInstance.SubId"]
  pub const BASE_I_LAYOUT_INSTANCE_SUB_ID_OFFSET: usize = 32;
  #[doc = "source-name: ILayoutInstance.SubId"]
  pub unsafe fn base_i_layout_instance_sub_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_LAYOUT_INSTANCE_SUB_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundLayoutInstance {
  #[doc = "source-name: ILayoutInstance.VirtualTable"]
  pub const BASE_I_LAYOUT_INSTANCE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ILayoutInstance.VirtualTable"]
  pub unsafe fn base_i_layout_instance_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_LAYOUT_INSTANCE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundLayoutInstance {
  #[doc = "source-name: ResourceEventListener.VirtualTable"]
  pub const BASE_RESOURCE_EVENT_LISTENER_VIRTUAL_TABLE_OFFSET: usize = 48;
  #[doc = "source-name: ResourceEventListener.VirtualTable"]  pub unsafe fn base_resource_event_listener_virtual_table_ptr(&self) -> *const *mut crate::native::client::system::resource::resource_event_listener_members::ResourceEventListenerVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_RESOURCE_EVENT_LISTENER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
