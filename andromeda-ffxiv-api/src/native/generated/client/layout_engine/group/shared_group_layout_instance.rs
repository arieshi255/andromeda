// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SharedGroupLayoutInstance {
  pub __storage: [u8; 416]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SharedGroupLayoutInstance {
  #[doc = "source-name: ActionController1"]
  pub const ACTION_CONTROLLER1_OFFSET: usize = 272;
  #[doc = "source-name: ActionController1"]
  pub unsafe fn action_controller1(&self) -> *mut crate::native::client::layout_engine::group::SGActionController {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTION_CONTROLLER1_OFFSET).cast())
  }
  #[doc = "source-name: ActionController1"]
  pub unsafe fn set_action_controller1(
    &mut self,
    value: *mut crate::native::client::layout_engine::group::SGActionController
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ACTION_CONTROLLER1_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SharedGroupLayoutInstance {
  #[doc = "source-name: ActionController2"]
  pub const ACTION_CONTROLLER2_OFFSET: usize = 280;
  #[doc = "source-name: ActionController2"]
  pub unsafe fn action_controller2(&self) -> *mut crate::native::client::layout_engine::group::SGActionController {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTION_CONTROLLER2_OFFSET).cast())
  }
  #[doc = "source-name: ActionController2"]
  pub unsafe fn set_action_controller2(
    &mut self,
    value: *mut crate::native::client::layout_engine::group::SGActionController
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ACTION_CONTROLLER2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SharedGroupLayoutInstance {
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
impl SharedGroupLayoutInstance {
  #[doc = "source-name: Instances"]
  pub const INSTANCES_OFFSET: usize = 128;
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
impl SharedGroupLayoutInstance {
  #[doc = "source-name: PlayingTimelineIndex"]
  pub const PLAYING_TIMELINE_INDEX_OFFSET: usize = 365;
  #[doc = "source-name: PlayingTimelineIndex"]
  pub unsafe fn playing_timeline_index(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PLAYING_TIMELINE_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: PlayingTimelineIndex"]
  pub unsafe fn set_playing_timeline_index(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PLAYING_TIMELINE_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SharedGroupLayoutInstance {
  #[doc = "source-name: PrefabFlags1"]
  pub const PREFAB_FLAGS1_OFFSET: usize = 288;
  #[doc = "source-name: PrefabFlags1"]
  pub unsafe fn prefab_flags1(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PREFAB_FLAGS1_OFFSET).cast())
  }
  #[doc = "source-name: PrefabFlags1"]
  pub unsafe fn set_prefab_flags1(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PREFAB_FLAGS1_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SharedGroupLayoutInstance {
  #[doc = "source-name: PrefabFlags2"]
  pub const PREFAB_FLAGS2_OFFSET: usize = 300;
  #[doc = "source-name: PrefabFlags2"]
  pub unsafe fn prefab_flags2(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PREFAB_FLAGS2_OFFSET).cast())
  }
  #[doc = "source-name: PrefabFlags2"]
  pub unsafe fn set_prefab_flags2(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PREFAB_FLAGS2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SharedGroupLayoutInstance {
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
impl SharedGroupLayoutInstance {
  #[doc = "source-name: ResourceHandle"]
  pub const RESOURCE_HANDLE_OFFSET: usize = 56;
  #[doc = "source-name: ResourceHandle"]
  pub unsafe fn resource_handle(&self) -> *mut crate::native::client::system::resource::handle::ResourceHandle {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RESOURCE_HANDLE_OFFSET).cast())
  }
  #[doc = "source-name: ResourceHandle"]
  pub unsafe fn set_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::ResourceHandle
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RESOURCE_HANDLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SharedGroupLayoutInstance {
  #[doc = "source-name: StainInfo"]
  pub const STAIN_INFO_OFFSET: usize = 248;
  #[doc = "source-name: StainInfo"]
  pub unsafe fn stain_info(&self) -> *mut crate::native::client::layout_engine::group::SharedGroupStainInfo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STAIN_INFO_OFFSET).cast())
  }
  #[doc = "source-name: StainInfo"]
  pub unsafe fn set_stain_info(
    &mut self,
    value: *mut crate::native::client::layout_engine::group::SharedGroupStainInfo
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STAIN_INFO_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SharedGroupLayoutInstance {
  #[doc = "source-name: TimeLineContainer"]
  pub const TIME_LINE_CONTAINER_OFFSET: usize = 208;
  #[doc = "source-name: TimeLineContainer"]
  pub unsafe fn time_line_container(&self) -> crate::native::client::layout_engine::group::TimeLineContainer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TIME_LINE_CONTAINER_OFFSET).cast())
  }
  #[doc = "source-name: TimeLineContainer"]
  pub unsafe fn set_time_line_container(
    &mut self,
    value: crate::native::client::layout_engine::group::TimeLineContainer
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TIME_LINE_CONTAINER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SharedGroupLayoutInstance {
  #[doc = "source-name: TimelineObject"]
  pub const TIMELINE_OBJECT_OFFSET: usize = 64;
  #[doc = "source-name: TimelineObject"]
  pub unsafe fn timeline_object(
    &self
  ) -> *mut crate::native::client::system::scheduler::instance::LayoutSharedGroupObject {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TIMELINE_OBJECT_OFFSET).cast())
  }
  #[doc = "source-name: TimelineObject"]
  pub unsafe fn set_timeline_object(
    &mut self,
    value: *mut crate::native::client::system::scheduler::instance::LayoutSharedGroupObject
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TIMELINE_OBJECT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SharedGroupLayoutInstance {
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
impl SharedGroupLayoutInstance {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SharedGroupLayoutInstance {
  #[doc = "source-name: _timelineIndices"]
  pub const _TIMELINE_INDICES_OFFSET: usize = 340;
  #[doc = "source-name: _timelineIndices"]
  pub unsafe fn _timeline_indices(&self) -> [u8; 16] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_TIMELINE_INDICES_OFFSET).cast())
  }
  #[doc = "source-name: _timelineIndices"]
  pub unsafe fn set__timeline_indices(&mut self, value: [u8; 16]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_TIMELINE_INDICES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SharedGroupLayoutInstance {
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
impl SharedGroupLayoutInstance {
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
impl SharedGroupLayoutInstance {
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
impl SharedGroupLayoutInstance {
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
impl SharedGroupLayoutInstance {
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
impl SharedGroupLayoutInstance {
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
impl SharedGroupLayoutInstance {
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
impl SharedGroupLayoutInstance {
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
impl SharedGroupLayoutInstance {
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
impl SharedGroupLayoutInstance {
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
impl SharedGroupLayoutInstance {
  #[doc = "source-name: ResourceEventListener.VirtualTable"]
  pub const BASE_RESOURCE_EVENT_LISTENER_VIRTUAL_TABLE_OFFSET: usize = 48;
  #[doc = "source-name: ResourceEventListener.VirtualTable"]  pub unsafe fn base_resource_event_listener_virtual_table_ptr(&self) -> *const *mut crate::native::client::system::resource::resource_event_listener_members::ResourceEventListenerVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_RESOURCE_EVENT_LISTENER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SharedGroupStainFlags(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SharedGroupStainFlags {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SharedGroupStainFlags {
  #[doc = "source-name: StainModified"]
  pub const STAIN_MODIFIED: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SharedGroupStainFlags {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SharedGroupStainInfo {
  pub __pad_0: [u8; 1],
  #[doc = "source-name: DefaultStainIndex"]
  pub default_stain_index: u8,
  #[doc = "source-name: ChosenStainIndex"]
  pub chosen_stain_index: u8,
  pub __pad_1: [u8; 21],
  #[doc = "source-name: ChildNodeContainer"]
  pub child_node_container: crate::native::client::layout_engine::node::ChildNodeContainer,
  pub __pad_2: [u8; 132],
  #[doc = "source-name: Flags"]
  pub flags: crate::native::client::layout_engine::group::SharedGroupStainFlags,
  pub __tail: [u8; 24]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::group::SharedGroupLayoutInstance {
  /// source-name: GetObjectStainColorByIndex
  /// Generated native callable for GetObjectStainColorByIndex.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_object_stain_color_by_index_ce2d6c95a1<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    stain_index: u8
  ) -> Result<*mut crate::native::client::graphics::ByteColor, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ce2d6c95a145>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(u8) -> *mut crate::native::client::graphics::ByteColor =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(stain_index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::group::SharedGroupLayoutInstance {
  /// source-name: InitAnimationHandlers
  /// Generated native callable for InitAnimationHandlers.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn init_animation_handlers_f51cd65637<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    file_data: *mut core::ffi::c_void
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f51cd6563717>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut core::ffi::c_void) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, file_data) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::group::SharedGroupLayoutInstance {
  /// source-name: InitTimelines
  /// Generated native callable for InitTimelines.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn init_timelines_ade5b90218<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    file_data: *mut core::ffi::c_void
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ade5b90218d6>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut core::ffi::c_void) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, file_data) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::group::SharedGroupLayoutInstance {
  /// source-name: IsTimelineIndexValid
  /// Generated native callable for IsTimelineIndexValid.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_timeline_index_valid_3b5c4725bc<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: u32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_3b5c4725bc31>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::group::SharedGroupLayoutInstance {
  /// source-name: IsTimelinePlaying
  /// Generated native callable for IsTimelinePlaying.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_timeline_playing_4f193928b9<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: u32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4f193928b946>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::group::SharedGroupLayoutInstance {
  /// source-name: PlayTimeline
  /// Generated native callable for PlayTimeline.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn play_timeline_205121d71c<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: u32,
    a1: u32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_205121d71cde>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index, a1) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::group::SharedGroupLayoutInstance {
  /// source-name: ReapplyStain
  /// Generated native callable for ReapplyStain.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn reapply_stain_07a8f9fa65<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_07a8f9fa658a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::group::SharedGroupLayoutInstance {
  /// source-name: StopTimeline
  /// Generated native callable for StopTimeline.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn stop_timeline_0b50314c8f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: u32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0b50314c8f59>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index) });
    }
  }
}