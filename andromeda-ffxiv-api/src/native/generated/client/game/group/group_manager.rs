// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.Game.Group.GroupManager: missing-layout-oracle
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct GroupManager;
pub struct GroupManagerView<'a> {
  bytes: &'a [u8]
}
impl<'a> GroupManagerView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field CharacterManagerInterface at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.Game.Group.GroupManager.Inheritance.InteropGenerator.g.cs
impl<'a> GroupManagerView<'a> {
  pub fn character_manager_interface(
    &self
  ) -> Option<crate::native::client::game::character::CharacterManagerInterface> {
    let bytes = self.bytes.get(0..0 + 24)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MainGroup at source offset 32; provenance: FFXIVClientStructs/FFXIV/Client/Game/Group/GroupManager.cs
impl<'a> GroupManagerView<'a> {
  pub fn main_group(&self) -> Option<crate::native::client::game::group::group_manager_members::Group> {
    let bytes = self.bytes.get(32..32 + 32752)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ReplayGroup at source offset 32784; provenance: FFXIVClientStructs/FFXIV/Client/Game/Group/GroupManager.cs
impl<'a> GroupManagerView<'a> {
  pub fn replay_group(&self) -> Option<crate::native::client::game::group::group_manager_members::Group> {
    let bytes = self.bytes.get(32784..32784 + 32752)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field VirtualTable at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.Game.Group.GroupManager.Inheritance.InteropGenerator.g.cs
impl<'a> GroupManagerView<'a> {
  pub fn virtual_table(
    &self
  ) -> Option<*mut crate::native::client::game::group::group_manager_members::GroupManagerVirtualTable> {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
