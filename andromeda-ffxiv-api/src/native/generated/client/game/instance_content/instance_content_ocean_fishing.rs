// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing: by-value-address-copy-type:T:FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.IndividualResultStruct
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct InstanceContentOceanFishing;
pub struct InstanceContentOceanFishingView<'a> {
  bytes: &'a [u8]
}
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field AllResultSize at source offset 9192; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/InstanceContentOceanFishing.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn all_result_size(&self) -> Option<u8> {
    let bytes = self.bytes.get(9192..9192 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field BGM at source offset 3510; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn bgm(&self) -> Option<u16> {
    let bytes = self.bytes.get(3510..3510 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field BNpcBaseBoss at source offset 3484; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn b_npc_base_boss(&self) -> Option<u32> {
    let bytes = self.bytes.get(3484..3484 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field BossCurrencyA0 at source offset 3434; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn boss_currency_a0(&self) -> Option<u16> {
    let bytes = self.bytes.get(3434..3434 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field BossCurrencyA1 at source offset 3436; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn boss_currency_a1(&self) -> Option<u16> {
    let bytes = self.bytes.get(3436..3436 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field BossCurrencyA2 at source offset 3438; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn boss_currency_a2(&self) -> Option<u16> {
    let bytes = self.bytes.get(3438..3438 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field BossCurrencyA3 at source offset 3440; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn boss_currency_a3(&self) -> Option<u16> {
    let bytes = self.bytes.get(3440..3440 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field BossCurrencyA4 at source offset 3442; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn boss_currency_a4(&self) -> Option<u16> {
    let bytes = self.bytes.get(3442..3442 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field BossCurrencyB0 at source offset 3444; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn boss_currency_b0(&self) -> Option<u16> {
    let bytes = self.bytes.get(3444..3444 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field BossCurrencyB1 at source offset 3446; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn boss_currency_b1(&self) -> Option<u16> {
    let bytes = self.bytes.get(3446..3446 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field BossCurrencyB2 at source offset 3448; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn boss_currency_b2(&self) -> Option<u16> {
    let bytes = self.bytes.get(3448..3448 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field BossCurrencyB3 at source offset 3450; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn boss_currency_b3(&self) -> Option<u16> {
    let bytes = self.bytes.get(3450..3450 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field BossCurrencyB4 at source offset 3452; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn boss_currency_b4(&self) -> Option<u16> {
    let bytes = self.bytes.get(3452..3452 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field BossCurrencyC0 at source offset 3454; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn boss_currency_c0(&self) -> Option<u16> {
    let bytes = self.bytes.get(3454..3454 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field BossCurrencyC1 at source offset 3456; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn boss_currency_c1(&self) -> Option<u16> {
    let bytes = self.bytes.get(3456..3456 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field BossCurrencyC2 at source offset 3458; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn boss_currency_c2(&self) -> Option<u16> {
    let bytes = self.bytes.get(3458..3458 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field BossCurrencyC3 at source offset 3460; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn boss_currency_c3(&self) -> Option<u16> {
    let bytes = self.bytes.get(3460..3460 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field BossCurrencyC4 at source offset 3462; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn boss_currency_c4(&self) -> Option<u16> {
    let bytes = self.bytes.get(3462..3462 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field BossExp0 at source offset 3392; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn boss_exp0(&self) -> Option<u32> {
    let bytes = self.bytes.get(3392..3392 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field BossExp1 at source offset 3396; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn boss_exp1(&self) -> Option<u32> {
    let bytes = self.bytes.get(3396..3396 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field BossExp2 at source offset 3400; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn boss_exp2(&self) -> Option<u32> {
    let bytes = self.bytes.get(3400..3400 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field BossExp3 at source offset 3404; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn boss_exp3(&self) -> Option<u32> {
    let bytes = self.bytes.get(3404..3404 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field BossExp4 at source offset 3408; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn boss_exp4(&self) -> Option<u32> {
    let bytes = self.bytes.get(3408..3408 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Colosseum at source offset 3536; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn colosseum(&self) -> Option<u8> {
    let bytes = self.bytes.get(3536..3536 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ContentFlags at source offset 740; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn content_flags(&self) -> Option<u8> {
    let bytes = self.bytes.get(740..740 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ContentId at source offset 736; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn content_id(&self) -> Option<u32> {
    let bytes = self.bytes.get(736..736 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ContentTimeLeft at source offset 3312; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn content_time_left(&self) -> Option<f32> {
    let bytes = self.bytes.get(3312..3312 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ContentTimeMax at source offset 3508; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn content_time_max(&self) -> Option<u16> {
    let bytes = self.bytes.get(3508..3508 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ContentTypeRowId at source offset 1254; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn content_type_row_id(&self) -> Option<u8> {
    let bytes = self.bytes.get(1254..1254 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CurrentRoute at source offset 8120; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/InstanceContentOceanFishing.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn current_route(&self) -> Option<u32> {
    let bytes = self.bytes.get(8120..8120 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CurrentZone at source offset 8128; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/InstanceContentOceanFishing.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn current_zone(&self) -> Option<u32> {
    let bytes = self.bytes.get(8128..8128 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CustomDefineSheet at source offset 192; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn custom_define_sheet(&self) -> Option<*mut crate::native::common::component::excel::ExcelSheet> {
    let bytes = self.bytes.get(192..192 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CustomDefineSheetName at source offset 200; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn custom_define_sheet_name(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(200..200 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CustomDefineSheetRowCount at source offset 328; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn custom_define_sheet_row_count(&self) -> Option<u32> {
    let bytes = self.bytes.get(328..328 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CustomDefineSheetWaiter at source offset 184; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn custom_define_sheet_waiter(&self) -> Option<*mut crate::native::common::component::excel::ExcelSheetWaiter> {
    let bytes = self.bytes.get(184..184 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Cutscene at source offset 3468; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn cutscene(&self) -> Option<u32> {
    let bytes = self.bytes.get(3468..3468 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field DirectorEndTimestamp at source offset 1080; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn director_end_timestamp(&self) -> Option<i64> {
    let bytes = self.bytes.get(1080..1080 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field DirectorStartTimestamp at source offset 1072; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn director_start_timestamp(&self) -> Option<i64> {
    let bytes = self.bytes.get(1072..1072 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field DirectorTodos at source offset 1088; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn director_todos(
    &self
  ) -> Option<crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_event_directortodo> {
    let bytes = self.bytes.get(1088..1088 + 24)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Duration at source offset 8132; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/InstanceContentOceanFishing.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn duration(&self) -> Option<u32> {
    let bytes = self.bytes.get(8132..8132 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field DutyActionManager at source offset 1320; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn duty_action_manager(&self) -> Option<crate::native::client::game::DutyActionManager> {
    let bytes = self.bytes.get(1320..1320 + 160)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field EventGameObject at source offset 112; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn event_game_object(&self) -> Option<*mut crate::native::client::game::object::GameObject> {
    let bytes = self.bytes.get(112..112 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field EventHandlerInfo at source offset 728; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn event_handler_info(&self) -> Option<*mut crate::native::client::game::event::EventHandlerInfo> {
    let bytes = self.bytes.get(728..728 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field EventItemId at source offset 1112; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn event_item_id(&self) -> Option<u32> {
    let bytes = self.bytes.get(1112..1112 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field EventObjects at source offset 8; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn event_objects(&self) -> Option<crate::native::std::StdSet__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_object_gameobject>{
    let bytes = self.bytes.get(8..8 + 16)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field EventParam at source offset 104; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn event_param(&self) -> Option<u32> {
    let bytes = self.bytes.get(104..104 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field EventSceneModule at source offset 24; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn event_scene_module(&self) -> Option<*mut crate::native::client::game::event::EventSceneModule> {
    let bytes = self.bytes.get(24..24 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field EventType at source offset 100; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
// getter omitted: verified descriptor transport is unavailable; pending metadata is retained
// pending field FestivalId at source offset 8148; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/InstanceContentOceanFishing.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn festival_id(&self) -> Option<u32> {
    let bytes = self.bytes.get(8148..8148 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FinalBossCurrencyA at source offset 3428; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn final_boss_currency_a(&self) -> Option<u16> {
    let bytes = self.bytes.get(3428..3428 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FinalBossCurrencyB at source offset 3430; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn final_boss_currency_b(&self) -> Option<u16> {
    let bytes = self.bytes.get(3430..3430 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FinalBossCurrencyC at source offset 3432; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn final_boss_currency_c(&self) -> Option<u16> {
    let bytes = self.bytes.get(3432..3432 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FinalBossExp at source offset 3384; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn final_boss_exp(&self) -> Option<u32> {
    let bytes = self.bytes.get(3384..3384 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field IconId at source offset 92; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn icon_id(&self) -> Option<u32> {
    let bytes = self.bytes.get(92..92 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field IndividualResult at source offset 9194; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/InstanceContentOceanFishing.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn individual_result(
    &self
  ) -> Option<
    crate::native::client::game::instance_content::instance_content_ocean_fishing_members::IndividualResultStructBytes
  > {
    let bytes = self.bytes.get(9194..9194 + 34)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Info at source offset 32; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn info(&self) -> Option<crate::native::client::game::event::EventHandlerInfo> {
    let bytes = self.bytes.get(32..32 + 56)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field InstanceClearExp at source offset 3412; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn instance_clear_exp(&self) -> Option<u32> {
    let bytes = self.bytes.get(3412..3412 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field InstanceClearGil at source offset 3416; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn instance_clear_gil(&self) -> Option<u32> {
    let bytes = self.bytes.get(3416..3416 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field InstanceContentBuff at source offset 3504; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn instance_content_buff(&self) -> Option<i32> {
    let bytes = self.bytes.get(3504..3504 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field InstanceContentDirector at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn instance_content_director(
    &self
  ) -> Option<crate::native::client::game::instance_content::InstanceContentDirector> {
    let bytes = self.bytes.get(0..0 + 8088)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field InstanceContentRewardItem at source offset 3420; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn instance_content_reward_item(&self) -> Option<u32> {
    let bytes = self.bytes.get(3420..3420 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field InstanceContentTextDataBossEnd at source offset 3480; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn instance_content_text_data_boss_end(&self) -> Option<u32> {
    let bytes = self.bytes.get(3480..3480 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field InstanceContentTextDataBossStart at source offset 3476; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn instance_content_text_data_boss_start(&self) -> Option<u32> {
    let bytes = self.bytes.get(3476..3476 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field InstanceContentTextDataObjectiveEnd at source offset 3492; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn instance_content_text_data_objective_end(&self) -> Option<u32> {
    let bytes = self.bytes.get(3492..3492 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field InstanceContentTextDataObjectiveStart at source offset 3488; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn instance_content_text_data_objective_start(&self) -> Option<u32> {
    let bytes = self.bytes.get(3488..3488 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field InstanceContentTextRowCount at source offset 3328; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn instance_content_text_row_count(&self) -> Option<u32> {
    let bytes = self.bytes.get(3328..3328 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field InstanceContentTextStartRowId at source offset 3324; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn instance_content_text_start_row_id(&self) -> Option<u32> {
    let bytes = self.bytes.get(3324..3324 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field InstanceContentTexts at source offset 3208; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn instance_content_texts(&self) -> Option<*mut crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(3208..3208 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field InstanceContentType at source offset 3534; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
// getter omitted: verified descriptor transport is unavailable; pending metadata is retained
// pending field LGBEventRange at source offset 3472; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn lgb_event_range(&self) -> Option<u32> {
    let bytes = self.bytes.get(3472..3472 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LocalIndexInAllResult at source offset 9193; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/InstanceContentOceanFishing.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn local_index_in_all_result(&self) -> Option<u8> {
    let bytes = self.bytes.get(9193..9193 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LocalPlayerAllResult at source offset 9228; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/InstanceContentOceanFishing.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn local_player_all_result(
    &self
  ) -> Option<crate::native::client::game::instance_content::instance_content_ocean_fishing_members::AllResultStruct>
  {
    let bytes = self.bytes.get(9228..9228 + 40)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LuaClass at source offset 488; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn lua_class(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(488..488 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LuaKey at source offset 592; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn lua_key(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(592..592 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LuaScriptLoader at source offset 448; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn lua_script_loader(
    &self
  ) -> Option<
    crate::native::client::game::event::LuaScriptLoader__ffxivclientstructs_ffxiv_client_game_event_luaeventhandler
  > {
    let bytes = self.bytes.get(448..448 + 40)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LuaScriptVersion at source offset 720; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn lua_script_version(&self) -> Option<u32> {
    let bytes = self.bytes.get(720..720 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LuaState at source offset 440; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn lua_state(&self) -> Option<*mut crate::native::common::lua::LuaState> {
    let bytes = self.bytes.get(440..440 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LuaStatus at source offset 148; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
// getter omitted: verified descriptor transport is unavailable; pending metadata is retained
// pending field LuaTexts at source offset 696; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn lua_texts(
    &self
  ) -> Option<crate::native::std::StdMap__uint__ffxivclientstructs_ffxiv_client_game_event_luaeventhandlerluatext> {
    let bytes = self.bytes.get(696..696 + 16)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LuaThread at source offset 712; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn lua_thread(&self) -> Option<*mut crate::native::common::lua::LuaThread> {
    let bytes = self.bytes.get(712..712 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ManagedSharedGroups at source offset 3552; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn managed_shared_groups(
    &self
  ) -> Option<crate::native::client::game::instance_content::content_director_members::MapEffectList> {
    let bytes = self.bytes.get(3552..3552 + 1544)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MapEffects at source offset 3216; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn map_effects(
    &self
  ) -> Option<*mut crate::native::client::game::instance_content::content_director_members::MapEffectList> {
    let bytes = self.bytes.get(3216..3216 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Mission1Progress at source offset 9684; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/InstanceContentOceanFishing.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn mission1_progress(&self) -> Option<u16> {
    let bytes = self.bytes.get(9684..9684 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Mission1Type at source offset 9672; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/InstanceContentOceanFishing.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn mission1_type(&self) -> Option<u32> {
    let bytes = self.bytes.get(9672..9672 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Mission2Progress at source offset 9686; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/InstanceContentOceanFishing.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn mission2_progress(&self) -> Option<u16> {
    let bytes = self.bytes.get(9686..9686 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Mission2Type at source offset 9676; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/InstanceContentOceanFishing.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn mission2_type(&self) -> Option<u32> {
    let bytes = self.bytes.get(9676..9676 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Mission3Progress at source offset 9688; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/InstanceContentOceanFishing.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn mission3_progress(&self) -> Option<u16> {
    let bytes = self.bytes.get(9688..9688 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Mission3Type at source offset 9680; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/InstanceContentOceanFishing.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn mission3_type(&self) -> Option<u32> {
    let bytes = self.bytes.get(9680..9680 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field NewPlayerBonusA at source offset 3424; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn new_player_bonus_a(&self) -> Option<u16> {
    let bytes = self.bytes.get(3424..3424 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field NewPlayerBonusB at source offset 3426; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn new_player_bonus_b(&self) -> Option<u16> {
    let bytes = self.bytes.get(3426..3426 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field NewPlayerBonusExp at source offset 3380; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn new_player_bonus_exp(&self) -> Option<u32> {
    let bytes = self.bytes.get(3380..3380 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field NewPlayerBonusGil at source offset 3376; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn new_player_bonus_gil(&self) -> Option<u32> {
    let bytes = self.bytes.get(3376..3376 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Objective at source offset 864; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn objective(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(864..864 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Order at source offset 3514; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn order(&self) -> Option<u16> {
    let bytes = self.bytes.get(3514..3514 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field PartyCondition at source offset 3532; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn party_condition(&self) -> Option<i16> {
    let bytes = self.bytes.get(3532..3532 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ReliefText at source offset 968; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn relief_text(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(968..968 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ReqInstance at source offset 3500; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn req_instance(&self) -> Option<u32> {
    let bytes = self.bytes.get(3500..3500 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Scene at source offset 120; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn scene(&self) -> Option<i16> {
    let bytes = self.bytes.get(120..120 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field SceneFlags at source offset 136; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
// getter omitted: verified descriptor transport is unavailable; pending metadata is retained
// pending field SceneGameObject at source offset 128; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn scene_game_object(&self) -> Option<*mut crate::native::client::game::object::GameObject> {
    let bytes = self.bytes.get(128..128 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Sequence at source offset 744; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn sequence(&self) -> Option<u8> {
    let bytes = self.bytes.get(744..744 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field SortKey at source offset 3516; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn sort_key(&self) -> Option<u16> {
    let bytes = self.bytes.get(3516..3516 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field SpectralCurrentActive at source offset 8144; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/InstanceContentOceanFishing.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn spectral_current_active(&self) -> Option<u8> {
    let bytes = self.bytes.get(8144..8144 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Status at source offset 8124; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/InstanceContentOceanFishing.cs
// getter omitted: verified descriptor transport is unavailable; pending metadata is retained
// pending field TimeOffset at source offset 8136; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/InstanceContentOceanFishing.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn time_offset(&self) -> Option<u32> {
    let bytes = self.bytes.get(8136..8136 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Title at source offset 760; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn title(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(760..760 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Unk1FA8 at source offset 8104; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/InstanceContentOceanFishing.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn unk1fa8(&self) -> Option<u32> {
    let bytes = self.bytes.get(8104..8104 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Unk1FAC at source offset 8108; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/InstanceContentOceanFishing.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn unk1fac(&self) -> Option<u8> {
    let bytes = self.bytes.get(8108..8108 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Unk1FB0 at source offset 8112; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/InstanceContentOceanFishing.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn unk1fb0(&self) -> Option<u32> {
    let bytes = self.bytes.get(8112..8112 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Unk1FB4 at source offset 8116; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/InstanceContentOceanFishing.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn unk1fb4(&self) -> Option<u8> {
    let bytes = self.bytes.get(8116..8116 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field VirtualTable at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn virtual_table(&self) -> Option<*mut crate::native::client::game::instance_content::instance_content_ocean_fishing_members::InstanceContentOceanFishingVirtualTable>{
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field WeatherId at source offset 8140; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/InstanceContentOceanFishing.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn weather_id(&self) -> Option<u32> {
    let bytes = self.bytes.get(8140..8140 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field WeekRestriction at source offset 3535; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn week_restriction(&self) -> Option<u8> {
    let bytes = self.bytes.get(3535..3535 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field WinBGM at source offset 3512; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentOceanFishing.Inheritance.InteropGenerator.g.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn win_bgm(&self) -> Option<u16> {
    let bytes = self.bytes.get(3512..3512 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _allResults at source offset 9268; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/InstanceContentOceanFishing.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn _all_results(
    &self
  ) -> Option<
    [crate::native::client::game::instance_content::instance_content_ocean_fishing_members::AllResultStruct; 10]
  > {
    let bytes = self.bytes.get(9268..9268 + 400)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _fishData at source offset 8228; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/InstanceContentOceanFishing.cs
impl<'a> InstanceContentOceanFishingView<'a> {
  pub fn _fish_data(
    &self
  ) -> Option<[crate::native::client::game::instance_content::instance_content_ocean_fishing_members::FishDataStruct; 60]>
  {
    let bytes = self.bytes.get(8228..8228 + 960)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
