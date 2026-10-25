// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ChangeSetUI {
  #[doc = "source-name: _helpMessages"]
  pub _help_messages: [crate::native::client::ui::addon_action_cross_members::HelpMessage; 8],
  #[doc = "source-name: _numIcons"]
  pub _num_icons: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentnode; 8],
  #[doc = "source-name: ContainerNode"]
  pub container_node: *mut crate::native::component::gui::AtkResNode,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: _dpadComponents"]
  pub _dpad_components: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase; 4],
  #[doc = "source-name: _dpadNodes"]
  pub _dpad_nodes: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkresnode; 4],
  pub __pad_1: [u8; 8],
  #[doc = "source-name: _actionButtonComponents"]
  pub _action_button_components:
    [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase; 4],
  #[doc = "source-name: _actionButtonNodes"]
  pub _action_button_nodes: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkresnode; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ControlGuide {
  #[doc = "source-name: ComponentBase"]
  pub component_base: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: _components"]
  pub _components: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase; 4],
  #[doc = "source-name: _nodes"]
  pub _nodes: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkresnode; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct HelpMessage {
  #[doc = "source-name: HelpComponent"]
  pub help_component: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: HelpText"]
  pub help_text: *mut crate::native::component::gui::AtkTextNode
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SlotGroup {
  #[doc = "source-name: _hotbarHelp"]
  pub _hotbar_help: [crate::native::client::ui::addon_action_cross_members::HelpMessage; 4],
  #[doc = "source-name: SlotContainer"]
  pub slot_container: *mut crate::native::component::gui::AtkComponentNode,
  #[doc = "source-name: HotbarHelpContainer"]
  pub hotbar_help_container: *mut crate::native::component::gui::AtkComponentNode,
  pub __tail: [u8; 16]
}
