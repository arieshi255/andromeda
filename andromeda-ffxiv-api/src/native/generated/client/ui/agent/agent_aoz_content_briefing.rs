// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentAozContentBriefing {
  pub __storage: [u8; 416]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAozContentBriefing {
  #[doc = "source-name: AdvancedRequirementsPtr"]
  pub const ADVANCED_REQUIREMENTS_PTR_OFFSET: usize = 392;
  #[doc = "source-name: AdvancedRequirementsPtr"]
  pub unsafe fn advanced_requirements_ptr(&self) -> *mut u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::ADVANCED_REQUIREMENTS_PTR_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: AdvancedRequirementsPtr"]
  pub unsafe fn set_advanced_requirements_ptr(&mut self, value: *mut u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ADVANCED_REQUIREMENTS_PTR_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAozContentBriefing {
  #[doc = "source-name: AgentInterface"]
  pub const AGENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AgentInterface"]
  pub unsafe fn agent_interface(&self) -> crate::native::client::ui::agent::AgentInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AGENT_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: AgentInterface"]
  pub unsafe fn set_agent_interface(&mut self, value: crate::native::client::ui::agent::AgentInterface) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::AGENT_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAozContentBriefing {
  #[doc = "source-name: AozContentData"]
  pub const AOZ_CONTENT_DATA_OFFSET: usize = 40;
  #[doc = "source-name: AozContentData"]
  pub unsafe fn aoz_content_data(&self) -> *mut crate::native::client::ui::agent::AozContentData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AOZ_CONTENT_DATA_OFFSET).cast())
  }
  #[doc = "source-name: AozContentData"]
  pub unsafe fn set_aoz_content_data(&mut self, value: *mut crate::native::client::ui::agent::AozContentData) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::AOZ_CONTENT_DATA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAozContentBriefing {
  #[doc = "source-name: ModerateRequirementsPtr"]
  pub const MODERATE_REQUIREMENTS_PTR_OFFSET: usize = 384;
  #[doc = "source-name: ModerateRequirementsPtr"]
  pub unsafe fn moderate_requirements_ptr(&self) -> *mut u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::MODERATE_REQUIREMENTS_PTR_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ModerateRequirementsPtr"]
  pub unsafe fn set_moderate_requirements_ptr(&mut self, value: *mut u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MODERATE_REQUIREMENTS_PTR_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAozContentBriefing {
  #[doc = "source-name: NoviceRequirementsPtr"]
  pub const NOVICE_REQUIREMENTS_PTR_OFFSET: usize = 376;
  #[doc = "source-name: NoviceRequirementsPtr"]
  pub unsafe fn novice_requirements_ptr(&self) -> *mut u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NOVICE_REQUIREMENTS_PTR_OFFSET).cast())
  }
  #[doc = "source-name: NoviceRequirementsPtr"]
  pub unsafe fn set_novice_requirements_ptr(&mut self, value: *mut u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::NOVICE_REQUIREMENTS_PTR_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAozContentBriefing {
  #[doc = "source-name: UnkFlags"]
  pub const UNK_FLAGS_OFFSET: usize = 400;
  #[doc = "source-name: UnkFlags"]
  pub unsafe fn unk_flags(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: UnkFlags"]
  pub unsafe fn set_unk_flags(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAozContentBriefing {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_aoz_content_briefing_members::AgentAozContentBriefingVirtualTable
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_aoz_content_briefing_members::AgentAozContentBriefingVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAozContentBriefing {
  #[doc = "source-name: WeeklyAdvancedTitle"]
  pub const WEEKLY_ADVANCED_TITLE_OFFSET: usize = 256;
  #[doc = "source-name: WeeklyAdvancedTitle"]
  pub unsafe fn weekly_advanced_title(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WEEKLY_ADVANCED_TITLE_OFFSET).cast())
  }
  #[doc = "source-name: WeeklyAdvancedTitle"]
  pub unsafe fn set_weekly_advanced_title(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::WEEKLY_ADVANCED_TITLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAozContentBriefing {
  #[doc = "source-name: WeeklyCompletion"]
  pub const WEEKLY_COMPLETION_OFFSET: usize = 360;
  #[doc = "source-name: WeeklyCompletion"]
  pub unsafe fn weekly_completion(&self) -> crate::native::client::ui::agent::AozWeeklyFlags {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WEEKLY_COMPLETION_OFFSET).cast())
  }
  #[doc = "source-name: WeeklyCompletion"]
  pub unsafe fn set_weekly_completion(&mut self, value: crate::native::client::ui::agent::AozWeeklyFlags) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::WEEKLY_COMPLETION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAozContentBriefing {
  #[doc = "source-name: WeeklyModerateTitle"]
  pub const WEEKLY_MODERATE_TITLE_OFFSET: usize = 152;
  #[doc = "source-name: WeeklyModerateTitle"]
  pub unsafe fn weekly_moderate_title(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WEEKLY_MODERATE_TITLE_OFFSET).cast())
  }
  #[doc = "source-name: WeeklyModerateTitle"]
  pub unsafe fn set_weekly_moderate_title(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::WEEKLY_MODERATE_TITLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAozContentBriefing {
  #[doc = "source-name: WeeklyNoviceTitle"]
  pub const WEEKLY_NOVICE_TITLE_OFFSET: usize = 48;
  #[doc = "source-name: WeeklyNoviceTitle"]
  pub unsafe fn weekly_novice_title(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WEEKLY_NOVICE_TITLE_OFFSET).cast())
  }
  #[doc = "source-name: WeeklyNoviceTitle"]
  pub unsafe fn set_weekly_novice_title(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::WEEKLY_NOVICE_TITLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAozContentBriefing {
  #[doc = "source-name: _advancedRequirements"]
  pub const _ADVANCED_REQUIREMENTS_OFFSET: usize = 370;
  #[doc = "source-name: _advancedRequirements"]
  pub unsafe fn _advanced_requirements(&self) -> [u8; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ADVANCED_REQUIREMENTS_OFFSET).cast())
  }
  #[doc = "source-name: _advancedRequirements"]
  pub unsafe fn set__advanced_requirements(&mut self, value: [u8; 3]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_ADVANCED_REQUIREMENTS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAozContentBriefing {
  #[doc = "source-name: _moderateRequirements"]
  pub const _MODERATE_REQUIREMENTS_OFFSET: usize = 367;
  #[doc = "source-name: _moderateRequirements"]
  pub unsafe fn _moderate_requirements(&self) -> [u8; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_MODERATE_REQUIREMENTS_OFFSET).cast())
  }
  #[doc = "source-name: _moderateRequirements"]
  pub unsafe fn set__moderate_requirements(&mut self, value: [u8; 3]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_MODERATE_REQUIREMENTS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAozContentBriefing {
  #[doc = "source-name: _noviceRequirements"]
  pub const _NOVICE_REQUIREMENTS_OFFSET: usize = 364;
  #[doc = "source-name: _noviceRequirements"]
  pub unsafe fn _novice_requirements(&self) -> [u8; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_NOVICE_REQUIREMENTS_OFFSET).cast())
  }
  #[doc = "source-name: _noviceRequirements"]
  pub unsafe fn set__novice_requirements(&mut self, value: [u8; 3]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_NOVICE_REQUIREMENTS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAozContentBriefing {
  #[doc = "source-name: _unkBytes"]
  pub const _UNK_BYTES_OFFSET: usize = 373;
  #[doc = "source-name: _unkBytes"]
  pub unsafe fn _unk_bytes(&self) -> [u8; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_UNK_BYTES_OFFSET).cast())
  }
  #[doc = "source-name: _unkBytes"]
  pub unsafe fn set__unk_bytes(&mut self, value: [u8; 3]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_UNK_BYTES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAozContentBriefing {
  #[doc = "source-name: _weeklyAozContentIds"]
  pub const _WEEKLY_AOZ_CONTENT_IDS_OFFSET: usize = 361;
  #[doc = "source-name: _weeklyAozContentIds"]
  pub unsafe fn _weekly_aoz_content_ids(&self) -> [u8; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_WEEKLY_AOZ_CONTENT_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _weeklyAozContentIds"]
  pub unsafe fn set__weekly_aoz_content_ids(&mut self, value: [u8; 3]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_WEEKLY_AOZ_CONTENT_IDS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAozContentBriefing {
  #[doc = "source-name: AgentInterface.AddonId"]
  pub const BASE_AGENT_INTERFACE_ADDON_ID_OFFSET: usize = 32;
  #[doc = "source-name: AgentInterface.AddonId"]
  pub unsafe fn base_agent_interface_addon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_ADDON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAozContentBriefing {
  #[doc = "source-name: AgentInterface.AtkEventInterface"]
  pub const BASE_AGENT_INTERFACE_ATK_EVENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AgentInterface.AtkEventInterface"]
  pub unsafe fn base_agent_interface_atk_event_interface_ptr(
    &self
  ) -> *const crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_ATK_EVENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAozContentBriefing {
  #[doc = "source-name: AgentInterface.OpenerEventInterface"]
  pub const BASE_AGENT_INTERFACE_OPENER_EVENT_INTERFACE_OFFSET: usize = 24;
  #[doc = "source-name: AgentInterface.OpenerEventInterface"]
  pub unsafe fn base_agent_interface_opener_event_interface_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_OPENER_EVENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAozContentBriefing {
  #[doc = "source-name: AgentInterface.UIModuleInterface"]
  pub const BASE_AGENT_INTERFACE_UI_MODULE_INTERFACE_OFFSET: usize = 16;
  #[doc = "source-name: AgentInterface.UIModuleInterface"]
  pub unsafe fn base_agent_interface_ui_module_interface_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::UIModuleInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_UI_MODULE_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAozContentBriefing {
  #[doc = "source-name: AgentInterface.VirtualTable"]
  pub const BASE_AGENT_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AgentInterface.VirtualTable"]
  pub unsafe fn base_agent_interface_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::agent::agent_interface_members::AgentInterfaceVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct AozArrangementData {
  pub __pad_0: [u8; 1],
  #[doc = "source-name: Count"]
  pub count: u8,
  #[doc = "source-name: _enemies"]
  pub _enemies: [u16; 30],
  #[doc = "source-name: _positions"]
  pub _positions: [u16; 30]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AozContentData {
  pub __pad_0: [u8; 4],
  #[doc = "source-name: UnkLoadState"]
  pub unk_load_state: i32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: SelectedContentIndex"]
  pub selected_content_index: i32,
  #[doc = "source-name: MaxContentEntries"]
  pub max_content_entries: i32,
  pub __pad_2: [u8; 44],
  #[doc = "source-name: CurrentContentIndex"]
  pub current_content_index: i32,
  #[doc = "source-name: UnkState"]
  pub unk_state: u32,
  #[doc = "source-name: CurrentActIndex"]
  pub current_act_index: u8,
  #[doc = "source-name: CurrentEnemyIndex"]
  pub current_enemy_index: u8,
  #[doc = "source-name: _arrangements"]
  pub _arrangements: [crate::native::client::ui::agent::AozArrangementData; 3],
  pub __pad_3: [u8; 112],
  #[doc = "source-name: NoviceString"]
  pub novice_string: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: ModerateString"]
  pub moderate_string: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: AdvancedString"]
  pub advanced_string: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: _weeklyRewards"]
  pub _weekly_rewards: [crate::native::client::ui::agent::AozWeeklyReward; 3],
  pub __pad_4: [u8; 4],
  #[doc = "source-name: UnkFloat"]
  pub unk_float: f32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct AozWeeklyChallenge(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AozWeeklyChallenge {
  #[doc = "source-name: Advanced"]
  pub const ADVANCED: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AozWeeklyChallenge {
  #[doc = "source-name: Moderate"]
  pub const MODERATE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AozWeeklyChallenge {
  #[doc = "source-name: Novice"]
  pub const NOVICE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AozWeeklyChallenge {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct AozWeeklyFlags(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AozWeeklyFlags {
  #[doc = "source-name: Advanced"]
  pub const ADVANCED: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AozWeeklyFlags {
  #[doc = "source-name: Moderate"]
  pub const MODERATE: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AozWeeklyFlags {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AozWeeklyFlags {
  #[doc = "source-name: Novice"]
  pub const NOVICE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AozWeeklyFlags {
  #[doc = "source-name: Unknown"]
  pub const UNKNOWN: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AozWeeklyFlags {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct AozWeeklyReward {
  #[doc = "source-name: Gil"]
  pub gil: u16,
  #[doc = "source-name: Seals"]
  pub seals: u16,
  #[doc = "source-name: Tomes"]
  pub tomes: u16,
  pub __tail: [u8; 2]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentAozContentBriefing {
  /// source-name: IsWeeklyChallengeComplete
  /// Generated native callable for IsWeeklyChallengeComplete.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_weekly_challenge_complete_43a3d45989<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    challenge: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_43a3d4598911>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, challenge) });
    }
  }
}