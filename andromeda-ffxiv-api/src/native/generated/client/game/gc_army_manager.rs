// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct GcArmyData {
  #[doc = "source-name: _members"]
  pub _members: [crate::native::client::game::GcArmyMember; 8],
  #[doc = "source-name: Progress"]
  pub progress: u8,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: CurrentExpedition"]
  pub current_expedition: u16,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: BonusPhysical"]
  pub bonus_physical: u16,
  #[doc = "source-name: BonusMental"]
  pub bonus_mental: u16,
  #[doc = "source-name: BonusTactical"]
  pub bonus_tactical: u16,
  pub __pad_2: [u8; 46],
  #[doc = "source-name: MissionRewardExperience"]
  pub mission_reward_experience: u32,
  pub __pad_3: [u8; 60],
  #[doc = "source-name: RecruitENpcResidentId"]
  pub recruit_e_npc_resident_id: u32,
  pub __pad_4: [u8; 120],
  #[doc = "source-name: RecruitCustomizeData"]
  pub recruit_customize_data: crate::native::client::game::character::CustomizeData,
  pub __pad_5: [u8; 54],
  #[doc = "source-name: RecruitMember"]
  pub recruit_member: crate::native::client::game::GcArmyMember,
  pub __pad_6: [u8; 96],
  #[doc = "source-name: MemberCount"]
  pub member_count: u8,
  pub __tail: [u8; 2671]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GcArmyManager {
  #[doc = "source-name: Data"]
  pub data: *mut crate::native::client::game::GcArmyData,
  #[doc = "source-name: LastMissionCompleteNotificationTimestamp"]
  pub last_mission_complete_notification_timestamp: i32,
  #[doc = "source-name: LastTrainingCompleteNotificationTimestamp"]
  pub last_training_complete_notification_timestamp: i32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct GcArmyMember {
  #[doc = "source-name: Face"]
  pub face: u32,
  #[doc = "source-name: ENpcResidentId"]
  pub e_npc_resident_id: u32,
  #[doc = "source-name: Race"]
  pub race: u8,
  #[doc = "source-name: Sex"]
  pub sex: u8,
  #[doc = "source-name: ClassJob"]
  pub class_job: u8,
  #[doc = "source-name: Level"]
  pub level: u8,
  #[doc = "source-name: Experience"]
  pub experience: u32,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: Flags"]
  pub flags: crate::native::client::game::GcArmyMemberFlag,
  #[doc = "source-name: CandidateCategory"]
  pub candidate_category: u8,
  #[doc = "source-name: EnlistmentTimestamp"]
  pub enlistment_timestamp: i32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: CaptureTactics"]
  pub capture_tactics: u8,
  pub __pad_2: [u8; 2],
  #[doc = "source-name: ActiveTrait"]
  pub active_trait: u8,
  #[doc = "source-name: ActiveTraitCond"]
  pub active_trait_cond: u8,
  pub __pad_3: [u8; 1],
  #[doc = "source-name: InactiveTrait"]
  pub inactive_trait: u8,
  #[doc = "source-name: InactiveTraitCond"]
  pub inactive_trait_cond: u8,
  pub __pad_4: [u8; 4],
  #[doc = "source-name: GlamourMainHand"]
  pub glamour_main_hand: u32,
  #[doc = "source-name: GlamourOffHand"]
  pub glamour_off_hand: u32,
  #[doc = "source-name: GlamourHead"]
  pub glamour_head: u32,
  #[doc = "source-name: GlamourBody"]
  pub glamour_body: u32,
  #[doc = "source-name: GlamourHands"]
  pub glamour_hands: u32,
  #[doc = "source-name: GlamourLegs"]
  pub glamour_legs: u32,
  #[doc = "source-name: GlamourFeet"]
  pub glamour_feet: u32,
  #[doc = "source-name: Stain0MainHand"]
  pub stain0_main_hand: u8,
  #[doc = "source-name: Stain0OffHand"]
  pub stain0_off_hand: u8,
  #[doc = "source-name: Stain0Head"]
  pub stain0_head: u8,
  #[doc = "source-name: Stain0Body"]
  pub stain0_body: u8,
  #[doc = "source-name: Stain0Hands"]
  pub stain0_hands: u8,
  #[doc = "source-name: Stain0Legs"]
  pub stain0_legs: u8,
  #[doc = "source-name: Stain0Feet"]
  pub stain0_feet: u8,
  #[doc = "source-name: Stain1MainHand"]
  pub stain1_main_hand: u8,
  #[doc = "source-name: Stain1OffHand"]
  pub stain1_off_hand: u8,
  #[doc = "source-name: Stain1Head"]
  pub stain1_head: u8,
  #[doc = "source-name: Stain1Body"]
  pub stain1_body: u8,
  #[doc = "source-name: Stain1Hands"]
  pub stain1_hands: u8,
  #[doc = "source-name: Stain1Legs"]
  pub stain1_legs: u8,
  #[doc = "source-name: Stain1Feet"]
  pub stain1_feet: u8,
  #[doc = "source-name: MasteryIndependent"]
  pub mastery_independent: u8,
  #[doc = "source-name: MasteryOffensive"]
  pub mastery_offensive: u8,
  #[doc = "source-name: MasteryDefensive"]
  pub mastery_defensive: u8,
  #[doc = "source-name: MasteryBalanced"]
  pub mastery_balanced: u8,
  pub __tail: [u8; 2]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct GcArmyMemberFlag(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GcArmyMemberFlag {
  #[doc = "source-name: InTraining"]
  pub const IN_TRAINING: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GcArmyMemberFlag {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GcArmyMemberFlag {
  #[doc = "source-name: OnSquadronMission"]
  pub const ON_SQUADRON_MISSION: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GcArmyMemberFlag {
  #[doc = "source-name: ReturnedFromMission"]
  pub const RETURNED_FROM_MISSION: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GcArmyMemberFlag {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::GcArmyManager {
  /// source-name: GetMember
  /// Generated native callable for GetMember.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_member_c18cdf8196<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: u32
  ) -> Result<*mut crate::native::client::game::GcArmyMember, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c18cdf8196c5>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32
      ) -> *mut crate::native::client::game::GcArmyMember = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::GcArmyManager {
  /// source-name: GetMemberCount
  /// Generated native callable for GetMemberCount.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_member_count_b6b9a62f5f<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b6b9a62f5f95>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::GcArmyManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_743919ccd2<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_743919ccd278>()?;
    __andromeda_prepared.revalidate(context)
  }
}