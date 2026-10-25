// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct WKSManager {
  pub __storage: [u8; 4688]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSManager {
  #[doc = "source-name: AchievementModule"]
  pub const ACHIEVEMENT_MODULE_OFFSET: usize = 4376;
  #[doc = "source-name: AchievementModule"]
  pub unsafe fn achievement_module(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACHIEVEMENT_MODULE_OFFSET).cast())
  }
  #[doc = "source-name: AchievementModule"]
  pub unsafe fn set_achievement_module(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ACHIEVEMENT_MODULE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSManager {
  #[doc = "source-name: CharacterManagerInterface"]
  pub const CHARACTER_MANAGER_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: CharacterManagerInterface"]
  pub unsafe fn character_manager_interface(
    &self
  ) -> crate::native::client::game::character::CharacterManagerInterface {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CHARACTER_MANAGER_INTERFACE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CharacterManagerInterface"]
  pub unsafe fn set_character_manager_interface(
    &mut self,
    value: crate::native::client::game::character::CharacterManagerInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CHARACTER_MANAGER_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSManager {
  #[doc = "source-name: CollectedIndividual"]
  pub const COLLECTED_INDIVIDUAL_OFFSET: usize = 3736;
  #[doc = "source-name: CollectedIndividual"]
  pub unsafe fn collected_individual(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLLECTED_INDIVIDUAL_OFFSET).cast())
  }
  #[doc = "source-name: CollectedIndividual"]
  pub unsafe fn set_collected_individual(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::COLLECTED_INDIVIDUAL_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSManager {
  #[doc = "source-name: CollectedTotal"]
  pub const COLLECTED_TOTAL_OFFSET: usize = 3734;
  #[doc = "source-name: CollectedTotal"]
  pub unsafe fn collected_total(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLLECTED_TOTAL_OFFSET).cast())
  }
  #[doc = "source-name: CollectedTotal"]
  pub unsafe fn set_collected_total(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COLLECTED_TOTAL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSManager {
  #[doc = "source-name: CurrentFateControlRowId"]
  pub const CURRENT_FATE_CONTROL_ROW_ID_OFFSET: usize = 96;
  #[doc = "source-name: CurrentFateControlRowId"]
  pub unsafe fn current_fate_control_row_id(&self) -> u16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CURRENT_FATE_CONTROL_ROW_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CurrentFateControlRowId"]
  pub unsafe fn set_current_fate_control_row_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_FATE_CONTROL_ROW_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSManager {
  #[doc = "source-name: CurrentFateId"]
  pub const CURRENT_FATE_ID_OFFSET: usize = 98;
  #[doc = "source-name: CurrentFateId"]
  pub unsafe fn current_fate_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_FATE_ID_OFFSET).cast())
  }
  #[doc = "source-name: CurrentFateId"]
  pub unsafe fn set_current_fate_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_FATE_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSManager {
  #[doc = "source-name: CurrentMissionUnitRowId"]
  pub const CURRENT_MISSION_UNIT_ROW_ID_OFFSET: usize = 3712;
  #[doc = "source-name: CurrentMissionUnitRowId"]
  pub unsafe fn current_mission_unit_row_id(&self) -> u16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CURRENT_MISSION_UNIT_ROW_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CurrentMissionUnitRowId"]
  pub unsafe fn set_current_mission_unit_row_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_MISSION_UNIT_ROW_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSManager {
  #[doc = "source-name: CurrentRank"]
  pub const CURRENT_RANK_OFFSET: usize = 3728;
  #[doc = "source-name: CurrentRank"]
  pub unsafe fn current_rank(&self) -> crate::native::client::game::wks::wks_manager_members::MissionRank {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_RANK_OFFSET).cast())
  }
  #[doc = "source-name: CurrentRank"]
  pub unsafe fn set_current_rank(&mut self, value: crate::native::client::game::wks::wks_manager_members::MissionRank) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CURRENT_RANK_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSManager {
  #[doc = "source-name: CurrentScore"]
  pub const CURRENT_SCORE_OFFSET: usize = 3724;
  #[doc = "source-name: CurrentScore"]
  pub unsafe fn current_score(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_SCORE_OFFSET).cast())
  }
  #[doc = "source-name: CurrentScore"]
  pub unsafe fn set_current_score(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_SCORE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSManager {
  #[doc = "source-name: DevGrade"]
  pub const DEV_GRADE_OFFSET: usize = 90;
  #[doc = "source-name: DevGrade"]
  pub unsafe fn dev_grade(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEV_GRADE_OFFSET).cast())
  }
  #[doc = "source-name: DevGrade"]
  pub unsafe fn set_dev_grade(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DEV_GRADE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSManager {
  #[doc = "source-name: EmergencyModule"]
  pub const EMERGENCY_MODULE_OFFSET: usize = 4384;
  #[doc = "source-name: EmergencyModule"]
  pub unsafe fn emergency_module(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EMERGENCY_MODULE_OFFSET).cast())
  }
  #[doc = "source-name: EmergencyModule"]
  pub unsafe fn set_emergency_module(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EMERGENCY_MODULE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSManager {
  #[doc = "source-name: FishingBait"]
  pub const FISHING_BAIT_OFFSET: usize = 3780;
  #[doc = "source-name: FishingBait"]
  pub unsafe fn fishing_bait(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FISHING_BAIT_OFFSET).cast())
  }
  #[doc = "source-name: FishingBait"]
  pub unsafe fn set_fishing_bait(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FISHING_BAIT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSManager {
  #[doc = "source-name: FortuneModule"]
  pub const FORTUNE_MODULE_OFFSET: usize = 4392;
  #[doc = "source-name: FortuneModule"]
  pub unsafe fn fortune_module(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FORTUNE_MODULE_OFFSET).cast())
  }
  #[doc = "source-name: FortuneModule"]
  pub unsafe fn set_fortune_module(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FORTUNE_MODULE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSManager {
  #[doc = "source-name: IsLoaded"]
  pub const IS_LOADED_OFFSET: usize = 26;
  #[doc = "source-name: IsLoaded"]
  pub unsafe fn is_loaded(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_LOADED_OFFSET).cast())
  }
  #[doc = "source-name: IsLoaded"]
  pub unsafe fn set_is_loaded(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IS_LOADED_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSManager {
  #[doc = "source-name: JobStateModule"]
  pub const JOB_STATE_MODULE_OFFSET: usize = 4368;
  #[doc = "source-name: JobStateModule"]
  pub unsafe fn job_state_module(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::JOB_STATE_MODULE_OFFSET).cast())
  }
  #[doc = "source-name: JobStateModule"]
  pub unsafe fn set_job_state_module(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::JOB_STATE_MODULE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSManager {
  #[doc = "source-name: LivelyActorGroupTable"]
  pub const LIVELY_ACTOR_GROUP_TABLE_OFFSET: usize = 4344;
  #[doc = "source-name: LivelyActorGroupTable"]
  pub unsafe fn lively_actor_group_table(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::LIVELY_ACTOR_GROUP_TABLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: LivelyActorGroupTable"]
  pub unsafe fn set_lively_actor_group_table(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LIVELY_ACTOR_GROUP_TABLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSManager {
  #[doc = "source-name: LogModule"]
  pub const LOG_MODULE_OFFSET: usize = 4424;
  #[doc = "source-name: LogModule"]
  pub unsafe fn log_module(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOG_MODULE_OFFSET).cast())
  }
  #[doc = "source-name: LogModule"]
  pub unsafe fn set_log_module(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LOG_MODULE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSManager {
  #[doc = "source-name: MechaEventModule"]
  pub const MECHA_EVENT_MODULE_OFFSET: usize = 4360;
  #[doc = "source-name: MechaEventModule"]
  pub unsafe fn mecha_event_module(&self) -> *mut crate::native::client::game::wks::WKSMechaEventModule {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MECHA_EVENT_MODULE_OFFSET).cast())
  }
  #[doc = "source-name: MechaEventModule"]
  pub unsafe fn set_mecha_event_module(&mut self, value: *mut crate::native::client::game::wks::WKSMechaEventModule) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MECHA_EVENT_MODULE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSManager {
  #[doc = "source-name: MissionModule"]
  pub const MISSION_MODULE_OFFSET: usize = 4408;
  #[doc = "source-name: MissionModule"]
  pub unsafe fn mission_module(&self) -> *mut crate::native::client::game::wks::WKSMissionModule {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MISSION_MODULE_OFFSET).cast())
  }
  #[doc = "source-name: MissionModule"]
  pub unsafe fn set_mission_module(&mut self, value: *mut crate::native::client::game::wks::WKSMissionModule) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MISSION_MODULE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSManager {
  #[doc = "source-name: Modules"]
  pub const MODULES_OFFSET: usize = 4440;
  #[doc = "source-name: Modules"]
  pub unsafe fn modules(&self) -> crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_wks_wksmodulebase{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MODULES_OFFSET).cast())
  }
  #[doc = "source-name: Modules"]
  pub unsafe fn set_modules(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_wks_wksmodulebase
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MODULES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSManager {
  #[doc = "source-name: PraiseHologramModule"]
  pub const PRAISE_HOLOGRAM_MODULE_OFFSET: usize = 4400;
  #[doc = "source-name: PraiseHologramModule"]
  pub unsafe fn praise_hologram_module(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PRAISE_HOLOGRAM_MODULE_OFFSET).cast())
  }
  #[doc = "source-name: PraiseHologramModule"]
  pub unsafe fn set_praise_hologram_module(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PRAISE_HOLOGRAM_MODULE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSManager {
  #[doc = "source-name: ResearchModule"]
  pub const RESEARCH_MODULE_OFFSET: usize = 4416;
  #[doc = "source-name: ResearchModule"]
  pub unsafe fn research_module(&self) -> *mut crate::native::client::game::wks::WKSResearchModule {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RESEARCH_MODULE_OFFSET).cast())
  }
  #[doc = "source-name: ResearchModule"]
  pub unsafe fn set_research_module(&mut self, value: *mut crate::native::client::game::wks::WKSResearchModule) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RESEARCH_MODULE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSManager {
  #[doc = "source-name: SharedGroupModule"]
  pub const SHARED_GROUP_MODULE_OFFSET: usize = 4352;
  #[doc = "source-name: SharedGroupModule"]
  pub unsafe fn shared_group_module(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHARED_GROUP_MODULE_OFFSET).cast())
  }
  #[doc = "source-name: SharedGroupModule"]
  pub unsafe fn set_shared_group_module(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SHARED_GROUP_MODULE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSManager {
  #[doc = "source-name: State"]
  pub const STATE_OFFSET: usize = 80;
  #[doc = "source-name: State"]
  pub unsafe fn state(&self) -> crate::native::client::game::wks::wks_manager_members::WKSState {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STATE_OFFSET).cast())
  }
  #[doc = "source-name: State"]
  pub unsafe fn set_state(&mut self, value: crate::native::client::game::wks::wks_manager_members::WKSState) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STATE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSManager {
  #[doc = "source-name: TerritoryId"]
  pub const TERRITORY_ID_OFFSET: usize = 24;
  #[doc = "source-name: TerritoryId"]
  pub unsafe fn territory_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TERRITORY_ID_OFFSET).cast())
  }
  #[doc = "source-name: TerritoryId"]
  pub unsafe fn set_territory_id(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TERRITORY_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSManager {
  #[doc = "source-name: TreasureModule"]
  pub const TREASURE_MODULE_OFFSET: usize = 4432;
  #[doc = "source-name: TreasureModule"]
  pub unsafe fn treasure_module(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TREASURE_MODULE_OFFSET).cast())
  }
  #[doc = "source-name: TreasureModule"]
  pub unsafe fn set_treasure_module(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TREASURE_MODULE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSManager {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::wks::wks_manager_members::WKSManagerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::wks::wks_manager_members::WKSManagerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSManager {
  #[doc = "source-name: _missionCompletionFlags"]
  pub const _MISSION_COMPLETION_FLAGS_OFFSET: usize = 3793;
  #[doc = "source-name: _missionCompletionFlags"]
  pub unsafe fn _mission_completion_flags(&self) -> [u8; 213] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_MISSION_COMPLETION_FLAGS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _missionCompletionFlags"]
  pub unsafe fn set__mission_completion_flags(&mut self, value: [u8; 213]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_MISSION_COMPLETION_FLAGS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSManager {
  #[doc = "source-name: _missionGoldFlags"]
  pub const _MISSION_GOLD_FLAGS_OFFSET: usize = 4006;
  #[doc = "source-name: _missionGoldFlags"]
  pub unsafe fn _mission_gold_flags(&self) -> [u8; 213] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_MISSION_GOLD_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: _missionGoldFlags"]
  pub unsafe fn set__mission_gold_flags(&mut self, value: [u8; 213]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_MISSION_GOLD_FLAGS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSManager {
  #[doc = "source-name: _scores"]
  pub const _SCORES_OFFSET: usize = 4220;
  #[doc = "source-name: _scores"]
  pub unsafe fn _scores(&self) -> [i32; 11] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_SCORES_OFFSET).cast())
  }
  #[doc = "source-name: _scores"]
  pub unsafe fn set__scores(&mut self, value: [i32; 11]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_SCORES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSManager {
  #[doc = "source-name: CharacterManagerInterface.VirtualTable"]
  pub const BASE_CHARACTER_MANAGER_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: CharacterManagerInterface.VirtualTable"]  pub unsafe fn base_character_manager_interface_virtual_table_ptr(&self) -> *const *mut crate::native::client::game::character::character_manager_interface_members::CharacterManagerInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_MANAGER_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::wks::WKSManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_634756dbae<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_634756dbae05>()?;
    __andromeda_prepared.revalidate(context)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::wks::WKSManager {
  /// source-name: IsFunctionUnlocked
  /// Generated native callable for IsFunctionUnlocked.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_function_unlocked_2e030fd637<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    function_row_id: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2e030fd637ea>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, function_row_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::wks::WKSManager {
  /// source-name: Load
  /// Generated native callable for Load.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn load_30bdaa480a<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    territory_id: u16
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_30bdaa480aed>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u16) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, territory_id) });
    }
  }
}