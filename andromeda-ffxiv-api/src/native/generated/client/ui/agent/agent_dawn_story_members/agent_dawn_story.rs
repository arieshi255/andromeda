// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DawnRewardItemEntry {
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  #[doc = "source-name: Amount"]
  pub amount: u32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentDawnStory.DawnStoryData: missing-layout-oracle
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct DawnStoryData;
pub struct DawnStoryDataView<'a> {
  bytes: &'a [u8]
}
impl<'a> DawnStoryDataView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field ContentData at source offset 8; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentDawnStory.cs
impl<'a> DawnStoryDataView<'a> {
  pub fn content_data(
    &self
  ) -> Option<crate::native::client::ui::agent::agent_dawn_interface_members::DawnContentData> {
    let bytes = self.bytes.get(8..8 + 19952)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Flags at source offset 419900; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentDawnStory.cs
impl<'a> DawnStoryDataView<'a> {
  pub fn flags(&self) -> Option<u32> {
    let bytes = self.bytes.get(419900..419900 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field InterfaceSub at source offset 419904; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentDawnStory.cs
impl<'a> DawnStoryDataView<'a> {
  pub fn interface_sub(&self) -> Option<crate::native::client::ui::agent::AgentContentsFinderInterface> {
    let bytes = self.bytes.get(419904..419904 + 2176)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MemberData at source offset 19960; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentDawnStory.cs
// getter omitted: verified descriptor transport is unavailable; pending metadata is retained
// pending field ModalAddonId at source offset 419896; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentDawnStory.cs
impl<'a> DawnStoryDataView<'a> {
  pub fn modal_addon_id(&self) -> Option<u32> {
    let bytes = self.bytes.get(419896..419896 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field PartyData at source offset 411808; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentDawnStory.cs
impl<'a> DawnStoryDataView<'a> {
  pub fn party_data(&self) -> Option<crate::native::client::ui::agent::agent_dawn_interface_members::DawnPartyData> {
    let bytes = self.bytes.get(411808..411808 + 16)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field RewardItemCount at source offset 411824; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentDawnStory.cs
impl<'a> DawnStoryDataView<'a> {
  pub fn reward_item_count(&self) -> Option<u32> {
    let bytes = self.bytes.get(411824..411824 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _atkValues at source offset 412072; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentDawnStory.cs
impl<'a> DawnStoryDataView<'a> {
  pub fn _atk_values(&self) -> Option<[crate::native::component::gui::AtkValue; 489]> {
    let bytes = self.bytes.get(412072..412072 + 7824)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _rewardItems at source offset 411832; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentDawnStory.cs
impl<'a> DawnStoryDataView<'a> {
  pub fn _reward_items(
    &self
  ) -> Option<[crate::native::client::ui::agent::agent_dawn_story_members::DawnRewardItemEntry; 2]> {
    let bytes = self.bytes.get(411832..411832 + 240)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
