// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentDawn.DawnData: missing-layout-oracle
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct DawnData;
pub struct DawnDataView<'a> {
  bytes: &'a [u8]
}
impl<'a> DawnDataView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field ContentData at source offset 8; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentDawn.cs
impl<'a> DawnDataView<'a> {
  pub fn content_data(
    &self
  ) -> Option<crate::native::client::ui::agent::agent_dawn_interface_members::DawnContentData> {
    let bytes = self.bytes.get(8..8 + 19952)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Flags at source offset 415924; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentDawn.cs
impl<'a> DawnDataView<'a> {
  pub fn flags(&self) -> Option<u32> {
    let bytes = self.bytes.get(415924..415924 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MemberData at source offset 19960; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentDawn.cs
// getter omitted: verified descriptor transport is unavailable; pending metadata is retained
// pending field ModalAddonId at source offset 415920; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentDawn.cs
impl<'a> DawnDataView<'a> {
  pub fn modal_addon_id(&self) -> Option<u32> {
    let bytes = self.bytes.get(415920..415920 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field PartyData at source offset 411808; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentDawn.cs
impl<'a> DawnDataView<'a> {
  pub fn party_data(&self) -> Option<crate::native::client::ui::agent::agent_dawn_interface_members::DawnPartyData> {
    let bytes = self.bytes.get(411808..411808 + 16)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _atkValues at source offset 411824; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentDawn.cs
impl<'a> DawnDataView<'a> {
  pub fn _atk_values(&self) -> Option<[crate::native::component::gui::AtkValue; 256]> {
    let bytes = self.bytes.get(411824..411824 + 4096)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
