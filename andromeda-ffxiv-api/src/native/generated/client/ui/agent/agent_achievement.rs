// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentAchievement: missing-layout-oracle
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct AgentAchievement;
pub struct AgentAchievementView<'a> {
  bytes: &'a [u8]
}
impl<'a> AgentAchievementView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field AddonId at source offset 32; provenance: FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentAchievement.Inheritance.InteropGenerator.g.cs
impl<'a> AgentAchievementView<'a> {
  pub fn addon_id(&self) -> Option<u32> {
    let bytes = self.bytes.get(32..32 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AgentInterface at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentAchievement.Inheritance.InteropGenerator.g.cs
impl<'a> AgentAchievementView<'a> {
  pub fn agent_interface(&self) -> Option<crate::native::client::ui::agent::AgentInterface> {
    let bytes = self.bytes.get(0..0 + 40)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ChangeEventInterface at source offset 40; provenance: FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentAchievement.Inheritance.InteropGenerator.g.cs
impl<'a> AgentAchievementView<'a> {
  pub fn change_event_interface(
    &self
  ) -> Option<crate::native::common::configuration::config_base_members::ChangeEventInterface> {
    let bytes = self.bytes.get(40..40 + 24)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ContextMenuSelectedItemId at source offset 72908; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentAchievement.cs
impl<'a> AgentAchievementView<'a> {
  pub fn context_menu_selected_item_id(&self) -> Option<u32> {
    let bytes = self.bytes.get(72908..72908 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field NextInterface at source offset 48; provenance: FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentAchievement.Inheritance.InteropGenerator.g.cs
impl<'a> AgentAchievementView<'a> {
  pub fn next_interface(
    &self
  ) -> Option<*mut crate::native::common::configuration::config_base_members::ChangeEventInterface> {
    let bytes = self.bytes.get(48..48 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field OpenerEventInterface at source offset 24; provenance: FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentAchievement.Inheritance.InteropGenerator.g.cs
impl<'a> AgentAchievementView<'a> {
  pub fn opener_event_interface(
    &self
  ) -> Option<*mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface> {
    let bytes = self.bytes.get(24..24 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Owner at source offset 56; provenance: FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentAchievement.Inheritance.InteropGenerator.g.cs
impl<'a> AgentAchievementView<'a> {
  pub fn owner(&self) -> Option<*mut crate::native::common::configuration::ConfigBase> {
    let bytes = self.bytes.get(56..56 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UIModuleInterface at source offset 16; provenance: FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentAchievement.Inheritance.InteropGenerator.g.cs
impl<'a> AgentAchievementView<'a> {
  pub fn ui_module_interface(&self) -> Option<*mut crate::native::client::ui::UIModuleInterface> {
    let bytes = self.bytes.get(16..16 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field VirtualTable at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentAchievement.Inheritance.InteropGenerator.g.cs
impl<'a> AgentAchievementView<'a> {
  pub fn virtual_table(
    &self
  ) -> Option<*mut crate::native::client::ui::agent::agent_achievement_members::AgentAchievementVirtualTable> {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
