// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentXBMStageDetailList: missing-layout-oracle
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct AgentXBMStageDetailList;
pub struct AgentXBMStageDetailListView<'a> {
  bytes: &'a [u8]
}
impl<'a> AgentXBMStageDetailListView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field AddonId at source offset 32; provenance: FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentXBMStageDetailList.Inheritance.InteropGenerator.g.cs
impl<'a> AgentXBMStageDetailListView<'a> {
  pub fn addon_id(&self) -> Option<u32> {
    let bytes = self.bytes.get(32..32 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AddonInitState at source offset 40; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentXBMStageDetailList.cs
impl<'a> AgentXBMStageDetailListView<'a> {
  pub fn addon_init_state(&self) -> Option<u32> {
    let bytes = self.bytes.get(40..40 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AgentInterface at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentXBMStageDetailList.Inheritance.InteropGenerator.g.cs
impl<'a> AgentXBMStageDetailListView<'a> {
  pub fn agent_interface(&self) -> Option<crate::native::client::ui::agent::AgentInterface> {
    let bytes = self.bytes.get(0..0 + 40)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ContentId at source offset 56; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentXBMStageDetailList.cs
impl<'a> AgentXBMStageDetailListView<'a> {
  pub fn content_id(&self) -> Option<u32> {
    let bytes = self.bytes.get(56..56 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field HasRegisteredShortcuts at source offset 44; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentXBMStageDetailList.cs
impl<'a> AgentXBMStageDetailListView<'a> {
  pub fn has_registered_shortcuts(&self) -> Option<u8> {
    let bytes = self.bytes.get(44..44 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Mode at source offset 60; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentXBMStageDetailList.cs
impl<'a> AgentXBMStageDetailListView<'a> {
  pub fn mode(&self) -> Option<u32> {
    let bytes = self.bytes.get(60..60 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field OpenerEventInterface at source offset 24; provenance: FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentXBMStageDetailList.Inheritance.InteropGenerator.g.cs
impl<'a> AgentXBMStageDetailListView<'a> {
  pub fn opener_event_interface(
    &self
  ) -> Option<*mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface> {
    let bytes = self.bytes.get(24..24 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field PendingUpdate at source offset 45; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentXBMStageDetailList.cs
impl<'a> AgentXBMStageDetailListView<'a> {
  pub fn pending_update(&self) -> Option<u8> {
    let bytes = self.bytes.get(45..45 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ScrollToSelection at source offset 76; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentXBMStageDetailList.cs
impl<'a> AgentXBMStageDetailListView<'a> {
  pub fn scroll_to_selection(&self) -> Option<u8> {
    let bytes = self.bytes.get(76..76 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ScrollToStageId at source offset 68; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentXBMStageDetailList.cs
impl<'a> AgentXBMStageDetailListView<'a> {
  pub fn scroll_to_stage_id(&self) -> Option<u32> {
    let bytes = self.bytes.get(68..68 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field SelectedRank at source offset 64; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentXBMStageDetailList.cs
impl<'a> AgentXBMStageDetailListView<'a> {
  pub fn selected_rank(&self) -> Option<u32> {
    let bytes = self.bytes.get(64..64 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field StageDetailAddonId at source offset 48; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentXBMStageDetailList.cs
impl<'a> AgentXBMStageDetailListView<'a> {
  pub fn stage_detail_addon_id(&self) -> Option<u32> {
    let bytes = self.bytes.get(48..48 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field SubAddonId at source offset 52; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentXBMStageDetailList.cs
impl<'a> AgentXBMStageDetailListView<'a> {
  pub fn sub_addon_id(&self) -> Option<u32> {
    let bytes = self.bytes.get(52..52 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UIModuleInterface at source offset 16; provenance: FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentXBMStageDetailList.Inheritance.InteropGenerator.g.cs
impl<'a> AgentXBMStageDetailListView<'a> {
  pub fn ui_module_interface(&self) -> Option<*mut crate::native::client::ui::UIModuleInterface> {
    let bytes = self.bytes.get(16..16 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Unk48 at source offset 72; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentXBMStageDetailList.cs
impl<'a> AgentXBMStageDetailListView<'a> {
  pub fn unk48(&self) -> Option<u8> {
    let bytes = self.bytes.get(72..72 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Unk49 at source offset 73; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentXBMStageDetailList.cs
impl<'a> AgentXBMStageDetailListView<'a> {
  pub fn unk49(&self) -> Option<u8> {
    let bytes = self.bytes.get(73..73 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Unk4A at source offset 74; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentXBMStageDetailList.cs
impl<'a> AgentXBMStageDetailListView<'a> {
  pub fn unk4a(&self) -> Option<u8> {
    let bytes = self.bytes.get(74..74 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Unk4B at source offset 75; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentXBMStageDetailList.cs
impl<'a> AgentXBMStageDetailListView<'a> {
  pub fn unk4b(&self) -> Option<u8> {
    let bytes = self.bytes.get(75..75 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Unk4D at source offset 77; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentXBMStageDetailList.cs
impl<'a> AgentXBMStageDetailListView<'a> {
  pub fn unk4d(&self) -> Option<u8> {
    let bytes = self.bytes.get(77..77 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Unk4E at source offset 78; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentXBMStageDetailList.cs
impl<'a> AgentXBMStageDetailListView<'a> {
  pub fn unk4e(&self) -> Option<u8> {
    let bytes = self.bytes.get(78..78 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field VirtualTable at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentXBMStageDetailList.Inheritance.InteropGenerator.g.cs
impl<'a> AgentXBMStageDetailListView<'a> {
  pub fn virtual_table(
    &self
  ) -> Option<
    *mut crate::native::client::ui::agent::agent_xbm_stage_detail_list_members::AgentXBMStageDetailListVirtualTable
  > {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _entries at source offset 80; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentXBMStageDetailList.cs
impl<'a> AgentXBMStageDetailListView<'a> {
  pub fn _entries(
    &self
  ) -> Option<[crate::native::client::ui::agent::agent_xbm_stage_detail_list_members::StageDetailEntry; 1000]> {
    let bytes = self.bytes.get(80..80 + 160000)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _entrySelection at source offset 160080; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentXBMStageDetailList.cs
impl<'a> AgentXBMStageDetailListView<'a> {
  pub fn _entry_selection(&self) -> Option<[u8; 100]> {
    let bytes = self.bytes.get(160080..160080 + 100)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
