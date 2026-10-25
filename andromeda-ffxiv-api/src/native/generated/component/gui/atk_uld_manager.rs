// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct AtkLoadState(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkLoadState {
  #[doc = "source-name: LoadError"]
  pub const LOAD_ERROR: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkLoadState {
  #[doc = "source-name: Loaded"]
  pub const LOADED: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkLoadState {
  #[doc = "source-name: ResourceLoading"]
  pub const RESOURCE_LOADING: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkLoadState {
  #[doc = "source-name: TexturesLoading"]
  pub const TEXTURES_LOADING: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkLoadState {
  #[doc = "source-name: Unloaded"]
  pub const UNLOADED: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkLoadState {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkUldManager {
    #[doc = "source-name: Assets"]
    pub assets: *mut crate::native::component::gui::AtkUldAsset,
    #[doc = "source-name: PartsList"]
    pub parts_list: *mut crate::native::component::gui::AtkUldPartsList,
    #[doc = "source-name: Objects"]
    pub objects: *mut crate::native::component::gui::AtkUldObjectInfo,
    #[doc = "source-name: ComponentData"]
    pub component_data: *mut crate::native::component::gui::AtkUldComponentDataBase,
    #[doc = "source-name: AssetCount"]
    pub asset_count: u16,
    #[doc = "source-name: PartsListCount"]
    pub parts_list_count: u16,
    #[doc = "source-name: ObjectCount"]
    pub object_count: u16,
    #[doc = "source-name: DuplicateObjectCount"]
    pub duplicate_object_count: u16,
    #[doc = "source-name: UldResourceHandle"]
    pub uld_resource_handle: *mut crate::native::client::system::resource::handle::ResourceHandle,
    #[doc = "source-name: DuplicateNodeInfoList"]
    pub duplicate_node_info_list: *mut crate::native::component::gui::atk_uld_manager_members::DuplicateNodeInfo,
    #[doc = "source-name: TimelineManager"]
    pub timeline_manager: *mut crate::native::component::gui::AtkTimelineManager,
    #[doc = "source-name: DrawOrderIndex"]
    pub draw_order_index: u16,
    #[doc = "source-name: NodeListCount"]
    pub node_list_count: u16,
    pub __pad_0: [u8; 4],
    #[doc = "source-name: ResourceRendererManager"]
    pub resource_renderer_manager: *mut crate::native::component::gui::AtkResourceRendererManager,
    #[doc = "source-name: NodeList"]
    pub node_list: *mut *mut crate::native::component::gui::AtkResNode,
    #[doc = "source-name: DuplicateObjectsList"]
    pub duplicate_objects_list: crate::native::std::StdLinkedList__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkuldmanager_duplicateobjectlist,
    #[doc = "source-name: ClipBounds"]
    pub clip_bounds: *mut crate::native::common::math::Bounds,
    #[doc = "source-name: RootNode"]
    pub root_node: *mut crate::native::component::gui::AtkResNode,
    #[doc = "source-name: RootNodeWidth"]
    pub root_node_width: u16,
    #[doc = "source-name: RootNodeHeight"]
    pub root_node_height: u16,
    #[doc = "source-name: NodeListSize"]
    pub node_list_size: u16,
    #[doc = "source-name: ResourceFlags"]
    pub resource_flags: crate::native::component::gui::AtkUldManagerResourceFlag,
    pub __pad_1: [u8; 1],
    #[doc = "source-name: BaseType"]
    pub base_type: crate::native::component::gui::AtkUldManagerBaseType,
    #[doc = "source-name: LoadedState"]
    pub loaded_state: crate::native::component::gui::AtkLoadState,
    pub __tail: [u8; 6],
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct AtkUldManagerBaseType(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUldManagerBaseType {
  #[doc = "source-name: Component"]
  pub const COMPONENT: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUldManagerBaseType {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUldManagerBaseType {
  #[doc = "source-name: Widget"]
  pub const WIDGET: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUldManagerBaseType {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct AtkUldManagerResourceFlag(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUldManagerResourceFlag {
  #[doc = "source-name: ArraysAllocated"]
  pub const ARRAYS_ALLOCATED: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUldManagerResourceFlag {
  #[doc = "source-name: AssetsHaveThemeSupport"]
  pub const ASSETS_HAVE_THEME_SUPPORT: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUldManagerResourceFlag {
  #[doc = "source-name: ClippedDraw"]
  pub const CLIPPED_DRAW: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUldManagerResourceFlag {
  #[doc = "source-name: ContainsClippingMaskNode"]
  pub const CONTAINS_CLIPPING_MASK_NODE: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUldManagerResourceFlag {
  #[doc = "source-name: Initialized"]
  pub const INITIALIZED: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUldManagerResourceFlag {
  #[doc = "source-name: KeepUldResourceHandle"]
  pub const KEEP_ULD_RESOURCE_HANDLE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUldManagerResourceFlag {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUldManagerResourceFlag {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ComponentType(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComponentType {
  #[doc = "source-name: Base"]
  pub const BASE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComponentType {
  #[doc = "source-name: Button"]
  pub const BUTTON: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComponentType {
  #[doc = "source-name: CheckBox"]
  pub const CHECK_BOX: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComponentType {
  #[doc = "source-name: DragDrop"]
  pub const DRAG_DROP: Self = Self(17);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComponentType {
  #[doc = "source-name: DropDownList"]
  pub const DROP_DOWN_LIST: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComponentType {
  #[doc = "source-name: GaugeBar"]
  pub const GAUGE_BAR: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComponentType {
  #[doc = "source-name: GuildLeveCard"]
  pub const GUILD_LEVE_CARD: Self = Self(18);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComponentType {
  #[doc = "source-name: HoldButton"]
  pub const HOLD_BUTTON: Self = Self(24);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComponentType {
  #[doc = "source-name: Icon"]
  pub const ICON: Self = Self(15);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComponentType {
  #[doc = "source-name: IconText"]
  pub const ICON_TEXT: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComponentType {
  #[doc = "source-name: JournalCanvas"]
  pub const JOURNAL_CANVAS: Self = Self(20);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComponentType {
  #[doc = "source-name: List"]
  pub const LIST: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComponentType {
  #[doc = "source-name: ListItemRenderer"]
  pub const LIST_ITEM_RENDERER: Self = Self(14);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComponentType {
  #[doc = "source-name: Map"]
  pub const MAP: Self = Self(22);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComponentType {
  #[doc = "source-name: Multipurpose"]
  pub const MULTIPURPOSE: Self = Self(21);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComponentType {
  #[doc = "source-name: NumericInput"]
  pub const NUMERIC_INPUT: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComponentType {
  #[doc = "source-name: Portrait"]
  pub const PORTRAIT: Self = Self(25);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComponentType {
  #[doc = "source-name: Preview"]
  pub const PREVIEW: Self = Self(23);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComponentType {
  #[doc = "source-name: RadioButton"]
  pub const RADIO_BUTTON: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComponentType {
  #[doc = "source-name: ScrollBar"]
  pub const SCROLL_BAR: Self = Self(13);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComponentType {
  #[doc = "source-name: Slider"]
  pub const SLIDER: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComponentType {
  #[doc = "source-name: Tab"]
  pub const TAB: Self = Self(11);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComponentType {
  #[doc = "source-name: TextInput"]
  pub const TEXT_INPUT: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComponentType {
  #[doc = "source-name: TextNineGrid"]
  pub const TEXT_NINE_GRID: Self = Self(19);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComponentType {
  #[doc = "source-name: TreeList"]
  pub const TREE_LIST: Self = Self(12);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComponentType {
  #[doc = "source-name: Window"]
  pub const WINDOW: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComponentType {
  #[doc = "source-name: XBMContentStageEventMap"]
  pub const XBM_CONTENT_STAGE_EVENT_MAP: Self = Self(27);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComponentType {
  #[doc = "source-name: XBMItem"]
  pub const XBM_ITEM: Self = Self(26);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComponentType {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct NodeType(pub u16);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NodeType {
  #[doc = "source-name: ClippingMask"]
  pub const CLIPPING_MASK: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NodeType {
  #[doc = "source-name: Collision"]
  pub const COLLISION: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NodeType {
  #[doc = "source-name: Component"]
  pub const COMPONENT: Self = Self(10000);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NodeType {
  #[doc = "source-name: Counter"]
  pub const COUNTER: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NodeType {
  #[doc = "source-name: Image"]
  pub const IMAGE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NodeType {
  #[doc = "source-name: NineGrid"]
  pub const NINE_GRID: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NodeType {
  #[doc = "source-name: Res"]
  pub const RES: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NodeType {
  #[doc = "source-name: Text"]
  pub const TEXT: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NodeType {
  pub const fn from_raw(value: u16) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u16 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUldManager {
  /// source-name: BindTimeline
  /// Generated native callable for BindTimeline.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn bind_timeline_426b20138a<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    uld_resource_offset: *mut u8,
    objects: *mut crate::native::component::gui::AtkUldObjectInfo,
    node_data: *mut u8,
    atk_time_line_manager: *mut crate::native::component::gui::AtkTimelineManager
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_426b20138afe>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut u8,
        *mut crate::native::component::gui::AtkUldObjectInfo,
        *mut u8,
        *mut crate::native::component::gui::AtkTimelineManager
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          uld_resource_offset,
          objects,
          node_data,
          atk_time_line_manager
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUldManager {
  /// source-name: CreateAtkComponent
  /// Generated native callable for CreateAtkComponent.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn create_atk_component_c9a6b2b9ac<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    type_: u32
  ) -> Result<*mut crate::native::component::gui::AtkComponentBase, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c9a6b2b9acad>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32
      )
        -> *mut crate::native::component::gui::AtkComponentBase =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, type_) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUldManager {
  /// source-name: CreateAtkNode
  /// Generated native callable for CreateAtkNode.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn create_atk_node_954406bbb8<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    type_: u32
  ) -> Result<*mut crate::native::component::gui::AtkResNode, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_954406bbb808>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32
      ) -> *mut crate::native::component::gui::AtkResNode = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, type_) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUldManager {
  /// source-name: DuplicateComponentNode
  /// Generated native callable for DuplicateComponentNode.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn duplicate_component_node_936b2d2e5e<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    component_node_id: u32,
    duplicate_count: u32,
    node_id_offset: u32
  ) -> Result<*mut crate::native::component::gui::AtkResNode, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_936b2d2e5eec>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32,
        u32,
        u32
      ) -> *mut crate::native::component::gui::AtkResNode = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(__andromeda_receiver, component_node_id, duplicate_count, node_id_offset)
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUldManager {
  /// source-name: ExpandNodeListSize
  /// Generated native callable for ExpandNodeListSize.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn expand_node_list_size_28dea83e8d<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    new_node_list_size: u16
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_28dea83e8d21>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u16) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, new_node_list_size) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUldManager {
  /// source-name: Finalizer
  /// Generated native callable for Finalizer.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn finalizer_adbd5346e1<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_adbd5346e1b3>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUldManager {
  /// source-name: GetDuplicatedNode
  /// Generated native callable for GetDuplicatedNode.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_duplicated_node_d33d69820f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    node_id: u32,
    idx: u32,
    node_id_offset: u32
  ) -> Result<*mut crate::native::component::gui::AtkResNode, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d33d69820f16>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32,
        u32,
        u32
      ) -> *mut crate::native::component::gui::AtkResNode = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, node_id, idx, node_id_offset) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUldManager {
  /// source-name: GetNodeCount
  /// Generated native callable for GetNodeCount.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_node_count_8bffa8e22d<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    node: *mut crate::native::component::gui::AtkResNode
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_8bffa8e22d6d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkResNode
      ) -> i32 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, node) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUldManager {
  /// source-name: InitializeResourceRendererManager
  /// Generated native callable for InitializeResourceRendererManager.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn initialize_resource_renderer_manager_4ff03bc658<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4ff03bc65845>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUldManager {
  /// source-name: ReadAtkTextNodeData
  /// Generated native callable for ReadAtkTextNodeData.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn read_atk_text_node_data_f565bc5cad<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    node: *mut crate::native::component::gui::AtkTextNode,
    node_data: *mut u8,
    unk: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f565bc5cada3>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut crate::native::component::gui::AtkTextNode,
        *mut u8,
        u8
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(node, node_data, unk) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUldManager {
  /// source-name: SearchNodeById
  /// Generated native callable for SearchNodeById.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn search_node_by_id_37bc2d1de4<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    id: u32
  ) -> Result<*mut crate::native::component::gui::AtkResNode, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_37bc2d1de4a5>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32
      ) -> *mut crate::native::component::gui::AtkResNode = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUldManager {
  /// source-name: SetupComponentFromULDResourceHandle
  /// Generated native callable for SetupComponentFromULDResourceHandle.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn setup_component_from_uld_resource_handle_52bd293637<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    uld_resource_offset: *mut u8,
    component_id: u32,
    timeline: *mut u16,
    uld_asset: *mut crate::native::component::gui::AtkUldAsset,
    uld_part_list: *mut crate::native::component::gui::AtkUldPartsList,
    asset_num: u16,
    parts_num: u16,
    render_manager: *mut crate::native::component::gui::AtkResourceRendererManager,
    unk_resource_bool: u8,
    keep_handle: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_52bd293637f1>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut u8,
        u32,
        *mut u16,
        *mut crate::native::component::gui::AtkUldAsset,
        *mut crate::native::component::gui::AtkUldPartsList,
        u16,
        u16,
        *mut crate::native::component::gui::AtkResourceRendererManager,
        u8,
        u8
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          uld_resource_offset,
          component_id,
          timeline,
          uld_asset,
          uld_part_list,
          asset_num,
          parts_num,
          render_manager,
          unk_resource_bool,
          keep_handle
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUldManager {
  /// source-name: SetupComponentTimelineFromULDResourceHandle
  /// Generated native callable for SetupComponentTimelineFromULDResourceHandle.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn setup_component_timeline_from_uld_resource_handle_eae8a9f794<
    P: crate::native::support::NativeProvider
  >(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    uld_resource_offset: *mut u8,
    componet_id: u32,
    atk_time_line_manager: *mut crate::native::component::gui::AtkTimelineManager,
    node: *mut crate::native::component::gui::AtkResNode
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_eae8a9f79416>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut u8,
        u32,
        *mut crate::native::component::gui::AtkTimelineManager,
        *mut crate::native::component::gui::AtkResNode
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          uld_resource_offset,
          componet_id,
          atk_time_line_manager,
          node
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUldManager {
  /// source-name: SetupFromULDResourceHandle
  /// Generated native callable for SetupFromULDResourceHandle.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn setup_from_uld_resource_handle_20a2e4cf0f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    uld_resource_offset0: *mut u8,
    uld_resoruce_offset1: *mut u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_20a2e4cf0f52>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut u8, *mut u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, uld_resource_offset0, uld_resoruce_offset1) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUldManager {
  /// source-name: SetupText
  /// Generated native callable for SetupText.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn setup_text_ac4b4c3cd3<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ac4b4c3cd308>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUldManager {
  /// source-name: SetupTextRecursive
  /// Generated native callable for SetupTextRecursive.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn setup_text_recursive_7dc7c17a40<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7dc7c17a402d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUldManager {
  /// source-name: SetupTexture
  /// Generated native callable for SetupTexture.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn setup_texture_49e6cae5cd<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    mem_space: *mut crate::native::client::system::memory::IMemorySpace,
    node: *mut crate::native::component::gui::AtkResNode,
    parts: *mut *mut crate::native::component::gui::AtkUldPartsList,
    id: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_49e6cae5cd9b>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::system::memory::IMemorySpace,
        *mut crate::native::component::gui::AtkResNode,
        *mut *mut crate::native::component::gui::AtkUldPartsList,
        u32
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, mem_space, node, parts, id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUldManager {
  /// source-name: SetupTimelineFromULDResourceHandle
  /// Generated native callable for SetupTimelineFromULDResourceHandle.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn setup_timeline_from_uld_resource_handle_ba6d0c5b89<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    mem_space: *mut crate::native::client::system::memory::IMemorySpace,
    uld_resource_offset0: *mut u8,
    uld_resoruce_offset1: *mut u8,
    timeline_num: u16
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ba6d0c5b8994>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::system::memory::IMemorySpace,
        *mut u8,
        *mut u8,
        u16
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          mem_space,
          uld_resource_offset0,
          uld_resoruce_offset1,
          timeline_num
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUldManager {
  /// source-name: UpdateDrawNodeList
  /// Generated native callable for UpdateDrawNodeList.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_draw_node_list_5a795c1b96<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_5a795c1b9610>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}