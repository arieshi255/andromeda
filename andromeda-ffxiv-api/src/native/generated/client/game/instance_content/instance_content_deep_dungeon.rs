// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct InstanceContentDeepDungeon {
  pub __storage: [u8; 11056]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: ActiveLayoutIndex"]
  pub const ACTIVE_LAYOUT_INDEX_OFFSET: usize = 11047;
  #[doc = "source-name: ActiveLayoutIndex"]
  pub unsafe fn active_layout_index(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTIVE_LAYOUT_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: ActiveLayoutIndex"]
  pub unsafe fn set_active_layout_index(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ACTIVE_LAYOUT_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: ArmorLevel"]
  pub const ARMOR_LEVEL_OFFSET: usize = 8385;
  #[doc = "source-name: ArmorLevel"]
  pub unsafe fn armor_level(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ARMOR_LEVEL_OFFSET).cast())
  }
  #[doc = "source-name: ArmorLevel"]
  pub unsafe fn set_armor_level(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ARMOR_LEVEL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: BonusLootItemId"]
  pub const BONUS_LOOT_ITEM_ID_OFFSET: usize = 8376;
  #[doc = "source-name: BonusLootItemId"]
  pub unsafe fn bonus_loot_item_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BONUS_LOOT_ITEM_ID_OFFSET).cast())
  }
  #[doc = "source-name: BonusLootItemId"]
  pub unsafe fn set_bonus_loot_item_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BONUS_LOOT_ITEM_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: DeepDungeonBanId"]
  pub const DEEP_DUNGEON_BAN_ID_OFFSET: usize = 8403;
  #[doc = "source-name: DeepDungeonBanId"]
  pub unsafe fn deep_dungeon_ban_id(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEEP_DUNGEON_BAN_ID_OFFSET).cast())
  }
  #[doc = "source-name: DeepDungeonBanId"]
  pub unsafe fn set_deep_dungeon_ban_id(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DEEP_DUNGEON_BAN_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: DeepDungeonDangerId"]
  pub const DEEP_DUNGEON_DANGER_ID_OFFSET: usize = 8404;
  #[doc = "source-name: DeepDungeonDangerId"]
  pub unsafe fn deep_dungeon_danger_id(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEEP_DUNGEON_DANGER_ID_OFFSET).cast())
  }
  #[doc = "source-name: DeepDungeonDangerId"]
  pub unsafe fn set_deep_dungeon_danger_id(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DEEP_DUNGEON_DANGER_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: DeepDungeonGimmickEffectIdCurrent"]
  pub const DEEP_DUNGEON_GIMMICK_EFFECT_ID_CURRENT_OFFSET: usize = 8388;
  #[doc = "source-name: DeepDungeonGimmickEffectIdCurrent"]
  pub unsafe fn deep_dungeon_gimmick_effect_id_current(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::DEEP_DUNGEON_GIMMICK_EFFECT_ID_CURRENT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: DeepDungeonGimmickEffectIdCurrent"]
  pub unsafe fn set_deep_dungeon_gimmick_effect_id_current(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DEEP_DUNGEON_GIMMICK_EFFECT_ID_CURRENT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: DeepDungeonGimmickEffectIdNext"]
  pub const DEEP_DUNGEON_GIMMICK_EFFECT_ID_NEXT_OFFSET: usize = 8389;
  #[doc = "source-name: DeepDungeonGimmickEffectIdNext"]
  pub unsafe fn deep_dungeon_gimmick_effect_id_next(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::DEEP_DUNGEON_GIMMICK_EFFECT_ID_NEXT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: DeepDungeonGimmickEffectIdNext"]
  pub unsafe fn set_deep_dungeon_gimmick_effect_id_next(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DEEP_DUNGEON_GIMMICK_EFFECT_ID_NEXT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: DeepDungeonId"]
  pub const DEEP_DUNGEON_ID_OFFSET: usize = 10886;
  #[doc = "source-name: DeepDungeonId"]
  pub unsafe fn deep_dungeon_id(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEEP_DUNGEON_ID_OFFSET).cast())
  }
  #[doc = "source-name: DeepDungeonId"]
  pub unsafe fn set_deep_dungeon_id(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DEEP_DUNGEON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: DeepDungeonStatusId"]
  pub const DEEP_DUNGEON_STATUS_ID_OFFSET: usize = 8402;
  #[doc = "source-name: DeepDungeonStatusId"]
  pub unsafe fn deep_dungeon_status_id(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEEP_DUNGEON_STATUS_ID_OFFSET).cast())
  }
  #[doc = "source-name: DeepDungeonStatusId"]
  pub unsafe fn set_deep_dungeon_status_id(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DEEP_DUNGEON_STATUS_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: Floor"]
  pub const FLOOR_OFFSET: usize = 8380;
  #[doc = "source-name: Floor"]
  pub unsafe fn floor(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLOOR_OFFSET).cast())
  }
  #[doc = "source-name: Floor"]
  pub unsafe fn set_floor(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLOOR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: HoardCount"]
  pub const HOARD_COUNT_OFFSET: usize = 8387;
  #[doc = "source-name: HoardCount"]
  pub unsafe fn hoard_count(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HOARD_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: HoardCount"]
  pub unsafe fn set_hoard_count(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HOARD_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector"]
  pub const INSTANCE_CONTENT_DIRECTOR_OFFSET: usize = 0;
  #[doc = "source-name: InstanceContentDirector"]
  pub unsafe fn instance_content_director(
    &self
  ) -> crate::native::client::game::instance_content::InstanceContentDirector {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::INSTANCE_CONTENT_DIRECTOR_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: InstanceContentDirector"]
  pub unsafe fn set_instance_content_director(
    &mut self,
    value: crate::native::client::game::instance_content::InstanceContentDirector
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INSTANCE_CONTENT_DIRECTOR_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: LayoutInitializationType"]
  pub const LAYOUT_INITIALIZATION_TYPE_OFFSET: usize = 11048;
  #[doc = "source-name: LayoutInitializationType"]
  pub unsafe fn layout_initialization_type(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::LAYOUT_INITIALIZATION_TYPE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: LayoutInitializationType"]
  pub unsafe fn set_layout_initialization_type(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LAYOUT_INITIALIZATION_TYPE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: PassageProgress"]
  pub const PASSAGE_PROGRESS_OFFSET: usize = 8382;
  #[doc = "source-name: PassageProgress"]
  pub unsafe fn passage_progress(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PASSAGE_PROGRESS_OFFSET).cast())
  }
  #[doc = "source-name: PassageProgress"]
  pub unsafe fn set_passage_progress(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PASSAGE_PROGRESS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: ReturnProgress"]
  pub const RETURN_PROGRESS_OFFSET: usize = 8381;
  #[doc = "source-name: ReturnProgress"]
  pub unsafe fn return_progress(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RETURN_PROGRESS_OFFSET).cast())
  }
  #[doc = "source-name: ReturnProgress"]
  pub unsafe fn set_return_progress(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RETURN_PROGRESS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: SyncedGearLevel"]
  pub const SYNCED_GEAR_LEVEL_OFFSET: usize = 8386;
  #[doc = "source-name: SyncedGearLevel"]
  pub unsafe fn synced_gear_level(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SYNCED_GEAR_LEVEL_OFFSET).cast())
  }
  #[doc = "source-name: SyncedGearLevel"]
  pub unsafe fn set_synced_gear_level(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SYNCED_GEAR_LEVEL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::game::instance_content::instance_content_deep_dungeon_members::InstanceContentDeepDungeonVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::instance_content::instance_content_deep_dungeon_members::InstanceContentDeepDungeonVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: WeaponLevel"]
  pub const WEAPON_LEVEL_OFFSET: usize = 8384;
  #[doc = "source-name: WeaponLevel"]
  pub unsafe fn weapon_level(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WEAPON_LEVEL_OFFSET).cast())
  }
  #[doc = "source-name: WeaponLevel"]
  pub unsafe fn set_weapon_level(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::WEAPON_LEVEL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: _chests"]
  pub const _CHESTS_OFFSET: usize = 8328;
  #[doc = "source-name: _chests"]
  pub unsafe fn _chests(
    &self
  ) -> [crate::native::client::game::instance_content::instance_content_deep_dungeon_members::DeepDungeonChestInfo; 16]
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_CHESTS_OFFSET).cast())
  }
  #[doc = "source-name: _chests"]
  pub unsafe fn set__chests(
    &mut self,
    value: [crate::native::client::game::instance_content::instance_content_deep_dungeon_members::DeepDungeonChestInfo;
      16]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_CHESTS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: _items"]
  pub const _ITEMS_OFFSET: usize = 8280;
  #[doc = "source-name: _items"]
  pub unsafe fn _items(
    &self
  ) -> [crate::native::client::game::instance_content::instance_content_deep_dungeon_members::DeepDungeonItemInfo; 16]
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: _items"]
  pub unsafe fn set__items(
    &mut self,
    value: [crate::native::client::game::instance_content::instance_content_deep_dungeon_members::DeepDungeonItemInfo;
      16]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ITEMS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: _magicite"]
  pub const _MAGICITE_OFFSET: usize = 8368;
  #[doc = "source-name: _magicite"]
  pub unsafe fn _magicite(&self) -> [u8; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_MAGICITE_OFFSET).cast())
  }
  #[doc = "source-name: _magicite"]
  pub unsafe fn set__magicite(&mut self, value: [u8; 3]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_MAGICITE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: _mapData"]
  pub const _MAP_DATA_OFFSET: usize = 10996;
  #[doc = "source-name: _mapData"]
  pub unsafe fn _map_data(
    &self
  ) -> [crate::native::client::game::instance_content::instance_content_deep_dungeon_members::RoomFlags; 25] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_MAP_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _mapData"]
  pub unsafe fn set__map_data(
    &mut self,
    value: [crate::native::client::game::instance_content::instance_content_deep_dungeon_members::RoomFlags; 25]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_MAP_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: _party"]
  pub const _PARTY_OFFSET: usize = 8248;
  #[doc = "source-name: _party"]
  pub unsafe fn _party(
    &self
  ) -> [crate::native::client::game::instance_content::instance_content_deep_dungeon_members::DeepDungeonPartyInfo; 4]
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_PARTY_OFFSET).cast())
  }
  #[doc = "source-name: _party"]
  pub unsafe fn set__party(
    &mut self,
    value: [crate::native::client::game::instance_content::instance_content_deep_dungeon_members::DeepDungeonPartyInfo;
      4]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_PARTY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.BGM"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_BGM_OFFSET: usize = 3510;
  #[doc = "source-name: InstanceContentDirector.BGM"]
  pub unsafe fn base_instance_content_director_bgm_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_BGM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.BNpcBaseBoss"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_B_NPC_BASE_BOSS_OFFSET: usize = 3484;
  #[doc = "source-name: InstanceContentDirector.BNpcBaseBoss"]
  pub unsafe fn base_instance_content_director_b_npc_base_boss_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_B_NPC_BASE_BOSS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.BossCurrencyA0"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_CURRENCY_A0_OFFSET: usize = 3434;
  #[doc = "source-name: InstanceContentDirector.BossCurrencyA0"]
  pub unsafe fn base_instance_content_director_boss_currency_a0_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_CURRENCY_A0_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.BossCurrencyA1"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_CURRENCY_A1_OFFSET: usize = 3436;
  #[doc = "source-name: InstanceContentDirector.BossCurrencyA1"]
  pub unsafe fn base_instance_content_director_boss_currency_a1_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_CURRENCY_A1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.BossCurrencyA2"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_CURRENCY_A2_OFFSET: usize = 3438;
  #[doc = "source-name: InstanceContentDirector.BossCurrencyA2"]
  pub unsafe fn base_instance_content_director_boss_currency_a2_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_CURRENCY_A2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.BossCurrencyA3"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_CURRENCY_A3_OFFSET: usize = 3440;
  #[doc = "source-name: InstanceContentDirector.BossCurrencyA3"]
  pub unsafe fn base_instance_content_director_boss_currency_a3_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_CURRENCY_A3_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.BossCurrencyA4"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_CURRENCY_A4_OFFSET: usize = 3442;
  #[doc = "source-name: InstanceContentDirector.BossCurrencyA4"]
  pub unsafe fn base_instance_content_director_boss_currency_a4_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_CURRENCY_A4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.BossCurrencyB0"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_CURRENCY_B0_OFFSET: usize = 3444;
  #[doc = "source-name: InstanceContentDirector.BossCurrencyB0"]
  pub unsafe fn base_instance_content_director_boss_currency_b0_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_CURRENCY_B0_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.BossCurrencyB1"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_CURRENCY_B1_OFFSET: usize = 3446;
  #[doc = "source-name: InstanceContentDirector.BossCurrencyB1"]
  pub unsafe fn base_instance_content_director_boss_currency_b1_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_CURRENCY_B1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.BossCurrencyB2"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_CURRENCY_B2_OFFSET: usize = 3448;
  #[doc = "source-name: InstanceContentDirector.BossCurrencyB2"]
  pub unsafe fn base_instance_content_director_boss_currency_b2_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_CURRENCY_B2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.BossCurrencyB3"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_CURRENCY_B3_OFFSET: usize = 3450;
  #[doc = "source-name: InstanceContentDirector.BossCurrencyB3"]
  pub unsafe fn base_instance_content_director_boss_currency_b3_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_CURRENCY_B3_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.BossCurrencyB4"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_CURRENCY_B4_OFFSET: usize = 3452;
  #[doc = "source-name: InstanceContentDirector.BossCurrencyB4"]
  pub unsafe fn base_instance_content_director_boss_currency_b4_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_CURRENCY_B4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.BossCurrencyC0"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_CURRENCY_C0_OFFSET: usize = 3454;
  #[doc = "source-name: InstanceContentDirector.BossCurrencyC0"]
  pub unsafe fn base_instance_content_director_boss_currency_c0_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_CURRENCY_C0_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.BossCurrencyC1"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_CURRENCY_C1_OFFSET: usize = 3456;
  #[doc = "source-name: InstanceContentDirector.BossCurrencyC1"]
  pub unsafe fn base_instance_content_director_boss_currency_c1_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_CURRENCY_C1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.BossCurrencyC2"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_CURRENCY_C2_OFFSET: usize = 3458;
  #[doc = "source-name: InstanceContentDirector.BossCurrencyC2"]
  pub unsafe fn base_instance_content_director_boss_currency_c2_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_CURRENCY_C2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.BossCurrencyC3"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_CURRENCY_C3_OFFSET: usize = 3460;
  #[doc = "source-name: InstanceContentDirector.BossCurrencyC3"]
  pub unsafe fn base_instance_content_director_boss_currency_c3_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_CURRENCY_C3_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.BossCurrencyC4"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_CURRENCY_C4_OFFSET: usize = 3462;
  #[doc = "source-name: InstanceContentDirector.BossCurrencyC4"]
  pub unsafe fn base_instance_content_director_boss_currency_c4_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_CURRENCY_C4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.BossExp0"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_EXP0_OFFSET: usize = 3392;
  #[doc = "source-name: InstanceContentDirector.BossExp0"]
  pub unsafe fn base_instance_content_director_boss_exp0_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_EXP0_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.BossExp1"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_EXP1_OFFSET: usize = 3396;
  #[doc = "source-name: InstanceContentDirector.BossExp1"]
  pub unsafe fn base_instance_content_director_boss_exp1_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_EXP1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.BossExp2"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_EXP2_OFFSET: usize = 3400;
  #[doc = "source-name: InstanceContentDirector.BossExp2"]
  pub unsafe fn base_instance_content_director_boss_exp2_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_EXP2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.BossExp3"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_EXP3_OFFSET: usize = 3404;
  #[doc = "source-name: InstanceContentDirector.BossExp3"]
  pub unsafe fn base_instance_content_director_boss_exp3_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_EXP3_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.BossExp4"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_EXP4_OFFSET: usize = 3408;
  #[doc = "source-name: InstanceContentDirector.BossExp4"]
  pub unsafe fn base_instance_content_director_boss_exp4_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_BOSS_EXP4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.Colosseum"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_COLOSSEUM_OFFSET: usize = 3536;
  #[doc = "source-name: InstanceContentDirector.Colosseum"]
  pub unsafe fn base_instance_content_director_colosseum_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_COLOSSEUM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.ContentDirector"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_CONTENT_DIRECTOR_OFFSET: usize = 0;
  #[doc = "source-name: InstanceContentDirector.ContentDirector"]
  pub unsafe fn base_instance_content_director_content_director_ptr(
    &self
  ) -> *const crate::native::client::game::instance_content::ContentDirector {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_CONTENT_DIRECTOR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.ContentFlags"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_CONTENT_FLAGS_OFFSET: usize = 740;
  #[doc = "source-name: InstanceContentDirector.ContentFlags"]
  pub unsafe fn base_instance_content_director_content_flags_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_CONTENT_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.ContentId"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_CONTENT_ID_OFFSET: usize = 736;
  #[doc = "source-name: InstanceContentDirector.ContentId"]
  pub unsafe fn base_instance_content_director_content_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_CONTENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.ContentTimeLeft"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_CONTENT_TIME_LEFT_OFFSET: usize = 3312;
  #[doc = "source-name: InstanceContentDirector.ContentTimeLeft"]
  pub unsafe fn base_instance_content_director_content_time_left_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_CONTENT_TIME_LEFT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.ContentTimeMax"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_CONTENT_TIME_MAX_OFFSET: usize = 3508;
  #[doc = "source-name: InstanceContentDirector.ContentTimeMax"]
  pub unsafe fn base_instance_content_director_content_time_max_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_CONTENT_TIME_MAX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.ContentTypeRowId"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_CONTENT_TYPE_ROW_ID_OFFSET: usize = 1254;
  #[doc = "source-name: InstanceContentDirector.ContentTypeRowId"]
  pub unsafe fn base_instance_content_director_content_type_row_id_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_CONTENT_TYPE_ROW_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.CustomDefineSheet"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_CUSTOM_DEFINE_SHEET_OFFSET: usize = 192;
  #[doc = "source-name: InstanceContentDirector.CustomDefineSheet"]
  pub unsafe fn base_instance_content_director_custom_define_sheet_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_CUSTOM_DEFINE_SHEET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.CustomDefineSheetName"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_CUSTOM_DEFINE_SHEET_NAME_OFFSET: usize = 200;
  #[doc = "source-name: InstanceContentDirector.CustomDefineSheetName"]
  pub unsafe fn base_instance_content_director_custom_define_sheet_name_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_CUSTOM_DEFINE_SHEET_NAME_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.CustomDefineSheetRowCount"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_CUSTOM_DEFINE_SHEET_ROW_COUNT_OFFSET: usize = 328;
  #[doc = "source-name: InstanceContentDirector.CustomDefineSheetRowCount"]
  pub unsafe fn base_instance_content_director_custom_define_sheet_row_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_CUSTOM_DEFINE_SHEET_ROW_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.CustomDefineSheetWaiter"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_CUSTOM_DEFINE_SHEET_WAITER_OFFSET: usize = 184;
  #[doc = "source-name: InstanceContentDirector.CustomDefineSheetWaiter"]
  pub unsafe fn base_instance_content_director_custom_define_sheet_waiter_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheetWaiter {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_CUSTOM_DEFINE_SHEET_WAITER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.Cutscene"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_CUTSCENE_OFFSET: usize = 3468;
  #[doc = "source-name: InstanceContentDirector.Cutscene"]
  pub unsafe fn base_instance_content_director_cutscene_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_CUTSCENE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.DirectorEndTimestamp"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_DIRECTOR_END_TIMESTAMP_OFFSET: usize = 1080;
  #[doc = "source-name: InstanceContentDirector.DirectorEndTimestamp"]
  pub unsafe fn base_instance_content_director_director_end_timestamp_ptr(&self) -> *const i64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_DIRECTOR_END_TIMESTAMP_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.DirectorStartTimestamp"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_DIRECTOR_START_TIMESTAMP_OFFSET: usize = 1072;
  #[doc = "source-name: InstanceContentDirector.DirectorStartTimestamp"]
  pub unsafe fn base_instance_content_director_director_start_timestamp_ptr(&self) -> *const i64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_DIRECTOR_START_TIMESTAMP_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.DirectorTodos"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_DIRECTOR_TODOS_OFFSET: usize = 1088;
  #[doc = "source-name: InstanceContentDirector.DirectorTodos"]
  pub unsafe fn base_instance_content_director_director_todos_ptr(
    &self
  ) -> *const crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_event_directortodo {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_DIRECTOR_TODOS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.DutyActionManager"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_DUTY_ACTION_MANAGER_OFFSET: usize = 1320;
  #[doc = "source-name: InstanceContentDirector.DutyActionManager"]
  pub unsafe fn base_instance_content_director_duty_action_manager_ptr(
    &self
  ) -> *const crate::native::client::game::DutyActionManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_DUTY_ACTION_MANAGER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.EventGameObject"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_EVENT_GAME_OBJECT_OFFSET: usize = 112;
  #[doc = "source-name: InstanceContentDirector.EventGameObject"]
  pub unsafe fn base_instance_content_director_event_game_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_EVENT_GAME_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.EventHandlerInfo"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_EVENT_HANDLER_INFO_OFFSET: usize = 728;
  #[doc = "source-name: InstanceContentDirector.EventHandlerInfo"]
  pub unsafe fn base_instance_content_director_event_handler_info_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::EventHandlerInfo {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_EVENT_HANDLER_INFO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.EventItemId"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_EVENT_ITEM_ID_OFFSET: usize = 1112;
  #[doc = "source-name: InstanceContentDirector.EventItemId"]
  pub unsafe fn base_instance_content_director_event_item_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_EVENT_ITEM_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.EventObjects"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_EVENT_OBJECTS_OFFSET: usize = 8;
  #[doc = "source-name: InstanceContentDirector.EventObjects"]  pub unsafe fn base_instance_content_director_event_objects_ptr(&self) -> *const crate::native::std::StdSet__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_object_gameobject{
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_EVENT_OBJECTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.EventParam"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_EVENT_PARAM_OFFSET: usize = 104;
  #[doc = "source-name: InstanceContentDirector.EventParam"]
  pub unsafe fn base_instance_content_director_event_param_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_EVENT_PARAM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.EventSceneModule"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_EVENT_SCENE_MODULE_OFFSET: usize = 24;
  #[doc = "source-name: InstanceContentDirector.EventSceneModule"]
  pub unsafe fn base_instance_content_director_event_scene_module_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::EventSceneModule {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_EVENT_SCENE_MODULE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.EventType"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_EVENT_TYPE_OFFSET: usize = 100;
  #[doc = "source-name: InstanceContentDirector.EventType"]
  pub unsafe fn base_instance_content_director_event_type_ptr(
    &self
  ) -> *const crate::native::client::game::event::EventType {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_EVENT_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.FinalBossCurrencyA"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_FINAL_BOSS_CURRENCY_A_OFFSET: usize = 3428;
  #[doc = "source-name: InstanceContentDirector.FinalBossCurrencyA"]
  pub unsafe fn base_instance_content_director_final_boss_currency_a_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_FINAL_BOSS_CURRENCY_A_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.FinalBossCurrencyB"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_FINAL_BOSS_CURRENCY_B_OFFSET: usize = 3430;
  #[doc = "source-name: InstanceContentDirector.FinalBossCurrencyB"]
  pub unsafe fn base_instance_content_director_final_boss_currency_b_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_FINAL_BOSS_CURRENCY_B_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.FinalBossCurrencyC"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_FINAL_BOSS_CURRENCY_C_OFFSET: usize = 3432;
  #[doc = "source-name: InstanceContentDirector.FinalBossCurrencyC"]
  pub unsafe fn base_instance_content_director_final_boss_currency_c_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_FINAL_BOSS_CURRENCY_C_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.FinalBossExp"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_FINAL_BOSS_EXP_OFFSET: usize = 3384;
  #[doc = "source-name: InstanceContentDirector.FinalBossExp"]
  pub unsafe fn base_instance_content_director_final_boss_exp_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_FINAL_BOSS_EXP_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.IconId"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_ICON_ID_OFFSET: usize = 92;
  #[doc = "source-name: InstanceContentDirector.IconId"]
  pub unsafe fn base_instance_content_director_icon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_ICON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.Info"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_INFO_OFFSET: usize = 32;
  #[doc = "source-name: InstanceContentDirector.Info"]
  pub unsafe fn base_instance_content_director_info_ptr(
    &self
  ) -> *const crate::native::client::game::event::EventHandlerInfo {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_INFO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.InstanceClearExp"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_INSTANCE_CLEAR_EXP_OFFSET: usize = 3412;
  #[doc = "source-name: InstanceContentDirector.InstanceClearExp"]
  pub unsafe fn base_instance_content_director_instance_clear_exp_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_INSTANCE_CLEAR_EXP_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.InstanceClearGil"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_INSTANCE_CLEAR_GIL_OFFSET: usize = 3416;
  #[doc = "source-name: InstanceContentDirector.InstanceClearGil"]
  pub unsafe fn base_instance_content_director_instance_clear_gil_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_INSTANCE_CLEAR_GIL_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.InstanceContentBuff"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_INSTANCE_CONTENT_BUFF_OFFSET: usize = 3504;
  #[doc = "source-name: InstanceContentDirector.InstanceContentBuff"]
  pub unsafe fn base_instance_content_director_instance_content_buff_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_INSTANCE_CONTENT_BUFF_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.InstanceContentRewardItem"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_INSTANCE_CONTENT_REWARD_ITEM_OFFSET: usize = 3420;
  #[doc = "source-name: InstanceContentDirector.InstanceContentRewardItem"]
  pub unsafe fn base_instance_content_director_instance_content_reward_item_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_INSTANCE_CONTENT_REWARD_ITEM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.InstanceContentTextDataBossEnd"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_INSTANCE_CONTENT_TEXT_DATA_BOSS_END_OFFSET: usize = 3480;
  #[doc = "source-name: InstanceContentDirector.InstanceContentTextDataBossEnd"]
  pub unsafe fn base_instance_content_director_instance_content_text_data_boss_end_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_INSTANCE_CONTENT_TEXT_DATA_BOSS_END_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.InstanceContentTextDataBossStart"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_INSTANCE_CONTENT_TEXT_DATA_BOSS_START_OFFSET: usize = 3476;
  #[doc = "source-name: InstanceContentDirector.InstanceContentTextDataBossStart"]
  pub unsafe fn base_instance_content_director_instance_content_text_data_boss_start_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_INSTANCE_CONTENT_TEXT_DATA_BOSS_START_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.InstanceContentTextDataObjectiveEnd"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_INSTANCE_CONTENT_TEXT_DATA_OBJECTIVE_END_OFFSET: usize = 3492;
  #[doc = "source-name: InstanceContentDirector.InstanceContentTextDataObjectiveEnd"]
  pub unsafe fn base_instance_content_director_instance_content_text_data_objective_end_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_INSTANCE_CONTENT_TEXT_DATA_OBJECTIVE_END_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.InstanceContentTextDataObjectiveStart"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_INSTANCE_CONTENT_TEXT_DATA_OBJECTIVE_START_OFFSET: usize = 3488;
  #[doc = "source-name: InstanceContentDirector.InstanceContentTextDataObjectiveStart"]
  pub unsafe fn base_instance_content_director_instance_content_text_data_objective_start_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_INSTANCE_CONTENT_TEXT_DATA_OBJECTIVE_START_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.InstanceContentTextRowCount"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_INSTANCE_CONTENT_TEXT_ROW_COUNT_OFFSET: usize = 3328;
  #[doc = "source-name: InstanceContentDirector.InstanceContentTextRowCount"]
  pub unsafe fn base_instance_content_director_instance_content_text_row_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_INSTANCE_CONTENT_TEXT_ROW_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.InstanceContentTextStartRowId"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_INSTANCE_CONTENT_TEXT_START_ROW_ID_OFFSET: usize = 3324;
  #[doc = "source-name: InstanceContentDirector.InstanceContentTextStartRowId"]
  pub unsafe fn base_instance_content_director_instance_content_text_start_row_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_INSTANCE_CONTENT_TEXT_START_ROW_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.InstanceContentTexts"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_INSTANCE_CONTENT_TEXTS_OFFSET: usize = 3208;
  #[doc = "source-name: InstanceContentDirector.InstanceContentTexts"]
  pub unsafe fn base_instance_content_director_instance_content_texts_ptr(
    &self
  ) -> *const *mut crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_INSTANCE_CONTENT_TEXTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.InstanceContentType"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_INSTANCE_CONTENT_TYPE_OFFSET: usize = 3534;
  #[doc = "source-name: InstanceContentDirector.InstanceContentType"]
  pub unsafe fn base_instance_content_director_instance_content_type_ptr(
    &self
  ) -> *const crate::native::client::game::instance_content::InstanceContentType {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_INSTANCE_CONTENT_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.LGBEventRange"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_LGB_EVENT_RANGE_OFFSET: usize = 3472;
  #[doc = "source-name: InstanceContentDirector.LGBEventRange"]
  pub unsafe fn base_instance_content_director_lgb_event_range_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_LGB_EVENT_RANGE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.LuaClass"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_LUA_CLASS_OFFSET: usize = 488;
  #[doc = "source-name: InstanceContentDirector.LuaClass"]
  pub unsafe fn base_instance_content_director_lua_class_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_LUA_CLASS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.LuaKey"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_LUA_KEY_OFFSET: usize = 592;
  #[doc = "source-name: InstanceContentDirector.LuaKey"]
  pub unsafe fn base_instance_content_director_lua_key_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_LUA_KEY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.LuaScriptLoader"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_LUA_SCRIPT_LOADER_OFFSET: usize = 448;
  #[doc = "source-name: InstanceContentDirector.LuaScriptLoader"]  pub unsafe fn base_instance_content_director_lua_script_loader_ptr(&self) -> *const crate::native::client::game::event::LuaScriptLoader__ffxivclientstructs_ffxiv_client_game_event_luaeventhandler{
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_LUA_SCRIPT_LOADER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.LuaScriptVersion"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_LUA_SCRIPT_VERSION_OFFSET: usize = 720;
  #[doc = "source-name: InstanceContentDirector.LuaScriptVersion"]
  pub unsafe fn base_instance_content_director_lua_script_version_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_LUA_SCRIPT_VERSION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.LuaState"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_LUA_STATE_OFFSET: usize = 440;
  #[doc = "source-name: InstanceContentDirector.LuaState"]
  pub unsafe fn base_instance_content_director_lua_state_ptr(
    &self
  ) -> *const *mut crate::native::common::lua::LuaState {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_LUA_STATE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.LuaStatus"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_LUA_STATUS_OFFSET: usize = 148;
  #[doc = "source-name: InstanceContentDirector.LuaStatus"]
  pub unsafe fn base_instance_content_director_lua_status_ptr(&self) -> *const crate::native::common::lua::LuaStatus {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_LUA_STATUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.LuaTexts"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_LUA_TEXTS_OFFSET: usize = 696;
  #[doc = "source-name: InstanceContentDirector.LuaTexts"]
  pub unsafe fn base_instance_content_director_lua_texts_ptr(
    &self
  ) -> *const crate::native::std::StdMap__uint__ffxivclientstructs_ffxiv_client_game_event_luaeventhandlerluatext {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_LUA_TEXTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.LuaThread"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_LUA_THREAD_OFFSET: usize = 712;
  #[doc = "source-name: InstanceContentDirector.LuaThread"]
  pub unsafe fn base_instance_content_director_lua_thread_ptr(
    &self
  ) -> *const *mut crate::native::common::lua::LuaThread {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_LUA_THREAD_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.ManagedSharedGroups"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_MANAGED_SHARED_GROUPS_OFFSET: usize = 3552;
  #[doc = "source-name: InstanceContentDirector.ManagedSharedGroups"]
  pub unsafe fn base_instance_content_director_managed_shared_groups_ptr(
    &self
  ) -> *const crate::native::client::game::instance_content::content_director_members::MapEffectList {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_MANAGED_SHARED_GROUPS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.MapEffects"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_MAP_EFFECTS_OFFSET: usize = 3216;
  #[doc = "source-name: InstanceContentDirector.MapEffects"]
  pub unsafe fn base_instance_content_director_map_effects_ptr(
    &self
  ) -> *const *mut crate::native::client::game::instance_content::content_director_members::MapEffectList {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_MAP_EFFECTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.NewPlayerBonusA"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_NEW_PLAYER_BONUS_A_OFFSET: usize = 3424;
  #[doc = "source-name: InstanceContentDirector.NewPlayerBonusA"]
  pub unsafe fn base_instance_content_director_new_player_bonus_a_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_NEW_PLAYER_BONUS_A_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.NewPlayerBonusB"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_NEW_PLAYER_BONUS_B_OFFSET: usize = 3426;
  #[doc = "source-name: InstanceContentDirector.NewPlayerBonusB"]
  pub unsafe fn base_instance_content_director_new_player_bonus_b_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_NEW_PLAYER_BONUS_B_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.NewPlayerBonusExp"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_NEW_PLAYER_BONUS_EXP_OFFSET: usize = 3380;
  #[doc = "source-name: InstanceContentDirector.NewPlayerBonusExp"]
  pub unsafe fn base_instance_content_director_new_player_bonus_exp_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_NEW_PLAYER_BONUS_EXP_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.NewPlayerBonusGil"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_NEW_PLAYER_BONUS_GIL_OFFSET: usize = 3376;
  #[doc = "source-name: InstanceContentDirector.NewPlayerBonusGil"]
  pub unsafe fn base_instance_content_director_new_player_bonus_gil_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_NEW_PLAYER_BONUS_GIL_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.Objective"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_OBJECTIVE_OFFSET: usize = 864;
  #[doc = "source-name: InstanceContentDirector.Objective"]
  pub unsafe fn base_instance_content_director_objective_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_OBJECTIVE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.Order"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_ORDER_OFFSET: usize = 3514;
  #[doc = "source-name: InstanceContentDirector.Order"]
  pub unsafe fn base_instance_content_director_order_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_ORDER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.PartyCondition"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_PARTY_CONDITION_OFFSET: usize = 3532;
  #[doc = "source-name: InstanceContentDirector.PartyCondition"]
  pub unsafe fn base_instance_content_director_party_condition_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_PARTY_CONDITION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.ReliefText"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_RELIEF_TEXT_OFFSET: usize = 968;
  #[doc = "source-name: InstanceContentDirector.ReliefText"]
  pub unsafe fn base_instance_content_director_relief_text_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_RELIEF_TEXT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.ReqInstance"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_REQ_INSTANCE_OFFSET: usize = 3500;
  #[doc = "source-name: InstanceContentDirector.ReqInstance"]
  pub unsafe fn base_instance_content_director_req_instance_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_REQ_INSTANCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.Scene"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_SCENE_OFFSET: usize = 120;
  #[doc = "source-name: InstanceContentDirector.Scene"]
  pub unsafe fn base_instance_content_director_scene_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_SCENE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.SceneFlags"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_SCENE_FLAGS_OFFSET: usize = 136;
  #[doc = "source-name: InstanceContentDirector.SceneFlags"]
  pub unsafe fn base_instance_content_director_scene_flags_ptr(
    &self
  ) -> *const crate::native::client::game::event::SceneFlag {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_SCENE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.SceneGameObject"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_SCENE_GAME_OBJECT_OFFSET: usize = 128;
  #[doc = "source-name: InstanceContentDirector.SceneGameObject"]
  pub unsafe fn base_instance_content_director_scene_game_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_SCENE_GAME_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.Sequence"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_SEQUENCE_OFFSET: usize = 744;
  #[doc = "source-name: InstanceContentDirector.Sequence"]
  pub unsafe fn base_instance_content_director_sequence_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_SEQUENCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.SortKey"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_SORT_KEY_OFFSET: usize = 3516;
  #[doc = "source-name: InstanceContentDirector.SortKey"]
  pub unsafe fn base_instance_content_director_sort_key_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_SORT_KEY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.Title"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_TITLE_OFFSET: usize = 760;
  #[doc = "source-name: InstanceContentDirector.Title"]
  pub unsafe fn base_instance_content_director_title_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_TITLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.Unknown0"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_UNKNOWN0_OFFSET: usize = 3388;
  #[doc = "source-name: InstanceContentDirector.Unknown0"]
  pub unsafe fn base_instance_content_director_unknown0_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_UNKNOWN0_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.Unknown1"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_UNKNOWN1_OFFSET: usize = 3464;
  #[doc = "source-name: InstanceContentDirector.Unknown1"]
  pub unsafe fn base_instance_content_director_unknown1_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_UNKNOWN1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.Unknown10"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_UNKNOWN10_OFFSET: usize = 3538;
  #[doc = "source-name: InstanceContentDirector.Unknown10"]
  pub unsafe fn base_instance_content_director_unknown10_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_UNKNOWN10_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.Unknown11"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_UNKNOWN11_OFFSET: usize = 3539;
  #[doc = "source-name: InstanceContentDirector.Unknown11"]
  pub unsafe fn base_instance_content_director_unknown11_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_UNKNOWN11_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.Unknown12"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_UNKNOWN12_OFFSET: usize = 3540;
  #[doc = "source-name: InstanceContentDirector.Unknown12"]
  pub unsafe fn base_instance_content_director_unknown12_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_UNKNOWN12_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.Unknown13"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_UNKNOWN13_OFFSET: usize = 3542;
  #[doc = "source-name: InstanceContentDirector.Unknown13"]
  pub unsafe fn base_instance_content_director_unknown13_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_UNKNOWN13_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.Unknown14_Unknown15_Unknown16_Unknown17_Unknown18"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_UNKNOWN14_UNKNOWN15_UNKNOWN16_UNKNOWN17_UNKNOWN18_OFFSET: usize = 3543;
  #[doc = "source-name: InstanceContentDirector.Unknown14_Unknown15_Unknown16_Unknown17_Unknown18"]
  pub unsafe fn base_instance_content_director_unknown14_unknown15_unknown16_unknown17_unknown18_ptr(
    &self
  ) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_UNKNOWN14_UNKNOWN15_UNKNOWN16_UNKNOWN17_UNKNOWN18_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.Unknown19"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_UNKNOWN19_OFFSET: usize = 3541;
  #[doc = "source-name: InstanceContentDirector.Unknown19"]
  pub unsafe fn base_instance_content_director_unknown19_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_UNKNOWN19_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.Unknown2"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_UNKNOWN2_OFFSET: usize = 3496;
  #[doc = "source-name: InstanceContentDirector.Unknown2"]
  pub unsafe fn base_instance_content_director_unknown2_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_UNKNOWN2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.Unknown20"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_UNKNOWN20_OFFSET: usize = 3466;
  #[doc = "source-name: InstanceContentDirector.Unknown20"]
  pub unsafe fn base_instance_content_director_unknown20_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_UNKNOWN20_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.Unknown3"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_UNKNOWN3_OFFSET: usize = 3518;
  #[doc = "source-name: InstanceContentDirector.Unknown3"]
  pub unsafe fn base_instance_content_director_unknown3_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_UNKNOWN3_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.Unknown4"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_UNKNOWN4_OFFSET: usize = 3520;
  #[doc = "source-name: InstanceContentDirector.Unknown4"]
  pub unsafe fn base_instance_content_director_unknown4_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_UNKNOWN4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.Unknown5"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_UNKNOWN5_OFFSET: usize = 3522;
  #[doc = "source-name: InstanceContentDirector.Unknown5"]
  pub unsafe fn base_instance_content_director_unknown5_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_UNKNOWN5_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.Unknown6"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_UNKNOWN6_OFFSET: usize = 3524;
  #[doc = "source-name: InstanceContentDirector.Unknown6"]
  pub unsafe fn base_instance_content_director_unknown6_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_UNKNOWN6_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.Unknown7"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_UNKNOWN7_OFFSET: usize = 3526;
  #[doc = "source-name: InstanceContentDirector.Unknown7"]
  pub unsafe fn base_instance_content_director_unknown7_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_UNKNOWN7_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.Unknown8"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_UNKNOWN8_OFFSET: usize = 3528;
  #[doc = "source-name: InstanceContentDirector.Unknown8"]
  pub unsafe fn base_instance_content_director_unknown8_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_UNKNOWN8_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.Unknown9"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_UNKNOWN9_OFFSET: usize = 3537;
  #[doc = "source-name: InstanceContentDirector.Unknown9"]
  pub unsafe fn base_instance_content_director_unknown9_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_UNKNOWN9_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.Unknown_70"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_UNKNOWN_70_OFFSET: usize = 3530;
  #[doc = "source-name: InstanceContentDirector.Unknown_70"]
  pub unsafe fn base_instance_content_director_unknown_70_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_UNKNOWN_70_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.VirtualTable"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: InstanceContentDirector.VirtualTable"]  pub unsafe fn base_instance_content_director_virtual_table_ptr(&self) -> *const *mut crate::native::client::game::instance_content::instance_content_director_members::InstanceContentDirectorVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.WeekRestriction"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_WEEK_RESTRICTION_OFFSET: usize = 3535;
  #[doc = "source-name: InstanceContentDirector.WeekRestriction"]
  pub unsafe fn base_instance_content_director_week_restriction_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_WEEK_RESTRICTION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector.WinBGM"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR_WIN_BGM_OFFSET: usize = 3512;
  #[doc = "source-name: InstanceContentDirector.WinBGM"]
  pub unsafe fn base_instance_content_director_win_bgm_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR_WIN_BGM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentDeepDungeon {
  #[doc = "source-name: InstanceContentDirector._commonInstanceContentTexts"]
  pub const BASE_INSTANCE_CONTENT_DIRECTOR__COMMON_INSTANCE_CONTENT_TEXTS_OFFSET: usize = 6752;
  #[doc = "source-name: InstanceContentDirector._commonInstanceContentTexts"]
  pub unsafe fn base_instance_content_director__common_instance_content_texts_ptr(
    &self
  ) -> *const [crate::native::client::system::string::Utf8String; 12] {
    (self as *const Self as *const u8)
      .add(Self::BASE_INSTANCE_CONTENT_DIRECTOR__COMMON_INSTANCE_CONTENT_TEXTS_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::instance_content::InstanceContentDeepDungeon {
  /// source-name: UsePomander
  /// Generated native callable for UsePomander.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn use_pomander_c60490b8a0<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    slot: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c60490b8a060>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, slot) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::instance_content::InstanceContentDeepDungeon {
  /// source-name: UseStone
  /// Generated native callable for UseStone.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn use_stone_e949d46248<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    slot: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e949d46248fc>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, slot) });
    }
  }
}