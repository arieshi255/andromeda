// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule: missing-layout-oracle
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct RaptureHotbarModule;
pub struct RaptureHotbarModuleView<'a> {
  bytes: &'a [u8]
}
impl<'a> RaptureHotbarModuleView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field ActiveHotbarClassJobId at source offset 89; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureHotbarModule.cs
impl<'a> RaptureHotbarModuleView<'a> {
  pub fn active_hotbar_class_job_id(&self) -> Option<u8> {
    let bytes = self.bytes.get(89..89 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CharacterContentId at source offset 8; provenance: FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureHotbarModuleView<'a> {
  pub fn character_content_id(&self) -> Option<u64> {
    let bytes = self.bytes.get(8..8 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ClearCallbackPresent at source offset 131; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureHotbarModule.cs
impl<'a> RaptureHotbarModuleView<'a> {
  pub fn clear_callback_present(&self) -> Option<u8> {
    let bytes = self.bytes.get(131..131 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ClearCallbackPtr at source offset 152; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureHotbarModule.cs
impl<'a> RaptureHotbarModuleView<'a> {
  pub fn clear_callback_ptr(
    &self
  ) -> Option<*mut crate::native::client::ui::misc::rapture_hotbar_module_members::ClearCallback> {
    let bytes = self.bytes.get(152..152 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CrossHotbarFlags at source offset 175436; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureHotbarModule.cs
// getter omitted: verified descriptor transport is unavailable; pending metadata is retained
// pending field DatFileLoadedSuccessfully at source offset 90; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureHotbarModule.cs
impl<'a> RaptureHotbarModuleView<'a> {
  pub fn dat_file_loaded_successfully(&self) -> Option<u8> {
    let bytes = self.bytes.get(90..90 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field DutyActionsPresent at source offset 175928; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureHotbarModule.cs
impl<'a> RaptureHotbarModuleView<'a> {
  pub fn duty_actions_present(&self) -> Option<u8> {
    let bytes = self.bytes.get(175928..175928 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field GrandCompanyId at source offset 175440; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureHotbarModule.cs
impl<'a> RaptureHotbarModuleView<'a> {
  pub fn grand_company_id(&self) -> Option<u32> {
    let bytes = self.bytes.get(175440..175440 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field HasChanges at source offset 68; provenance: FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureHotbarModuleView<'a> {
  pub fn has_changes(&self) -> Option<u8> {
    let bytes = self.bytes.get(68..68 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field InputCodeModifiedInterface at source offset 72; provenance: FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureHotbarModuleView<'a> {
  pub fn input_code_modified_interface(
    &self
  ) -> Option<crate::native::client::system::input::input_data_members::InputCodeModifiedInterface> {
    let bytes = self.bytes.get(72..72 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field IsSavePending at source offset 69; provenance: FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureHotbarModuleView<'a> {
  pub fn is_save_pending(&self) -> Option<u8> {
    let bytes = self.bytes.get(69..69 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field IsVirtual at source offset 70; provenance: FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureHotbarModuleView<'a> {
  pub fn is_virtual(&self) -> Option<u8> {
    let bytes = self.bytes.get(70..70 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MateriaMeldState at source offset 132; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureHotbarModule.cs
impl<'a> RaptureHotbarModuleView<'a> {
  pub fn materia_meld_state(&self) -> Option<u32> {
    let bytes = self.bytes.get(132..132 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ModuleReady at source offset 88; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureHotbarModule.cs
impl<'a> RaptureHotbarModuleView<'a> {
  pub fn module_ready(&self) -> Option<u8> {
    let bytes = self.bytes.get(88..88 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field PetCrossHotbar at source offset 70688; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureHotbarModule.cs
impl<'a> RaptureHotbarModuleView<'a> {
  pub fn pet_cross_hotbar(&self) -> Option<crate::native::client::ui::misc::rapture_hotbar_module_members::Hotbar> {
    let bytes = self.bytes.get(70688..70688 + 3712)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field PetHotbar at source offset 66976; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureHotbarModule.cs
impl<'a> RaptureHotbarModuleView<'a> {
  pub fn pet_hotbar(&self) -> Option<crate::native::client::ui::misc::rapture_hotbar_module_members::Hotbar> {
    let bytes = self.bytes.get(66976..66976 + 3712)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field PetHotbarMode at source offset 74632; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureHotbarModule.cs
impl<'a> RaptureHotbarModuleView<'a> {
  pub fn pet_hotbar_mode(&self) -> Option<u32> {
    let bytes = self.bytes.get(74632..74632 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field PhantomActionsPresent at source offset 177136; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureHotbarModule.cs
impl<'a> RaptureHotbarModuleView<'a> {
  pub fn phantom_actions_present(&self) -> Option<u8> {
    let bytes = self.bytes.get(177136..177136 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field PvPHotbarsActive at source offset 175444; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureHotbarModule.cs
impl<'a> RaptureHotbarModuleView<'a> {
  pub fn pv_p_hotbars_active(&self) -> Option<u8> {
    let bytes = self.bytes.get(175444..175444 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ScratchSlot at source offset 74400; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureHotbarModule.cs
impl<'a> RaptureHotbarModuleView<'a> {
  pub fn scratch_slot(&self) -> Option<crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlot> {
    let bytes = self.bytes.get(74400..74400 + 232)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ShowPvPHotbarSwapNotification at source offset 175445; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureHotbarModule.cs
impl<'a> RaptureHotbarModuleView<'a> {
  pub fn show_pv_p_hotbar_swap_notification(&self) -> Option<u8> {
    let bytes = self.bytes.get(175445..175445 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TempDataBytesWritten at source offset 32; provenance: FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureHotbarModuleView<'a> {
  pub fn temp_data_bytes_written(&self) -> Option<u32> {
    let bytes = self.bytes.get(32..32 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TempDataPtr at source offset 24; provenance: FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureHotbarModuleView<'a> {
  pub fn temp_data_ptr(&self) -> Option<isize> {
    let bytes = self.bytes.get(24..24 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UIModule at source offset 80; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureHotbarModule.cs
impl<'a> RaptureHotbarModuleView<'a> {
  pub fn ui_module(&self) -> Option<*mut crate::native::client::ui::UIModule> {
    let bytes = self.bytes.get(80..80 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UserFileEvent at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureHotbarModuleView<'a> {
  pub fn user_file_event(&self) -> Option<crate::native::client::ui::misc::user_file_manager_members::UserFileEvent> {
    let bytes = self.bytes.get(0..0 + 72)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UserFileManager at source offset 16; provenance: FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureHotbarModuleView<'a> {
  pub fn user_file_manager(&self) -> Option<isize> {
    let bytes = self.bytes.get(16..16 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field VirtualTable at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureHotbarModuleView<'a> {
  pub fn virtual_table(
    &self
  ) -> Option<*mut crate::native::client::ui::misc::rapture_hotbar_module_members::RaptureHotbarModuleVirtualTable> {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _dutyActionSlots at source offset 175448; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureHotbarModule.cs
impl<'a> RaptureHotbarModuleView<'a> {
  pub fn _duty_action_slots(
    &self
  ) -> Option<[crate::native::client::ui::misc::rapture_hotbar_module_members::DutyActionSlot; 2]> {
    let bytes = self.bytes.get(175448..175448 + 480)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _expacJobHotbarsCreated at source offset 92; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureHotbarModule.cs
impl<'a> RaptureHotbarModuleView<'a> {
  pub fn _expac_job_hotbars_created(&self) -> Option<[u8; 15]> {
    let bytes = self.bytes.get(92..92 + 15)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _hotbarShareStateBitmask at source offset 136; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureHotbarModule.cs
impl<'a> RaptureHotbarModuleView<'a> {
  pub fn _hotbar_share_state_bitmask(&self) -> Option<[u8; 4]> {
    let bytes = self.bytes.get(136..136 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _hotbarShareStateBitmask2 at source offset 140; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureHotbarModule.cs
impl<'a> RaptureHotbarModuleView<'a> {
  pub fn _hotbar_share_state_bitmask2(&self) -> Option<[u8; 4]> {
    let bytes = self.bytes.get(140..140 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _hotbars at source offset 160; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureHotbarModule.cs
impl<'a> RaptureHotbarModuleView<'a> {
  pub fn _hotbars(&self) -> Option<[crate::native::client::ui::misc::rapture_hotbar_module_members::Hotbar; 18]> {
    let bytes = self.bytes.get(160..160 + 66816)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _phantomActionSlots at source offset 175936; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureHotbarModule.cs
impl<'a> RaptureHotbarModuleView<'a> {
  pub fn _phantom_action_slots(
    &self
  ) -> Option<[crate::native::client::ui::misc::rapture_hotbar_module_members::DutyActionSlot; 5]> {
    let bytes = self.bytes.get(175936..175936 + 1200)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _pvPHotbarsCreated at source offset 107; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureHotbarModule.cs
impl<'a> RaptureHotbarModuleView<'a> {
  pub fn _pv_p_hotbars_created(&self) -> Option<[u8; 22]> {
    let bytes = self.bytes.get(107..107 + 22)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _savedHotbars at source offset 74636; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureHotbarModule.cs
impl<'a> RaptureHotbarModuleView<'a> {
  pub fn _saved_hotbars(
    &self
  ) -> Option<[crate::native::client::ui::misc::rapture_hotbar_module_members::SavedHotbarGroup; 70]> {
    let bytes = self.bytes.get(74636..74636 + 100800)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
