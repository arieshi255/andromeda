// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.Game.UI.UIState: missing-layout-oracle
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct UIState;
pub struct UIStateView<'a> {
  bytes: &'a [u8]
}
impl<'a> UIStateView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field Achievement at source offset 5800; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn achievement(&self) -> Option<crate::native::client::game::ui::Achievement> {
    let bytes = self.bytes.get(5800..5800 + 2120)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field BattleEffectOther at source offset 107009; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn battle_effect_other(&self) -> Option<u8> {
    let bytes = self.bytes.get(107009..107009 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field BattleEffectParty at source offset 107008; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn battle_effect_party(&self) -> Option<u8> {
    let bytes = self.bytes.get(107008..107008 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field BattleEffectPvPEnemyPc at source offset 107011; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn battle_effect_pv_p_enemy_pc(&self) -> Option<u8> {
    let bytes = self.bytes.get(107011..107011 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field BattleEffectSelf at source offset 107007; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn battle_effect_self(&self) -> Option<u8> {
    let bytes = self.bytes.get(107007..107007 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field BeginnerGuideFlags at source offset 107006; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn beginner_guide_flags(&self) -> Option<u8> {
    let bytes = self.bytes.get(107006..107006 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Buddy at source offset 7920; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn buddy(&self) -> Option<crate::native::client::game::ui::BuddyBytes> {
    let bytes = self.bytes.get(7920..7920 + 9212)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Cabinet at source offset 5768; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn cabinet(&self) -> Option<crate::native::client::game::ui::Cabinet> {
    let bytes = self.bytes.get(5768..5768 + 32)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Chain at source offset 2584; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn chain(&self) -> Option<crate::native::client::game::ui::Chain> {
    let bytes = self.bytes.get(2584..2584 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CharaCard at source offset 105864; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn chara_card(&self) -> Option<crate::native::client::game::ui::CharaCard> {
    let bytes = self.bytes.get(105864..105864 + 496)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ClientSelectDataConfigFlags at source offset 106448; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
// getter omitted: verified descriptor transport is unavailable; pending metadata is retained
// pending field CollectablesShop at source offset 94688; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn collectables_shop(&self) -> Option<crate::native::client::game::ui::CollectablesShop> {
    let bytes = self.bytes.get(94688..94688 + 728)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ContentsFinder at source offset 80424; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn contents_finder(&self) -> Option<crate::native::client::game::ui::ContentsFinder> {
    let bytes = self.bytes.get(80424..80424 + 176)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ContentsNote at source offset 17280; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn contents_note(&self) -> Option<crate::native::client::game::ui::ContentsNote> {
    let bytes = self.bytes.get(17280..17280 + 184)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CurrentGlamourErrorsBitmask at source offset 106450; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn current_glamour_errors_bitmask(&self) -> Option<u16> {
    let bytes = self.bytes.get(106450..106450 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CurrentItemLevel at source offset 106452; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn current_item_level(&self) -> Option<u16> {
    let bytes = self.bytes.get(106452..106452 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field DailyQuestSupply at source offset 17720; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn daily_quest_supply(&self) -> Option<crate::native::client::game::ui::DailyQuestSupply> {
    let bytes = self.bytes.get(17720..17720 + 1000)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field DirectorTodo at source offset 50576; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn director_todo(&self) -> Option<crate::native::client::game::ui::DirectorTodo> {
    let bytes = self.bytes.get(50576..50576 + 328)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Emj at source offset 95488; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn emj(&self) -> Option<crate::native::client::game::ui::Emj> {
    let bytes = self.bytes.get(95488..95488 + 56)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field EurekaElementalEdit at source offset 87432; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn eureka_elemental_edit(&self) -> Option<crate::native::client::game::ui::EurekaElementalEdit> {
    let bytes = self.bytes.get(87432..87432 + 24)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FateDirectorTodo at source offset 50904; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn fate_director_todo(&self) -> Option<crate::native::client::game::ui::DirectorTodo> {
    let bytes = self.bytes.get(50904..50904 + 328)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FishRecord at source offset 25480; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn fish_record(&self) -> Option<crate::native::client::game::ui::FishRecord> {
    let bytes = self.bytes.get(25480..25480 + 824)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FishingNote at source offset 25256; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn fishing_note(&self) -> Option<crate::native::client::game::ui::FishingNote> {
    let bytes = self.bytes.get(25256..25256 + 224)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field GCSupply at source offset 68904; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn gc_supply(&self) -> Option<crate::native::client::game::ui::GCSupply> {
    let bytes = self.bytes.get(68904..68904 + 11304)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field GMRank at source offset 107515; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn gm_rank(&self) -> Option<u8> {
    let bytes = self.bytes.get(107515..107515 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field GatheringNote at source offset 20544; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn gathering_note(&self) -> Option<crate::native::client::game::ui::GatheringNote> {
    let bytes = self.bytes.get(20544..20544 + 1832)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field GuildOrderReward at source offset 80328; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn guild_order_reward(&self) -> Option<crate::native::client::game::ui::GuildOrderReward> {
    let bytes = self.bytes.get(80328..80328 + 96)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Hate at source offset 8; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn hate(&self) -> Option<crate::native::client::game::ui::Hate> {
    let bytes = self.bytes.get(8..8 + 264)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Hater at source offset 272; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn hater(&self) -> Option<crate::native::client::game::ui::Hater> {
    let bytes = self.bytes.get(272..272 + 2312)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Hotbar at source offset 0; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn hotbar(&self) -> Option<crate::native::client::game::ui::Hotbar> {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Inspect at source offset 5008; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn inspect(&self) -> Option<crate::native::client::game::ui::Inspect> {
    let bytes = self.bytes.get(5008..5008 + 672)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field InstanceContent at source offset 80208; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn instance_content(&self) -> Option<crate::native::client::game::ui::InstanceContent> {
    let bytes = self.bytes.get(80208..80208 + 120)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Journal at source offset 26304; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn journal(&self) -> Option<crate::native::client::game::ui::Journal> {
    let bytes = self.bytes.get(26304..26304 + 18280)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LimitBreakController at source offset 68720; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn limit_break_controller(&self) -> Option<crate::native::client::game::ui::LimitBreakController> {
    let bytes = self.bytes.get(68720..68720 + 16)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Loot at source offset 18784; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn loot(&self) -> Option<crate::native::client::game::ui::Loot> {
    let bytes = self.bytes.get(18784..18784 + 1760)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LovmRanking at source offset 87456; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn lovm_ranking(&self) -> Option<crate::native::client::game::ui::LovmRanking> {
    let bytes = self.bytes.get(87456..87456 + 7228)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Map at source offset 51568; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn map(&self) -> Option<crate::native::client::game::ui::Map> {
    let bytes = self.bytes.get(51568..51568 + 16416)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MarkingController at source offset 67984; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn marking_controller(&self) -> Option<crate::native::client::game::ui::MarkingController> {
    let bytes = self.bytes.get(67984..67984 + 736)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MassivePcContentTodo at source offset 51232; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn massive_pc_content_todo(&self) -> Option<crate::native::client::game::ui::MassivePcContentTodo> {
    let bytes = self.bytes.get(51232..51232 + 336)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MateriaTrade at source offset 17488; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn materia_trade(&self) -> Option<crate::native::client::game::ui::MateriaTrade> {
    let bytes = self.bytes.get(17488..17488 + 72)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MobHunt at source offset 80704; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn mob_hunt(&self) -> Option<crate::native::client::game::ui::MobHunt> {
    let bytes = self.bytes.get(80704..80704 + 496)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field NextChallengeLogResetTimestamp at source offset 106472; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn next_challenge_log_reset_timestamp(&self) -> Option<i64> {
    let bytes = self.bytes.get(106472..106472 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field NextMapAllowanceTimestamp at source offset 106464; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn next_map_allowance_timestamp(&self) -> Option<i64> {
    let bytes = self.bytes.get(106464..106464 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field NpcTrade at source offset 49768; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn npc_trade(&self) -> Option<crate::native::client::game::ui::NpcTrade> {
    let bytes = self.bytes.get(49768..49768 + 808)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field NpcYell at source offset 95544; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn npc_yell(&self) -> Option<crate::native::client::game::ui::NpcYell> {
    let bytes = self.bytes.get(95544..95544 + 10320)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field PlayerState at source offset 2616; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn player_state(&self) -> Option<crate::native::client::game::ui::PlayerState> {
    let bytes = self.bytes.get(2616..2616 + 2344)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field PublicInstance at source offset 17560; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn public_instance(&self) -> Option<crate::native::client::game::ui::PublicInstance> {
    let bytes = self.bytes.get(17560..17560 + 40)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field PvPProfile at source offset 17132; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn pv_p_profile(&self) -> Option<crate::native::client::game::ui::PvPProfile> {
    let bytes = self.bytes.get(17132..17132 + 140)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field QTE at source offset 95448; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn qte(&self) -> Option<crate::native::client::game::ui::QTE> {
    let bytes = self.bytes.get(95448..95448 + 40)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field QuestTodoList at source offset 48680; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn quest_todo_list(&self) -> Option<crate::native::client::game::ui::QuestTodoList> {
    let bytes = self.bytes.get(48680..48680 + 1088)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field QuestUI at source offset 44584; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn quest_ui(&self) -> Option<crate::native::client::game::ui::QuestUI> {
    let bytes = self.bytes.get(44584..44584 + 4096)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field RecipeNote at source offset 22376; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn recipe_note(&self) -> Option<crate::native::client::game::ui::RecipeNote> {
    let bytes = self.bytes.get(22376..22376 + 2880)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field RelicNote at source offset 17464; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn relic_note(&self) -> Option<crate::native::client::game::ui::RelicNote> {
    let bytes = self.bytes.get(17464..17464 + 24)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field RelicSphereUpgrade at source offset 17600; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn relic_sphere_upgrade(&self) -> Option<crate::native::client::game::ui::RelicSphereUpgrade> {
    let bytes = self.bytes.get(17600..17600 + 120)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Revive at source offset 4960; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn revive(&self) -> Option<crate::native::client::game::ui::Revive> {
    let bytes = self.bytes.get(4960..4960 + 48)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field RidePillon at source offset 18720; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn ride_pillon(&self) -> Option<crate::native::client::game::ui::RidePillon> {
    let bytes = self.bytes.get(18720..18720 + 64)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Telepo at source offset 5680; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn telepo(&self) -> Option<crate::native::client::game::ui::Telepo> {
    let bytes = self.bytes.get(5680..5680 + 88)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TerritoryTypeTransientOffsetZ at source offset 107002; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn territory_type_transient_offset_z(&self) -> Option<i32> {
    let bytes = self.bytes.get(107002..107002 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TerritoryTypeTransientRowLoaded at source offset 107513; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn territory_type_transient_row_loaded(&self) -> Option<u8> {
    let bytes = self.bytes.get(107513..107513 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TitleController at source offset 68736; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn title_controller(&self) -> Option<crate::native::client::game::TitleController> {
    let bytes = self.bytes.get(68736..68736 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TitleList at source offset 68744; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn title_list(&self) -> Option<crate::native::client::game::TitleList> {
    let bytes = self.bytes.get(68744..68744 + 128)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TripleTriad at source offset 81240; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn triple_triad(&self) -> Option<crate::native::client::game::ui::TripleTriad> {
    let bytes = self.bytes.get(81240..81240 + 6192)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Unk4378 at source offset 17272; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn unk4378(&self) -> Option<*mut core::ffi::c_void> {
    let bytes = self.bytes.get(17272..17272 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UnlockedCompanionsCount at source offset 107016; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn unlocked_companions_count(&self) -> Option<u32> {
    let bytes = self.bytes.get(107016..107016 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UnlockedTripleTriadCardsCount at source offset 106976; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn unlocked_triple_triad_cards_count(&self) -> Option<u64> {
    let bytes = self.bytes.get(106976..106976 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field WeaponState at source offset 2592; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn weapon_state(&self) -> Option<crate::native::client::game::ui::WeaponState> {
    let bytes = self.bytes.get(2592..2592 + 24)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field WeatherForecast at source offset 81200; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn weather_forecast(&self) -> Option<crate::native::client::game::ui::WeatherForecast> {
    let bytes = self.bytes.get(81200..81200 + 32)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Wedding at source offset 80600; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn wedding(&self) -> Option<crate::native::client::game::ui::Wedding> {
    let bytes = self.bytes.get(80600..80600 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _beatenTripleTriadResidents at source offset 106984; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn _beaten_triple_triad_residents(&self) -> Option<[u8; 17]> {
    let bytes = self.bytes.get(106984..106984 + 17)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _seenCutscenes at source offset 106731; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn _seen_cutscenes(&self) -> Option<[u8; 183]> {
    let bytes = self.bytes.get(106731..106731 + 183)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _unlockLinks at source offset 106484; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn _unlock_links(&self) -> Option<[u8; 92]> {
    let bytes = self.bytes.get(106484..106484 + 92)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _unlockedAetherytes at source offset 106576; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn _unlocked_aetherytes(&self) -> Option<[u8; 30]> {
    let bytes = self.bytes.get(106576..106576 + 30)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _unlockedChocoboTaxiStands at source offset 106719; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn _unlocked_chocobo_taxi_stands(&self) -> Option<[u8; 12]> {
    let bytes = self.bytes.get(106719..106719 + 12)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _unlockedCompanions at source offset 106644; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn _unlocked_companions(&self) -> Option<[u8; 75]> {
    let bytes = self.bytes.get(106644..106644 + 75)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _unlockedHowTos at source offset 106606; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn _unlocked_how_tos(&self) -> Option<[u8; 38]> {
    let bytes = self.bytes.get(106606..106606 + 38)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _unlockedTripleTriadCards at source offset 106915; provenance: FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs
impl<'a> UIStateView<'a> {
  pub fn _unlocked_triple_triad_cards(&self) -> Option<[u8; 60]> {
    let bytes = self.bytes.get(106915..106915 + 60)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
