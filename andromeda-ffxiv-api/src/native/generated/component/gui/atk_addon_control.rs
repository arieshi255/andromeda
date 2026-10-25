// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkAddonControl {
    #[doc = "source-name: AtkEventTarget"]
    pub atk_event_target: crate::native::component::gui::AtkEventTarget,
    #[doc = "source-name: AtkEventListener"]
    pub atk_event_listener: crate::native::component::gui::AtkEventListener,
    #[doc = "source-name: ChildAddons"]
    pub child_addons: crate::native::std::StdList__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkaddoncontrol_childaddoninfo,
    #[doc = "source-name: EventManager"]
    pub event_manager: crate::native::component::gui::AtkEventManager,
    #[doc = "source-name: ParentAddon"]
    pub parent_addon: *mut crate::native::component::gui::AtkUnitBase,
    #[doc = "source-name: AtkStage"]
    pub atk_stage: *mut crate::native::component::gui::AtkStage,
    #[doc = "source-name: WindowHeaderCollisionNode"]
    pub window_header_collision_node: *mut crate::native::component::gui::AtkCollisionNode,
    pub __pad_0: [u8; 16],
    #[doc = "source-name: TempChildAddonInfoPtr"]
    pub temp_child_addon_info_ptr: *mut crate::native::component::gui::atk_addon_control_members::ChildAddonInfo,
    pub __pad_1: [u8; 4],
    #[doc = "source-name: IsParentAddonLinked"]
    pub is_parent_addon_linked: u8,
    #[doc = "source-name: IsChildSetupComplete"]
    pub is_child_setup_complete: u8,
    pub __tail: [u8; 2],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkAddonControl {
  #[doc = "source-name: AtkEventTarget.VirtualTable"]
  pub const BASE_ATK_EVENT_TARGET_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventTarget.VirtualTable"]
  pub unsafe fn base_atk_event_target_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_event_target_members::AtkEventTargetVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_EVENT_TARGET_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkAddonControl {
  #[doc = "source-name: AtkEventListener.VirtualTable"]
  pub const BASE_ATK_EVENT_LISTENER_VIRTUAL_TABLE_OFFSET: usize = 8;
  #[doc = "source-name: AtkEventListener.VirtualTable"]
  pub unsafe fn base_atk_event_listener_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_event_listener_members::AtkEventListenerVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_EVENT_LISTENER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
