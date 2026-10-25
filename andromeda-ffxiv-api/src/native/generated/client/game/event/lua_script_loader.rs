// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LuaScriptLoader_223100ee {
  pub __storage: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaScriptLoader_223100ee {
  #[doc = "source-name: ResourceEventListener"]
  pub const RESOURCE_EVENT_LISTENER_OFFSET: usize = 0;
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
impl LuaScriptLoader_223100ee {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::event::lua_script_loader_members::LuaScriptLoaderVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::event::lua_script_loader_members::LuaScriptLoaderVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaScriptLoader_223100ee {
  #[doc = "source-name: ResourceEventListener.VirtualTable"]
  pub const BASE_RESOURCE_EVENT_LISTENER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ResourceEventListener.VirtualTable"]  pub unsafe fn base_resource_event_listener_virtual_table_ptr(&self) -> *const *mut crate::native::client::system::resource::resource_event_listener_members::ResourceEventListenerVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_RESOURCE_EVENT_LISTENER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.Game.Event.LuaScriptLoader`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum LuaScriptLoader_2319e088 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LuaScriptLoader__ffxivclientstructs_ffxiv_client_game_event_luaeventhandler {
    #[doc = "source-name: Loader"]
    pub loader: crate::native::client::game::event::LuaScriptLoader_223100ee,
    #[doc = "source-name: LuaState"]
    pub lua_state: *mut crate::native::common::lua::LuaState,
    #[doc = "source-name: Parent"]
    pub parent: *mut crate::native::client::game::event::LuaEventHandler,
    #[doc = "source-name: Handles"]
    pub handles: crate::native::std::StdMap__uint__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_resource_handle_resourcehandle,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LuaScriptLoader__ffxivclientstructs_ffxiv_client_game_event_modulebase {
    #[doc = "source-name: Loader"]
    pub loader: crate::native::client::game::event::LuaScriptLoader_223100ee,
    #[doc = "source-name: LuaState"]
    pub lua_state: *mut crate::native::common::lua::LuaState,
    #[doc = "source-name: Parent"]
    pub parent: *mut crate::native::client::game::event::ModuleBase,
    #[doc = "source-name: Handles"]
    pub handles: crate::native::std::StdMap__uint__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_resource_handle_resourcehandle,
}
