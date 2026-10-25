// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _completedCrystallineConflicts"]
  pub const _COMPLETED_CRYSTALLINE_CONFLICTS_OFFSET: usize = 1833;
  #[doc = "source-name: _completedCrystallineConflicts"]
  pub unsafe fn _completed_crystalline_conflicts(&self) -> [u8; 3] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_COMPLETED_CRYSTALLINE_CONFLICTS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _completedCrystallineConflicts"]
  pub unsafe fn set__completed_crystalline_conflicts(&mut self, value: [u8; 3]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_COMPLETED_CRYSTALLINE_CONFLICTS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _completedDungeons"]
  pub const _COMPLETED_DUNGEONS_OFFSET: usize = 1791;
  #[doc = "source-name: _completedDungeons"]
  pub unsafe fn _completed_dungeons(&self) -> [u8; 18] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_COMPLETED_DUNGEONS_OFFSET).cast())
  }
  #[doc = "source-name: _completedDungeons"]
  pub unsafe fn set__completed_dungeons(&mut self, value: [u8; 18]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_COMPLETED_DUNGEONS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _completedFrontlines"]
  pub const _COMPLETED_FRONTLINES_OFFSET: usize = 1836;
  #[doc = "source-name: _completedFrontlines"]
  pub unsafe fn _completed_frontlines(&self) -> [u8; 2] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_COMPLETED_FRONTLINES_OFFSET).cast())
  }
  #[doc = "source-name: _completedFrontlines"]
  pub unsafe fn set__completed_frontlines(&mut self, value: [u8; 2]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_COMPLETED_FRONTLINES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _completedGuildOrders"]
  pub const _COMPLETED_GUILD_ORDERS_OFFSET: usize = 1809;
  #[doc = "source-name: _completedGuildOrders"]
  pub unsafe fn _completed_guild_orders(&self) -> [u8; 10] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_COMPLETED_GUILD_ORDERS_OFFSET).cast())
  }
  #[doc = "source-name: _completedGuildOrders"]
  pub unsafe fn set__completed_guild_orders(&mut self, value: [u8; 10]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_COMPLETED_GUILD_ORDERS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _completedMaskedCarnivale"]
  pub const _COMPLETED_MASKED_CARNIVALE_OFFSET: usize = 1676;
  #[doc = "source-name: _completedMaskedCarnivale"]
  pub unsafe fn _completed_masked_carnivale(&self) -> [u8; 4] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_COMPLETED_MASKED_CARNIVALE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _completedMaskedCarnivale"]
  pub unsafe fn set__completed_masked_carnivale(&mut self, value: [u8; 4]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_COMPLETED_MASKED_CARNIVALE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _completedMiscContent"]
  pub const _COMPLETED_MISC_CONTENT_OFFSET: usize = 1843;
  #[doc = "source-name: _completedMiscContent"]
  pub unsafe fn _completed_misc_content(&self) -> [u8; 4] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_COMPLETED_MISC_CONTENT_OFFSET).cast())
  }
  #[doc = "source-name: _completedMiscContent"]
  pub unsafe fn set__completed_misc_content(&mut self, value: [u8; 4]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_COMPLETED_MISC_CONTENT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _completedRaids"]
  pub const _COMPLETED_RAIDS_OFFSET: usize = 1763;
  #[doc = "source-name: _completedRaids"]
  pub unsafe fn _completed_raids(&self) -> [u8; 28] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_COMPLETED_RAIDS_OFFSET).cast())
  }
  #[doc = "source-name: _completedRaids"]
  pub unsafe fn set__completed_raids(&mut self, value: [u8; 28]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_COMPLETED_RAIDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _completedTrials"]
  pub const _COMPLETED_TRIALS_OFFSET: usize = 1819;
  #[doc = "source-name: _completedTrials"]
  pub unsafe fn _completed_trials(&self) -> [u8; 14] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_COMPLETED_TRIALS_OFFSET).cast())
  }
  #[doc = "source-name: _completedTrials"]
  pub unsafe fn set__completed_trials(&mut self, value: [u8; 14]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_COMPLETED_TRIALS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _completedVVDNotebookContents"]
  pub const _COMPLETED_VVD_NOTEBOOK_CONTENTS_OFFSET: usize = 1680;
  #[doc = "source-name: _completedVVDNotebookContents"]
  pub unsafe fn _completed_vvd_notebook_contents(&self) -> [u8; 7] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_COMPLETED_VVD_NOTEBOOK_CONTENTS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _completedVVDNotebookContents"]
  pub unsafe fn set__completed_vvd_notebook_contents(&mut self, value: [u8; 7]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_COMPLETED_VVD_NOTEBOOK_CONTENTS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _contentKeyValueData"]
  pub const _CONTENT_KEY_VALUE_DATA_OFFSET: usize = 1960;
  #[doc = "source-name: _contentKeyValueData"]
  pub unsafe fn _content_key_value_data(&self) -> [crate::native::std::StdPair__uint__uint; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_CONTENT_KEY_VALUE_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _contentKeyValueData"]
  pub unsafe fn set__content_key_value_data(&mut self, value: [crate::native::std::StdPair__uint__uint; 3]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_CONTENT_KEY_VALUE_DATA_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _contentRouletteCompletion"]
  pub const _CONTENT_ROULETTE_COMPLETION_OFFSET: usize = 1312;
  #[doc = "source-name: _contentRouletteCompletion"]
  pub unsafe fn _content_roulette_completion(&self) -> [u8; 10] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_CONTENT_ROULETTE_COMPLETION_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _contentRouletteCompletion"]
  pub unsafe fn set__content_roulette_completion(&mut self, value: [u8; 10]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_CONTENT_ROULETTE_COMPLETION_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _desynthesisLevels"]
  pub const _DESYNTHESIS_LEVELS_OFFSET: usize = 2108;
  #[doc = "source-name: _desynthesisLevels"]
  pub unsafe fn _desynthesis_levels(&self) -> [u32; 8] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DESYNTHESIS_LEVELS_OFFSET).cast())
  }
  #[doc = "source-name: _desynthesisLevels"]
  pub unsafe fn set__desynthesis_levels(&mut self, value: [u32; 8]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_DESYNTHESIS_LEVELS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _favouriteAetherytes"]
  pub const _FAVOURITE_AETHERYTES_OFFSET: usize = 728;
  #[doc = "source-name: _favouriteAetherytes"]
  pub unsafe fn _favourite_aetherytes(&self) -> [u16; 4] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_FAVOURITE_AETHERYTES_OFFSET).cast())
  }
  #[doc = "source-name: _favouriteAetherytes"]
  pub unsafe fn set__favourite_aetherytes(&mut self, value: [u16; 4]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_FAVOURITE_AETHERYTES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _freeAetheryteIds"]
  pub const _FREE_AETHERYTE_IDS_OFFSET: usize = 736;
  #[doc = "source-name: _freeAetheryteIds"]
  pub unsafe fn _free_aetheryte_ids(&self) -> [u16; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_FREE_AETHERYTE_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _freeAetheryteIds"]
  pub unsafe fn set__free_aetheryte_ids(&mut self, value: [u16; 3]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_FREE_AETHERYTE_IDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _onlineId"]
  pub const _ONLINE_ID_OFFSET: usize = 65;
  #[doc = "source-name: _onlineId"]
  pub unsafe fn _online_id(&self) -> [u8; 17] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ONLINE_ID_OFFSET).cast())
  }
  #[doc = "source-name: _onlineId"]
  pub unsafe fn set__online_id(&mut self, value: [u8; 17]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ONLINE_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _penaltyTimestamps"]
  pub const _PENALTY_TIMESTAMPS_OFFSET: usize = 112;
  #[doc = "source-name: _penaltyTimestamps"]
  pub unsafe fn _penalty_timestamps(&self) -> [i32; 2] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_PENALTY_TIMESTAMPS_OFFSET).cast())
  }
  #[doc = "source-name: _penaltyTimestamps"]
  pub unsafe fn set__penalty_timestamps(&mut self, value: [i32; 2]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_PENALTY_TIMESTAMPS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _playerStateFlags"]
  pub const _PLAYER_STATE_FLAGS_OFFSET: usize = 1334;
  #[doc = "source-name: _playerStateFlags"]
  pub unsafe fn _player_state_flags(&self) -> [u8; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_PLAYER_STATE_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: _playerStateFlags"]
  pub unsafe fn set__player_state_flags(&mut self, value: [u8; 3]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_PLAYER_STATE_FLAGS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _selectedPoses"]
  pub const _SELECTED_POSES_OFFSET: usize = 1326;
  #[doc = "source-name: _selectedPoses"]
  pub unsafe fn _selected_poses(&self) -> [u8; 8] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_SELECTED_POSES_OFFSET).cast())
  }
  #[doc = "source-name: _selectedPoses"]
  pub unsafe fn set__selected_poses(&mut self, value: [u8; 8]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_SELECTED_POSES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _unkAdventureBitmask"]
  pub const _UNK_ADVENTURE_BITMASK_OFFSET: usize = 1425;
  #[doc = "source-name: _unkAdventureBitmask"]
  pub unsafe fn _unk_adventure_bitmask(&self) -> [u8; 43] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_UNK_ADVENTURE_BITMASK_OFFSET).cast())
  }
  #[doc = "source-name: _unkAdventureBitmask"]
  pub unsafe fn set__unk_adventure_bitmask(&mut self, value: [u8; 43]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_UNK_ADVENTURE_BITMASK_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _unlockedAetherCurrentCompFlgSets"]
  pub const _UNLOCKED_AETHER_CURRENT_COMP_FLG_SETS_OFFSET: usize = 1529;
  #[doc = "source-name: _unlockedAetherCurrentCompFlgSets"]
  pub unsafe fn _unlocked_aether_current_comp_flg_sets(&self) -> [u8; 4] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_UNLOCKED_AETHER_CURRENT_COMP_FLG_SETS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _unlockedAetherCurrentCompFlgSets"]
  pub unsafe fn set__unlocked_aether_current_comp_flg_sets(&mut self, value: [u8; 4]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_UNLOCKED_AETHER_CURRENT_COMP_FLG_SETS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _unlockedAetherCurrents"]
  pub const _UNLOCKED_AETHER_CURRENTS_OFFSET: usize = 1473;
  #[doc = "source-name: _unlockedAetherCurrents"]
  pub unsafe fn _unlocked_aether_currents(&self) -> [u8; 56] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_UNLOCKED_AETHER_CURRENTS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _unlockedAetherCurrents"]
  pub unsafe fn set__unlocked_aether_currents(&mut self, value: [u8; 56]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_UNLOCKED_AETHER_CURRENTS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _unlockedBotanistFolkloreTomes"]
  pub const _UNLOCKED_BOTANIST_FOLKLORE_TOMES_OFFSET: usize = 1556;
  #[doc = "source-name: _unlockedBotanistFolkloreTomes"]
  pub unsafe fn _unlocked_botanist_folklore_tomes(&self) -> [u8; 2] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_UNLOCKED_BOTANIST_FOLKLORE_TOMES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _unlockedBotanistFolkloreTomes"]
  pub unsafe fn set__unlocked_botanist_folklore_tomes(&mut self, value: [u8; 2]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_UNLOCKED_BOTANIST_FOLKLORE_TOMES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _unlockedCrystallineConflicts"]
  pub const _UNLOCKED_CRYSTALLINE_CONFLICTS_OFFSET: usize = 1758;
  #[doc = "source-name: _unlockedCrystallineConflicts"]
  pub unsafe fn _unlocked_crystalline_conflicts(&self) -> [u8; 3] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_UNLOCKED_CRYSTALLINE_CONFLICTS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _unlockedCrystallineConflicts"]
  pub unsafe fn set__unlocked_crystalline_conflicts(&mut self, value: [u8; 3]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_UNLOCKED_CRYSTALLINE_CONFLICTS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _unlockedDungeons"]
  pub const _UNLOCKED_DUNGEONS_OFFSET: usize = 1716;
  #[doc = "source-name: _unlockedDungeons"]
  pub unsafe fn _unlocked_dungeons(&self) -> [u8; 18] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_UNLOCKED_DUNGEONS_OFFSET).cast())
  }
  #[doc = "source-name: _unlockedDungeons"]
  pub unsafe fn set__unlocked_dungeons(&mut self, value: [u8; 18]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_UNLOCKED_DUNGEONS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _unlockedFishingFolkloreTomes"]
  pub const _UNLOCKED_FISHING_FOLKLORE_TOMES_OFFSET: usize = 1558;
  #[doc = "source-name: _unlockedFishingFolkloreTomes"]
  pub unsafe fn _unlocked_fishing_folklore_tomes(&self) -> [u8; 2] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_UNLOCKED_FISHING_FOLKLORE_TOMES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _unlockedFishingFolkloreTomes"]
  pub unsafe fn set__unlocked_fishing_folklore_tomes(&mut self, value: [u8; 2]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_UNLOCKED_FISHING_FOLKLORE_TOMES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _unlockedFishingSpots"]
  pub const _UNLOCKED_FISHING_SPOTS_OFFSET: usize = 1012;
  #[doc = "source-name: _unlockedFishingSpots"]
  pub unsafe fn _unlocked_fishing_spots(&self) -> [u8; 42] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_UNLOCKED_FISHING_SPOTS_OFFSET).cast())
  }
  #[doc = "source-name: _unlockedFishingSpots"]
  pub unsafe fn set__unlocked_fishing_spots(&mut self, value: [u8; 42]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_UNLOCKED_FISHING_SPOTS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _unlockedFramersKits"]
  pub const _UNLOCKED_FRAMERS_KITS_OFFSET: usize = 2192;
  #[doc = "source-name: _unlockedFramersKits"]
  pub unsafe fn _unlocked_framers_kits(&self) -> [u8; 44] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_UNLOCKED_FRAMERS_KITS_OFFSET).cast())
  }
  #[doc = "source-name: _unlockedFramersKits"]
  pub unsafe fn set__unlocked_framers_kits(&mut self, value: [u8; 44]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_UNLOCKED_FRAMERS_KITS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _unlockedFramersKitsBitmask"]
  pub const _UNLOCKED_FRAMERS_KITS_BITMASK_OFFSET: usize = 2192;
  #[doc = "source-name: _unlockedFramersKitsBitmask"]
  pub unsafe fn _unlocked_framers_kits_bitmask(&self) -> [u8; 33] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_UNLOCKED_FRAMERS_KITS_BITMASK_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _unlockedFramersKitsBitmask"]
  pub unsafe fn set__unlocked_framers_kits_bitmask(&mut self, value: [u8; 33]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_UNLOCKED_FRAMERS_KITS_BITMASK_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _unlockedFrontlines"]
  pub const _UNLOCKED_FRONTLINES_OFFSET: usize = 1761;
  #[doc = "source-name: _unlockedFrontlines"]
  pub unsafe fn _unlocked_frontlines(&self) -> [u8; 2] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_UNLOCKED_FRONTLINES_OFFSET).cast())
  }
  #[doc = "source-name: _unlockedFrontlines"]
  pub unsafe fn set__unlocked_frontlines(&mut self, value: [u8; 2]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_UNLOCKED_FRONTLINES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _unlockedGlassesStyles"]
  pub const _UNLOCKED_GLASSES_STYLES_OFFSET: usize = 822;
  #[doc = "source-name: _unlockedGlassesStyles"]
  pub unsafe fn _unlocked_glasses_styles(&self) -> [u8; 8] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_UNLOCKED_GLASSES_STYLES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _unlockedGlassesStyles"]
  pub unsafe fn set__unlocked_glasses_styles(&mut self, value: [u8; 8]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_UNLOCKED_GLASSES_STYLES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _unlockedGuildOrders"]
  pub const _UNLOCKED_GUILD_ORDERS_OFFSET: usize = 1734;
  #[doc = "source-name: _unlockedGuildOrders"]
  pub unsafe fn _unlocked_guild_orders(&self) -> [u8; 10] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_UNLOCKED_GUILD_ORDERS_OFFSET).cast())
  }
  #[doc = "source-name: _unlockedGuildOrders"]
  pub unsafe fn set__unlocked_guild_orders(&mut self, value: [u8; 10]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_UNLOCKED_GUILD_ORDERS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _unlockedMinerFolkloreTomes"]
  pub const _UNLOCKED_MINER_FOLKLORE_TOMES_OFFSET: usize = 1554;
  #[doc = "source-name: _unlockedMinerFolkloreTomes"]
  pub unsafe fn _unlocked_miner_folklore_tomes(&self) -> [u8; 2] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_UNLOCKED_MINER_FOLKLORE_TOMES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _unlockedMinerFolkloreTomes"]
  pub unsafe fn set__unlocked_miner_folklore_tomes(&mut self, value: [u8; 2]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_UNLOCKED_MINER_FOLKLORE_TOMES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _unlockedMiscContent"]
  pub const _UNLOCKED_MISC_CONTENT_OFFSET: usize = 1838;
  #[doc = "source-name: _unlockedMiscContent"]
  pub unsafe fn _unlocked_misc_content(&self) -> [u8; 4] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_UNLOCKED_MISC_CONTENT_OFFSET).cast())
  }
  #[doc = "source-name: _unlockedMiscContent"]
  pub unsafe fn set__unlocked_misc_content(&mut self, value: [u8; 4]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_UNLOCKED_MISC_CONTENT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _unlockedMounts"]
  pub const _UNLOCKED_MOUNTS_OFFSET: usize = 769;
  #[doc = "source-name: _unlockedMounts"]
  pub unsafe fn _unlocked_mounts(&self) -> [u8; 45] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_UNLOCKED_MOUNTS_OFFSET).cast())
  }
  #[doc = "source-name: _unlockedMounts"]
  pub unsafe fn set__unlocked_mounts(&mut self, value: [u8; 45]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_UNLOCKED_MOUNTS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _unlockedOrchestrionRolls"]
  pub const _UNLOCKED_ORCHESTRION_ROLLS_OFFSET: usize = 1560;
  #[doc = "source-name: _unlockedOrchestrionRolls"]
  pub unsafe fn _unlocked_orchestrion_rolls(&self) -> [u8; 112] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_UNLOCKED_ORCHESTRION_ROLLS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _unlockedOrchestrionRolls"]
  pub unsafe fn set__unlocked_orchestrion_rolls(&mut self, value: [u8; 112]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_UNLOCKED_ORCHESTRION_ROLLS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _unlockedOrnaments"]
  pub const _UNLOCKED_ORNAMENTS_OFFSET: usize = 814;
  #[doc = "source-name: _unlockedOrnaments"]
  pub unsafe fn _unlocked_ornaments(&self) -> [u8; 8] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_UNLOCKED_ORNAMENTS_OFFSET).cast())
  }
  #[doc = "source-name: _unlockedOrnaments"]
  pub unsafe fn set__unlocked_ornaments(&mut self, value: [u8; 8]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_UNLOCKED_ORNAMENTS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _unlockedRaids"]
  pub const _UNLOCKED_RAIDS_OFFSET: usize = 1688;
  #[doc = "source-name: _unlockedRaids"]
  pub unsafe fn _unlocked_raids(&self) -> [u8; 28] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_UNLOCKED_RAIDS_OFFSET).cast())
  }
  #[doc = "source-name: _unlockedRaids"]
  pub unsafe fn set__unlocked_raids(&mut self, value: [u8; 28]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_UNLOCKED_RAIDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _unlockedSecretRecipeBooks"]
  pub const _UNLOCKED_SECRET_RECIPE_BOOKS_OFFSET: usize = 1337;
  #[doc = "source-name: _unlockedSecretRecipeBooks"]
  pub unsafe fn _unlocked_secret_recipe_books(&self) -> [u8; 14] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_UNLOCKED_SECRET_RECIPE_BOOKS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _unlockedSecretRecipeBooks"]
  pub unsafe fn set__unlocked_secret_recipe_books(&mut self, value: [u8; 14]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_UNLOCKED_SECRET_RECIPE_BOOKS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _unlockedSpearfishingNotebooks"]
  pub const _UNLOCKED_SPEARFISHING_NOTEBOOKS_OFFSET: usize = 1256;
  #[doc = "source-name: _unlockedSpearfishingNotebooks"]
  pub unsafe fn _unlocked_spearfishing_notebooks(&self) -> [u8; 8] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_UNLOCKED_SPEARFISHING_NOTEBOOKS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _unlockedSpearfishingNotebooks"]
  pub unsafe fn set__unlocked_spearfishing_notebooks(&mut self, value: [u8; 8]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_UNLOCKED_SPEARFISHING_NOTEBOOKS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _unlockedSpecialContent"]
  pub const _UNLOCKED_SPECIAL_CONTENT_OFFSET: usize = 1687;
  #[doc = "source-name: _unlockedSpecialContent"]
  pub unsafe fn _unlocked_special_content(&self) -> [u8; 1] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_UNLOCKED_SPECIAL_CONTENT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _unlockedSpecialContent"]
  pub unsafe fn set__unlocked_special_content(&mut self, value: [u8; 1]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_UNLOCKED_SPECIAL_CONTENT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _unlockedTrials"]
  pub const _UNLOCKED_TRIALS_OFFSET: usize = 1744;
  #[doc = "source-name: _unlockedTrials"]
  pub unsafe fn _unlocked_trials(&self) -> [u8; 14] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_UNLOCKED_TRIALS_OFFSET).cast())
  }
  #[doc = "source-name: _unlockedTrials"]
  pub unsafe fn set__unlocked_trials(&mut self, value: [u8; 14]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_UNLOCKED_TRIALS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _weeklyBingoOrderData"]
  pub const _WEEKLY_BINGO_ORDER_DATA_OFFSET: usize = 1860;
  #[doc = "source-name: _weeklyBingoOrderData"]
  pub unsafe fn _weekly_bingo_order_data(&self) -> [u8; 16] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_WEEKLY_BINGO_ORDER_DATA_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _weeklyBingoOrderData"]
  pub unsafe fn set__weekly_bingo_order_data(&mut self, value: [u8; 16]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_WEEKLY_BINGO_ORDER_DATA_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerState {
  #[doc = "source-name: _weeklyBingoRewardData"]
  pub const _WEEKLY_BINGO_REWARD_DATA_OFFSET: usize = 1876;
  #[doc = "source-name: _weeklyBingoRewardData"]
  pub unsafe fn _weekly_bingo_reward_data(&self) -> [u8; 4] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_WEEKLY_BINGO_REWARD_DATA_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _weeklyBingoRewardData"]
  pub unsafe fn set__weekly_bingo_reward_data(&mut self, value: [u8; 4]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_WEEKLY_BINGO_REWARD_DATA_OFFSET)
        .cast(),
      value
    );
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct PlayerStateFlag(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerStateFlag {
  #[doc = "source-name: IsBattleMentorStatusActive"]
  pub const IS_BATTLE_MENTOR_STATUS_ACTIVE: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerStateFlag {
  #[doc = "source-name: IsBuddyInStable"]
  pub const IS_BUDDY_IN_STABLE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerStateFlag {
  #[doc = "source-name: IsLoginSecurityToken"]
  pub const IS_LOGIN_SECURITY_TOKEN: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerStateFlag {
  #[doc = "source-name: IsMentorStatusActive"]
  pub const IS_MENTOR_STATUS_ACTIVE: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerStateFlag {
  #[doc = "source-name: IsNoviceNetworkAutoJoinEnabled"]
  pub const IS_NOVICE_NETWORK_AUTO_JOIN_ENABLED: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerStateFlag {
  #[doc = "source-name: IsPvPMentorStatusActive"]
  pub const IS_PV_P_MENTOR_STATUS_ACTIVE: Self = Self(11);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerStateFlag {
  #[doc = "source-name: IsTradeMentorStatusActive"]
  pub const IS_TRADE_MENTOR_STATUS_ACTIVE: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerStateFlag {
  #[doc = "source-name: Unknown14"]
  pub const UNKNOWN14: Self = Self(14);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerStateFlag {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::PlayerState {
  /// source-name: GetBeastTribeCurrentReputation
  /// Generated native callable for GetBeastTribeCurrentReputation.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_beast_tribe_current_reputation_1604959f28<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    beast_tribe_id: u8
  ) -> Result<u16, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_1604959f28f7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> u16 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, beast_tribe_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::PlayerState {
  /// source-name: GetBeastTribeNeededReputation
  /// Generated native callable for GetBeastTribeNeededReputation.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_beast_tribe_needed_reputation_0bedf2c307<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    beast_tribe_id: u8
  ) -> Result<u16, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0bedf2c3072a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> u16 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, beast_tribe_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::PlayerState {
  /// source-name: GetBeastTribeRank
  /// Generated native callable for GetBeastTribeRank.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_beast_tribe_rank_aadb6e6730<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    beast_tribe_id: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_aadb6e6730a9>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, beast_tribe_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::PlayerState {
  /// source-name: GetClassJobExp
  /// Generated native callable for GetClassJobExp.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_class_job_exp_96011246f8<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    class_job_id: u32
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_96011246f80a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, class_job_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::PlayerState {
  /// source-name: GetClassJobLevel
  /// Generated native callable for GetClassJobLevel.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_class_job_level_1f9e4869f2<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    class_job_id: i32,
    should_get_synced: u8
  ) -> Result<u16, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_1f9e4869f25e>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32, u8) -> u16 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, class_job_id, should_get_synced) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::PlayerState {
  /// source-name: GetClassJobNeededExp
  /// Generated native callable for GetClassJobNeededExp.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_class_job_needed_exp_7253ab2075<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    class_job_id: i32
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7253ab207580>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, class_job_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::PlayerState {
  /// source-name: GetCurrentClassJobContentMaxLevel
  /// Generated native callable for GetCurrentClassJobContentMaxLevel.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_current_class_job_content_max_level_2e6b3a0003<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2e6b3a000354>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::PlayerState {
  /// source-name: GetCurrentClassJobExp
  /// Generated native callable for GetCurrentClassJobExp.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_current_class_job_exp_ce7a02a852<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ce7a02a852a4>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::PlayerState {
  /// source-name: GetCurrentClassJobMaxLevel
  /// Generated native callable for GetCurrentClassJobMaxLevel.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_current_class_job_max_level_df5fb7be04<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_df5fb7be0440>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::PlayerState {
  /// source-name: GetCurrentClassJobNeededExp
  /// Generated native callable for GetCurrentClassJobNeededExp.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_current_class_job_needed_exp_0e57fbccbc<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0e57fbccbc2e>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::PlayerState {
  /// source-name: GetGrandCompanyRank
  /// Generated native callable for GetGrandCompanyRank.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_grand_company_rank_940383b528<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_940383b52855>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::PlayerState {
  /// source-name: GetWeeklyBingoExpMultiplier
  /// Generated native callable for GetWeeklyBingoExpMultiplier.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_weekly_bingo_exp_multiplier_e29f41818d<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e29f41818dbb>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::PlayerState {
  /// source-name: GetWeeklyBingoExpireUnixTimestamp
  /// Generated native callable for GetWeeklyBingoExpireUnixTimestamp.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_weekly_bingo_expire_unix_timestamp_0918976cf7<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0918976cf71e>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> i32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::PlayerState {
  /// source-name: GetWeeklyBingoFlagsValue
  /// Generated native callable for GetWeeklyBingoFlagsValue.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_weekly_bingo_flags_value_e98aab9511<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    mode: u32
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e98aab9511c9>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, mode) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::PlayerState {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_1b7e53f4bf<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_1b7e53f4bf6e>()?;
    __andromeda_prepared.revalidate(context)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::PlayerState {
  /// source-name: IsAdventureComplete
  /// Generated native callable for IsAdventureComplete.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_adventure_complete_b2bb1526db<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    adventure_index: u32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b2bb1526db81>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, adventure_index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::PlayerState {
  /// source-name: IsAetherCurrentZoneComplete
  /// Generated native callable for IsAetherCurrentZoneComplete.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_aether_current_zone_complete_93914ec7eb<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    aether_current_comp_flg_set_id: u32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_93914ec7eb60>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, aether_current_comp_flg_set_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::PlayerState {
  /// source-name: IsBattleMentor
  /// Generated native callable for IsBattleMentor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_battle_mentor_8cbfb21cdf<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_8cbfb21cdf64>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::PlayerState {
  /// source-name: IsFolkloreBookUnlocked
  /// Generated native callable for IsFolkloreBookUnlocked.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_folklore_book_unlocked_b96aee00e5<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    tome_id: u32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b96aee00e5b3>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, tome_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::PlayerState {
  /// source-name: IsFramersKitUnlocked
  /// Generated native callable for IsFramersKitUnlocked.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_framers_kit_unlocked_2e22590c40<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    kit_id: u32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2e22590c4019>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, kit_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::PlayerState {
  /// source-name: IsGlassesStyleUnlocked
  /// Generated native callable for IsGlassesStyleUnlocked.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_glasses_style_unlocked_b6a549d45c<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    glasses_style_id: u16
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b6a549d45cdd>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u16) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, glasses_style_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::PlayerState {
  /// source-name: IsGlassesUnlocked
  /// Generated native callable for IsGlassesUnlocked.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_glasses_unlocked_d97426e02b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    glasses_id: u16
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d97426e02b76>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u16) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, glasses_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::PlayerState {
  /// source-name: IsMcGuffinUnlocked
  /// Generated native callable for IsMcGuffinUnlocked.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_mc_guffin_unlocked_af724f7688<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    mc_guffin_id: u32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_af724f768825>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, mc_guffin_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::PlayerState {
  /// source-name: IsMeisterFlag
  /// Generated native callable for IsMeisterFlag.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_meister_flag_303ff435d3<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    class_job_id: u32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_303ff435d358>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, class_job_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::PlayerState {
  /// source-name: IsMeisterFlagAndHasSoulStoneEquipped
  /// Generated native callable for IsMeisterFlagAndHasSoulStoneEquipped.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_meister_flag_and_has_soul_stone_equipped_3cc417796e<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    class_job_id: u32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_3cc417796edb>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, class_job_id) });
    }
  }
}