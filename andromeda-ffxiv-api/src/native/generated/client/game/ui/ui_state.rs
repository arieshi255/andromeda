// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[doc = "Source explicit layout descriptor; not a measured Rust value layout"]
#[repr(C)]
pub struct UIState {
  _descriptor: [u8; 0],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIState {
  pub const SOURCE_DECLARED_EXTENT: usize = 107520;
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
  pub const HOTBAR_SOURCE_OFFSET: usize = 0;
  pub const HATE_SOURCE_OFFSET: usize = 8;
  pub const HATER_SOURCE_OFFSET: usize = 272;
  pub const CHAIN_SOURCE_OFFSET: usize = 2584;
  pub const WEAPON_STATE_SOURCE_OFFSET: usize = 2592;
  pub const PLAYER_STATE_SOURCE_OFFSET: usize = 2616;
  pub const REVIVE_SOURCE_OFFSET: usize = 4960;
  pub const INSPECT_SOURCE_OFFSET: usize = 5008;
  pub const TELEPO_SOURCE_OFFSET: usize = 5680;
  pub const CABINET_SOURCE_OFFSET: usize = 5768;
  pub const ACHIEVEMENT_SOURCE_OFFSET: usize = 5800;
  pub const BUDDY_SOURCE_OFFSET: usize = 7920;
  pub const PV_P_PROFILE_SOURCE_OFFSET: usize = 17132;
  pub const UNK4378_SOURCE_OFFSET: usize = 17272;
  pub const CONTENTS_NOTE_SOURCE_OFFSET: usize = 17280;
  pub const RELIC_NOTE_SOURCE_OFFSET: usize = 17464;
  pub const MATERIA_TRADE_SOURCE_OFFSET: usize = 17488;
  pub const PUBLIC_INSTANCE_SOURCE_OFFSET: usize = 17560;
  pub const RELIC_SPHERE_UPGRADE_SOURCE_OFFSET: usize = 17600;
  pub const DAILY_QUEST_SUPPLY_SOURCE_OFFSET: usize = 17720;
  pub const RIDE_PILLON_SOURCE_OFFSET: usize = 18720;
  pub const LOOT_SOURCE_OFFSET: usize = 18784;
  pub const GATHERING_NOTE_SOURCE_OFFSET: usize = 20544;
  pub const RECIPE_NOTE_SOURCE_OFFSET: usize = 22376;
  pub const FISHING_NOTE_SOURCE_OFFSET: usize = 25256;
  pub const FISH_RECORD_SOURCE_OFFSET: usize = 25480;
  pub const JOURNAL_SOURCE_OFFSET: usize = 26304;
  pub const QUEST_UI_SOURCE_OFFSET: usize = 44584;
  pub const QUEST_TODO_LIST_SOURCE_OFFSET: usize = 48680;
  pub const NPC_TRADE_SOURCE_OFFSET: usize = 49768;
  pub const DIRECTOR_TODO_SOURCE_OFFSET: usize = 50576;
  pub const FATE_DIRECTOR_TODO_SOURCE_OFFSET: usize = 50904;
  pub const MASSIVE_PC_CONTENT_TODO_SOURCE_OFFSET: usize = 51232;
  pub const MAP_SOURCE_OFFSET: usize = 51568;
  pub const MARKING_CONTROLLER_SOURCE_OFFSET: usize = 67984;
  pub const LIMIT_BREAK_CONTROLLER_SOURCE_OFFSET: usize = 68720;
  pub const TITLE_CONTROLLER_SOURCE_OFFSET: usize = 68736;
  pub const TITLE_LIST_SOURCE_OFFSET: usize = 68744;
  pub const GC_SUPPLY_SOURCE_OFFSET: usize = 68904;
  pub const INSTANCE_CONTENT_SOURCE_OFFSET: usize = 80208;
  pub const GUILD_ORDER_REWARD_SOURCE_OFFSET: usize = 80328;
  pub const CONTENTS_FINDER_SOURCE_OFFSET: usize = 80424;
  pub const WEDDING_SOURCE_OFFSET: usize = 80600;
  pub const MOB_HUNT_SOURCE_OFFSET: usize = 80704;
  pub const WEATHER_FORECAST_SOURCE_OFFSET: usize = 81200;
  pub const TRIPLE_TRIAD_SOURCE_OFFSET: usize = 81240;
  pub const EUREKA_ELEMENTAL_EDIT_SOURCE_OFFSET: usize = 87432;
  pub const LOVM_RANKING_SOURCE_OFFSET: usize = 87456;
  pub const COLLECTABLES_SHOP_SOURCE_OFFSET: usize = 94688;
  pub const QTE_SOURCE_OFFSET: usize = 95448;
  pub const EMJ_SOURCE_OFFSET: usize = 95488;
  pub const NPC_YELL_SOURCE_OFFSET: usize = 95544;
  pub const CHARA_CARD_SOURCE_OFFSET: usize = 105864;
  pub const CLIENT_SELECT_DATA_CONFIG_FLAGS_SOURCE_OFFSET: usize = 106448;
  pub const CURRENT_GLAMOUR_ERRORS_BITMASK_SOURCE_OFFSET: usize = 106450;
  pub const CURRENT_ITEM_LEVEL_SOURCE_OFFSET: usize = 106452;
  pub const NEXT_MAP_ALLOWANCE_TIMESTAMP_SOURCE_OFFSET: usize = 106464;
  pub const NEXT_CHALLENGE_LOG_RESET_TIMESTAMP_SOURCE_OFFSET: usize = 106472;
  pub const _UNLOCK_LINKS_SOURCE_OFFSET: usize = 106484;
  pub const _UNLOCKED_AETHERYTES_SOURCE_OFFSET: usize = 106576;
  pub const _UNLOCKED_HOW_TOS_SOURCE_OFFSET: usize = 106606;
  pub const _UNLOCKED_COMPANIONS_SOURCE_OFFSET: usize = 106644;
  pub const _UNLOCKED_CHOCOBO_TAXI_STANDS_SOURCE_OFFSET: usize = 106719;
  pub const _SEEN_CUTSCENES_SOURCE_OFFSET: usize = 106731;
  pub const _UNLOCKED_TRIPLE_TRIAD_CARDS_SOURCE_OFFSET: usize = 106915;
  pub const UNLOCKED_TRIPLE_TRIAD_CARDS_COUNT_SOURCE_OFFSET: usize = 106976;
  pub const _BEATEN_TRIPLE_TRIAD_RESIDENTS_SOURCE_OFFSET: usize = 106984;
  pub const TERRITORY_TYPE_TRANSIENT_OFFSET_Z_SOURCE_OFFSET: usize = 107002;
  pub const BEGINNER_GUIDE_FLAGS_SOURCE_OFFSET: usize = 107006;
  pub const BATTLE_EFFECT_SELF_SOURCE_OFFSET: usize = 107007;
  pub const BATTLE_EFFECT_PARTY_SOURCE_OFFSET: usize = 107008;
  pub const BATTLE_EFFECT_OTHER_SOURCE_OFFSET: usize = 107009;
  pub const BATTLE_EFFECT_PV_P_ENEMY_PC_SOURCE_OFFSET: usize = 107011;
  pub const UNLOCKED_COMPANIONS_COUNT_SOURCE_OFFSET: usize = 107016;
  pub const TERRITORY_TYPE_TRANSIENT_ROW_LOADED_SOURCE_OFFSET: usize = 107513;
  pub const GM_RANK_SOURCE_OFFSET: usize = 107515;
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
pub struct UIStateView<'a> {
  bytes: &'a [u8],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  pub const SOURCE_DECLARED_EXTENT: usize = 107520;
  pub fn new(bytes: &'a [u8]) -> core::option::Option<Self> {
    bytes.get(..Self::SOURCE_DECLARED_EXTENT).map(|_| Self { bytes })
  }
  pub fn from_slice(bytes: &'a [u8]) -> core::option::Option<Self> {
    Self::new(bytes)
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    &self.bytes[..Self::SOURCE_DECLARED_EXTENT]
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
pub struct UIStateAddressView {
  address: *mut u8,
  available: usize,
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub const SOURCE_DECLARED_EXTENT: usize = 107520;
  /// Constructed from the original native object address; no byte copy is made.
  pub unsafe fn from_address(address: *mut u8, available: usize) -> core::option::Option<Self> {
    if address.is_null() || available < Self::SOURCE_DECLARED_EXTENT {
      None
    } else {
      Some(Self { address, available })
    }
  }
  pub unsafe fn from_address_range(address: *mut u8, available: usize) -> core::option::Option<Self> {
    if address.is_null() || available == 0 {
      None
    } else {
      Some(Self { address, available })
    }
  }
  pub fn address(&self) -> *mut u8 {
    self.address
  }
  fn field_address(&self, offset: usize, width: usize) -> core::option::Option<*mut u8> {
    if self.address.is_null() || offset > self.available || width > self.available - offset {
      None
    } else {
      Some(unsafe { self.address.add(offset) })
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn hotbar_address(&self) -> core::option::Option<*mut crate::native::client::game::ui::Hotbar> {
    let field = self.field_address(0, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn hate_address(&self) -> core::option::Option<*mut crate::native::client::game::ui::Hate> {
    let field = self.field_address(8, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn hater_address(&self) -> core::option::Option<*mut crate::native::client::game::ui::Hater> {
    let field = self.field_address(272, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn chain_address(&self) -> core::option::Option<*mut crate::native::client::game::ui::Chain> {
    let field = self.field_address(2584, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn weapon_state_address(&self) -> core::option::Option<*mut crate::native::client::game::ui::WeaponState> {
    let field = self.field_address(2592, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn player_state_address(&self) -> core::option::Option<*mut crate::native::client::game::ui::PlayerState> {
    let field = self.field_address(2616, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn revive_address(&self) -> core::option::Option<*mut crate::native::client::game::ui::Revive> {
    let field = self.field_address(4960, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn inspect_address(&self) -> core::option::Option<*mut crate::native::client::game::ui::Inspect> {
    let field = self.field_address(5008, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn telepo_address(&self) -> core::option::Option<*mut crate::native::client::game::ui::Telepo> {
    let field = self.field_address(5680, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn cabinet_address(&self) -> core::option::Option<*mut crate::native::client::game::ui::Cabinet> {
    let field = self.field_address(5768, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn achievement_address(&self) -> core::option::Option<*mut crate::native::client::game::ui::Achievement> {
    let field = self.field_address(5800, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn buddy_address(&self) -> core::option::Option<*mut crate::native::client::game::ui::Buddy> {
    let field = self.field_address(7920, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn pv_p_profile_address(&self) -> core::option::Option<*mut crate::native::client::game::ui::PvPProfile> {
    let field = self.field_address(17132, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn contents_note_address(
    &self,
  ) -> core::option::Option<*mut crate::native::client::game::ui::ContentsNote> {
    let field = self.field_address(17280, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn relic_note_address(&self) -> core::option::Option<*mut crate::native::client::game::ui::RelicNote> {
    let field = self.field_address(17464, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn materia_trade_address(
    &self,
  ) -> core::option::Option<*mut crate::native::client::game::ui::MateriaTrade> {
    let field = self.field_address(17488, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn public_instance_address(
    &self,
  ) -> core::option::Option<*mut crate::native::client::game::ui::PublicInstance> {
    let field = self.field_address(17560, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn relic_sphere_upgrade_address(
    &self,
  ) -> core::option::Option<*mut crate::native::client::game::ui::RelicSphereUpgrade> {
    let field = self.field_address(17600, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn daily_quest_supply_address(
    &self,
  ) -> core::option::Option<*mut crate::native::client::game::ui::DailyQuestSupply> {
    let field = self.field_address(17720, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn ride_pillon_address(&self) -> core::option::Option<*mut crate::native::client::game::ui::RidePillon> {
    let field = self.field_address(18720, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn loot_address(&self) -> core::option::Option<*mut crate::native::client::game::ui::Loot> {
    let field = self.field_address(18784, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn gathering_note_address(
    &self,
  ) -> core::option::Option<*mut crate::native::client::game::ui::GatheringNote> {
    let field = self.field_address(20544, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn recipe_note_address(&self) -> core::option::Option<*mut crate::native::client::game::ui::RecipeNote> {
    let field = self.field_address(22376, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn fishing_note_address(&self) -> core::option::Option<*mut crate::native::client::game::ui::FishingNote> {
    let field = self.field_address(25256, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn fish_record_address(&self) -> core::option::Option<*mut crate::native::client::game::ui::FishRecord> {
    let field = self.field_address(25480, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn journal_address(&self) -> core::option::Option<*mut crate::native::client::game::ui::Journal> {
    let field = self.field_address(26304, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn quest_ui_address(&self) -> core::option::Option<*mut crate::native::client::game::ui::QuestUI> {
    let field = self.field_address(44584, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn quest_todo_list_address(
    &self,
  ) -> core::option::Option<*mut crate::native::client::game::ui::QuestTodoList> {
    let field = self.field_address(48680, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn npc_trade_address(&self) -> core::option::Option<*mut crate::native::client::game::ui::NpcTrade> {
    let field = self.field_address(49768, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn director_todo_address(
    &self,
  ) -> core::option::Option<*mut crate::native::client::game::ui::DirectorTodo> {
    let field = self.field_address(50576, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn fate_director_todo_address(
    &self,
  ) -> core::option::Option<*mut crate::native::client::game::ui::DirectorTodo> {
    let field = self.field_address(50904, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn massive_pc_content_todo_address(
    &self,
  ) -> core::option::Option<*mut crate::native::client::game::ui::MassivePcContentTodo> {
    let field = self.field_address(51232, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn map_address(&self) -> core::option::Option<*mut crate::native::client::game::ui::Map> {
    let field = self.field_address(51568, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn marking_controller_address(
    &self,
  ) -> core::option::Option<*mut crate::native::client::game::ui::MarkingController> {
    let field = self.field_address(67984, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn limit_break_controller_address(
    &self,
  ) -> core::option::Option<*mut crate::native::client::game::ui::LimitBreakController> {
    let field = self.field_address(68720, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn title_controller_address(
    &self,
  ) -> core::option::Option<*mut crate::native::client::game::TitleController> {
    let field = self.field_address(68736, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn title_list_address(&self) -> core::option::Option<*mut crate::native::client::game::TitleList> {
    let field = self.field_address(68744, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn gc_supply_address(&self) -> core::option::Option<*mut crate::native::client::game::ui::GCSupply> {
    let field = self.field_address(68904, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn instance_content_address(
    &self,
  ) -> core::option::Option<*mut crate::native::client::game::ui::InstanceContent> {
    let field = self.field_address(80208, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn guild_order_reward_address(
    &self,
  ) -> core::option::Option<*mut crate::native::client::game::ui::GuildOrderReward> {
    let field = self.field_address(80328, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn contents_finder_address(
    &self,
  ) -> core::option::Option<*mut crate::native::client::game::ui::ContentsFinder> {
    let field = self.field_address(80424, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn wedding_address(&self) -> core::option::Option<*mut crate::native::client::game::ui::Wedding> {
    let field = self.field_address(80600, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn mob_hunt_address(&self) -> core::option::Option<*mut crate::native::client::game::ui::MobHunt> {
    let field = self.field_address(80704, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn weather_forecast_address(
    &self,
  ) -> core::option::Option<*mut crate::native::client::game::ui::WeatherForecast> {
    let field = self.field_address(81200, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn triple_triad_address(&self) -> core::option::Option<*mut crate::native::client::game::ui::TripleTriad> {
    let field = self.field_address(81240, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn eureka_elemental_edit_address(
    &self,
  ) -> core::option::Option<*mut crate::native::client::game::ui::EurekaElementalEdit> {
    let field = self.field_address(87432, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn lovm_ranking_address(&self) -> core::option::Option<*mut crate::native::client::game::ui::LovmRanking> {
    let field = self.field_address(87456, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn collectables_shop_address(
    &self,
  ) -> core::option::Option<*mut crate::native::client::game::ui::CollectablesShop> {
    let field = self.field_address(94688, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn qte_address(&self) -> core::option::Option<*mut crate::native::client::game::ui::QTE> {
    let field = self.field_address(95448, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn emj_address(&self) -> core::option::Option<*mut crate::native::client::game::ui::Emj> {
    let field = self.field_address(95488, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn npc_yell_address(&self) -> core::option::Option<*mut crate::native::client::game::ui::NpcYell> {
    let field = self.field_address(95544, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIStateAddressView {
  pub unsafe fn chara_card_address(&self) -> core::option::Option<*mut crate::native::client::game::ui::CharaCard> {
    let field = self.field_address(105864, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: Hotbar"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn hotbar_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(0..0 + 8)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: Hate"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn hate_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(8..8 + 264)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: Hater"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn hater_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(272..272 + 2312)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: Chain"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn chain_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(2584..2584 + 8)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: WeaponState"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn weapon_state_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(2592..2592 + 24)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: PlayerState"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn player_state_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(2616..2616 + 2344)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: Revive"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn revive_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(4960..4960 + 48)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: Inspect"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn inspect_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(5008..5008 + 672)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: Telepo"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn telepo_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(5680..5680 + 88)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: Cabinet"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn cabinet_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(5768..5768 + 32)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: Achievement"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn achievement_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(5800..5800 + 2120)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: Buddy"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn buddy_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(7920..7920 + 9212)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: PvPProfile"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn pv_p_profile_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(17132..17132 + 140)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: Unk4378"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn unk4378_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(17272..17272 + 8)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: ContentsNote"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn contents_note_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(17280..17280 + 184)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: RelicNote"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn relic_note_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(17464..17464 + 24)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: MateriaTrade"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn materia_trade_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(17488..17488 + 72)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: PublicInstance"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn public_instance_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(17560..17560 + 40)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: RelicSphereUpgrade"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn relic_sphere_upgrade_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(17600..17600 + 120)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: DailyQuestSupply"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn daily_quest_supply_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(17720..17720 + 1000)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: RidePillon"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn ride_pillon_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(18720..18720 + 64)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: Loot"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn loot_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(18784..18784 + 1760)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: GatheringNote"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn gathering_note_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(20544..20544 + 1832)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: RecipeNote"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn recipe_note_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(22376..22376 + 2880)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: FishingNote"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn fishing_note_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(25256..25256 + 224)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: FishRecord"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn fish_record_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(25480..25480 + 824)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: Journal"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn journal_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(26304..26304 + 18280)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: QuestUI"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn quest_ui_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(44584..44584 + 4096)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: QuestTodoList"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn quest_todo_list_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(48680..48680 + 1088)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: NpcTrade"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn npc_trade_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(49768..49768 + 808)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: DirectorTodo"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn director_todo_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(50576..50576 + 328)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: FateDirectorTodo"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn fate_director_todo_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(50904..50904 + 328)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: MassivePcContentTodo"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn massive_pc_content_todo_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(51232..51232 + 336)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: Map"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn map_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(51568..51568 + 16416)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: MarkingController"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn marking_controller_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(67984..67984 + 736)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: LimitBreakController"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn limit_break_controller_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(68720..68720 + 16)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: TitleController"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn title_controller_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(68736..68736 + 8)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: TitleList"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn title_list_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(68744..68744 + 160)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: GCSupply"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn gc_supply_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(68904..68904 + 11304)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: InstanceContent"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn instance_content_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(80208..80208 + 120)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: GuildOrderReward"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn guild_order_reward_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(80328..80328 + 96)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: ContentsFinder"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn contents_finder_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(80424..80424 + 176)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: Wedding"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn wedding_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(80600..80600 + 104)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: MobHunt"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn mob_hunt_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(80704..80704 + 496)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: WeatherForecast"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn weather_forecast_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(81200..81200 + 40)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: TripleTriad"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn triple_triad_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(81240..81240 + 6192)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: EurekaElementalEdit"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn eureka_elemental_edit_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(87432..87432 + 24)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: LovmRanking"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn lovm_ranking_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(87456..87456 + 7232)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: CollectablesShop"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn collectables_shop_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(94688..94688 + 760)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: QTE"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn qte_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(95448..95448 + 40)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: Emj"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn emj_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(95488..95488 + 56)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: NpcYell"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn npc_yell_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(95544..95544 + 10320)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: CharaCard"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn chara_card_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(105864..105864 + 584)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: ClientSelectDataConfigFlags"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn client_select_data_config_flags_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(106448..106448 + 2)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: CurrentGlamourErrorsBitmask"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn current_glamour_errors_bitmask_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(106450..106450 + 2)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: CurrentItemLevel"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn current_item_level_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(106452..106452 + 12)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: NextMapAllowanceTimestamp"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn next_map_allowance_timestamp_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(106464..106464 + 8)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: NextChallengeLogResetTimestamp"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn next_challenge_log_reset_timestamp_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(106472..106472 + 12)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: _unlockLinks"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn _unlock_links_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(106484..106484 + 92)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: _unlockedAetherytes"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn _unlocked_aetherytes_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(106576..106576 + 30)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: _unlockedHowTos"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn _unlocked_how_tos_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(106606..106606 + 38)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: _unlockedCompanions"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn _unlocked_companions_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(106644..106644 + 75)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: _unlockedChocoboTaxiStands"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn _unlocked_chocobo_taxi_stands_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(106719..106719 + 12)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: _seenCutscenes"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn _seen_cutscenes_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(106731..106731 + 184)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: _unlockedTripleTriadCards"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn _unlocked_triple_triad_cards_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(106915..106915 + 61)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: UnlockedTripleTriadCardsCount"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn unlocked_triple_triad_cards_count_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(106976..106976 + 8)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: _beatenTripleTriadResidents"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn _beaten_triple_triad_residents_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(106984..106984 + 18)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: TerritoryTypeTransientOffsetZ"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn territory_type_transient_offset_z_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(107002..107002 + 4)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: BeginnerGuideFlags"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn beginner_guide_flags_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(107006..107006 + 1)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: BattleEffectSelf"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn battle_effect_self_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(107007..107007 + 1)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: BattleEffectParty"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn battle_effect_party_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(107008..107008 + 1)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: BattleEffectOther"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn battle_effect_other_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(107009..107009 + 2)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: BattleEffectPvPEnemyPc"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn battle_effect_pv_p_enemy_pc_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(107011..107011 + 5)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: UnlockedCompanionsCount"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn unlocked_companions_count_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(107016..107016 + 497)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: TerritoryTypeTransientRowLoaded"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn territory_type_transient_row_loaded_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(107513..107513 + 2)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIStateView<'a> {
  #[doc = "source-name: GMRank"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn gm_rank_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(107515..107515 + 5)
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::UIState {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_64793a1c1e<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
  ) -> core::result::Result<
    core::option::Option<crate::native::support::ValidatedDataAddress>,
    crate::native::support::ContextError,
  > {
    let prepared = context.prepare_data::<crate::native::presence_metadata::Binding_64793a1c1e85>()?;
    prepared.revalidate(context)
  }
}
