// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct WKSEventModuleFlag(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSEventModuleFlag {
  #[doc = "source-name: HasCurrentEvent"]
  pub const HAS_CURRENT_EVENT: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSEventModuleFlag {
  #[doc = "source-name: IsJoined"]
  pub const IS_JOINED: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSEventModuleFlag {
  #[doc = "source-name: PilotApplicationAccepted"]
  pub const PILOT_APPLICATION_ACCEPTED: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSEventModuleFlag {
  #[doc = "source-name: PilotApplicationSubmitted"]
  pub const PILOT_APPLICATION_SUBMITTED: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSEventModuleFlag {
  #[doc = "source-name: PilotCutscenePlaying"]
  pub const PILOT_CUTSCENE_PLAYING: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSEventModuleFlag {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSMechaEventModule: missing-layout-oracle
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct WKSMechaEventModule;
pub struct WKSMechaEventModuleView<'a> {
  bytes: &'a [u8]
}
impl<'a> WKSMechaEventModuleView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field CurrentEvent at source offset 66992; provenance: FFXIVClientStructs/FFXIV/Client/Game/WKS/WKSMechaEventModule.cs
impl<'a> WKSMechaEventModuleView<'a> {
  pub fn current_event(&self) -> Option<*mut crate::native::client::game::wks::WKSMechaEvent> {
    let bytes = self.bytes.get(66992..66992 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Flags at source offset 67012; provenance: FFXIVClientStructs/FFXIV/Client/Game/WKS/WKSMechaEventModule.cs
// getter omitted: verified descriptor transport is unavailable; pending metadata is retained
// pending field VirtualTable at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSMechaEventModule.Inheritance.InteropGenerator.g.cs
impl<'a> WKSMechaEventModuleView<'a> {
  pub fn virtual_table(
    &self
  ) -> Option<*mut crate::native::client::game::wks::wks_mecha_event_module_members::WKSMechaEventModuleVirtualTable>
  {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field WKSModuleBase at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSMechaEventModule.Inheritance.InteropGenerator.g.cs
impl<'a> WKSMechaEventModuleView<'a> {
  pub fn wks_module_base(&self) -> Option<crate::native::client::game::wks::WKSModuleBase> {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _events at source offset 48; provenance: FFXIVClientStructs/FFXIV/Client/Game/WKS/WKSMechaEventModule.cs
impl<'a> WKSMechaEventModuleView<'a> {
  pub fn _events(&self) -> Option<[crate::native::client::game::wks::WKSMechaEvent; 2]> {
    let bytes = self.bytes.get(48..48 + 66944)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
