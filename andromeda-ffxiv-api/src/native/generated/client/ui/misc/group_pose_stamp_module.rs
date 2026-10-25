// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.UI.Misc.GroupPoseStampModule: missing-layout-oracle
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct GroupPoseStampModule;
pub struct GroupPoseStampModuleView<'a> {
  bytes: &'a [u8]
}
impl<'a> GroupPoseStampModuleView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field CharacterContentId at source offset 8; provenance: FFXIVClientStructs.FFXIV.Client.UI.Misc.GroupPoseStampModule.Inheritance.InteropGenerator.g.cs
impl<'a> GroupPoseStampModuleView<'a> {
  pub fn character_content_id(&self) -> Option<u64> {
    let bytes = self.bytes.get(8..8 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field HasChanges at source offset 68; provenance: FFXIVClientStructs.FFXIV.Client.UI.Misc.GroupPoseStampModule.Inheritance.InteropGenerator.g.cs
impl<'a> GroupPoseStampModuleView<'a> {
  pub fn has_changes(&self) -> Option<u8> {
    let bytes = self.bytes.get(68..68 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field IsSavePending at source offset 69; provenance: FFXIVClientStructs.FFXIV.Client.UI.Misc.GroupPoseStampModule.Inheritance.InteropGenerator.g.cs
impl<'a> GroupPoseStampModuleView<'a> {
  pub fn is_save_pending(&self) -> Option<u8> {
    let bytes = self.bytes.get(69..69 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field IsVirtual at source offset 70; provenance: FFXIVClientStructs.FFXIV.Client.UI.Misc.GroupPoseStampModule.Inheritance.InteropGenerator.g.cs
impl<'a> GroupPoseStampModuleView<'a> {
  pub fn is_virtual(&self) -> Option<u8> {
    let bytes = self.bytes.get(70..70 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TempDataBytesWritten at source offset 32; provenance: FFXIVClientStructs.FFXIV.Client.UI.Misc.GroupPoseStampModule.Inheritance.InteropGenerator.g.cs
impl<'a> GroupPoseStampModuleView<'a> {
  pub fn temp_data_bytes_written(&self) -> Option<u32> {
    let bytes = self.bytes.get(32..32 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TempDataPtr at source offset 24; provenance: FFXIVClientStructs.FFXIV.Client.UI.Misc.GroupPoseStampModule.Inheritance.InteropGenerator.g.cs
impl<'a> GroupPoseStampModuleView<'a> {
  pub fn temp_data_ptr(&self) -> Option<isize> {
    let bytes = self.bytes.get(24..24 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UserFileEvent at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.UI.Misc.GroupPoseStampModule.Inheritance.InteropGenerator.g.cs
impl<'a> GroupPoseStampModuleView<'a> {
  pub fn user_file_event(&self) -> Option<crate::native::client::ui::misc::user_file_manager_members::UserFileEvent> {
    let bytes = self.bytes.get(0..0 + 72)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UserFileManager at source offset 16; provenance: FFXIVClientStructs.FFXIV.Client.UI.Misc.GroupPoseStampModule.Inheritance.InteropGenerator.g.cs
impl<'a> GroupPoseStampModuleView<'a> {
  pub fn user_file_manager(&self) -> Option<isize> {
    let bytes = self.bytes.get(16..16 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field VirtualTable at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.UI.Misc.GroupPoseStampModule.Inheritance.InteropGenerator.g.cs
impl<'a> GroupPoseStampModuleView<'a> {
  pub fn virtual_table(
    &self
  ) -> Option<*mut crate::native::client::ui::misc::group_pose_stamp_module_members::GroupPoseStampModuleVirtualTable>
  {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
