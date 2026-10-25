// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LayerManager {
  pub __storage: [u8; 56]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayerManager {
  #[doc = "source-name: FestivalId"]
  pub const FESTIVAL_ID_OFFSET: usize = 26;
  #[doc = "source-name: FestivalId"]
  pub unsafe fn festival_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FESTIVAL_ID_OFFSET).cast())
  }
  #[doc = "source-name: FestivalId"]
  pub unsafe fn set_festival_id(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FESTIVAL_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayerManager {
  #[doc = "source-name: FestivalSubId"]
  pub const FESTIVAL_SUB_ID_OFFSET: usize = 28;
  #[doc = "source-name: FestivalSubId"]
  pub unsafe fn festival_sub_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FESTIVAL_SUB_ID_OFFSET).cast())
  }
  #[doc = "source-name: FestivalSubId"]
  pub unsafe fn set_festival_sub_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FESTIVAL_SUB_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayerManager {
  #[doc = "source-name: Flags"]
  pub const FLAGS_OFFSET: usize = 30;
  #[doc = "source-name: Flags"]
  pub unsafe fn flags(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: Flags"]
  pub unsafe fn set_flags(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayerManager {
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
impl LayerManager {
  #[doc = "source-name: Instances"]
  pub const INSTANCES_OFFSET: usize = 40;
  #[doc = "source-name: Instances"]
  pub unsafe fn instances(&self) -> crate::native::std::StdMap__uint__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_layoutengine_ilayoutinstance{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INSTANCES_OFFSET).cast())
  }
  #[doc = "source-name: Instances"]
  pub unsafe fn set_instances(
    &mut self,
    value: crate::native::std::StdMap__uint__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_layoutengine_ilayoutinstance
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::INSTANCES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayerManager {
  #[doc = "source-name: LayerGroupId"]
  pub const LAYER_GROUP_ID_OFFSET: usize = 24;
  #[doc = "source-name: LayerGroupId"]
  pub unsafe fn layer_group_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LAYER_GROUP_ID_OFFSET).cast())
  }
  #[doc = "source-name: LayerGroupId"]
  pub unsafe fn set_layer_group_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LAYER_GROUP_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayerManager {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::layout_engine::layer::layer_manager_members::LayerManagerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::layout_engine::layer::layer_manager_members::LayerManagerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayerManager {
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
impl LayerManager {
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
impl LayerManager {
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
impl crate::native::client::layout_engine::layer::LayerManager {
  /// source-name: CreateTimelineInstance
  /// Generated native callable for CreateTimelineInstance.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn create_timeline_instance_7d0fc193b8<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    group: *mut crate::native::client::layout_engine::group::SharedGroupLayoutInstance,
    instance_key: i32,
    sub_id: i32,
    a5: u8,
    a6: u8,
    file_data: *mut crate::native::client::layout_engine::FileSceneTimeline,
    timeline_obj: *mut crate::native::client::system::scheduler::instance::LayoutSharedGroupObject
  ) -> Result<*mut crate::native::client::layout_engine::group::TimeLineLayoutInstance, crate::native::support::CallError>
  {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7d0fc193b858>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut crate::native::client::layout_engine::group::SharedGroupLayoutInstance, i32, i32, u8, u8, *mut crate::native::client::layout_engine::FileSceneTimeline, *mut crate::native::client::system::scheduler::instance::LayoutSharedGroupObject) -> *mut crate::native::client::layout_engine::group::TimeLineLayoutInstance = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          group,
          instance_key,
          sub_id,
          a5,
          a6,
          file_data,
          timeline_obj
        )
      });
    }
  }
}