// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct PvPProfile {
  #[doc = "source-name: IsLoaded"]
  pub is_loaded: u8,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: ExperienceMaelstrom"]
  pub experience_maelstrom: u32,
  #[doc = "source-name: ExperienceTwinAdder"]
  pub experience_twin_adder: u32,
  #[doc = "source-name: ExperienceImmortalFlames"]
  pub experience_immortal_flames: u32,
  #[doc = "source-name: RankMaelstrom"]
  pub rank_maelstrom: u8,
  #[doc = "source-name: RankTwinAdder"]
  pub rank_twin_adder: u8,
  #[doc = "source-name: RankImmortalFlames"]
  pub rank_immortal_flames: u8,
  pub __pad_1: [u8; 17],
  #[doc = "source-name: Series"]
  pub series: u8,
  #[doc = "source-name: SeriesCurrentRank"]
  pub series_current_rank: u8,
  #[doc = "source-name: SeriesClaimedRank"]
  pub series_claimed_rank: u8,
  pub __pad_2: [u8; 1],
  #[doc = "source-name: SeriesExperience"]
  pub series_experience: u16,
  #[doc = "source-name: PreviousSeriesClaimedRank"]
  pub previous_series_claimed_rank: u8,
  #[doc = "source-name: PreviousSeriesRank"]
  pub previous_series_rank: u8,
  pub __pad_3: [u8; 8],
  #[doc = "source-name: FrontlineTotalMatches"]
  pub frontline_total_matches: u32,
  #[doc = "source-name: FrontlineTotalFirstPlace"]
  pub frontline_total_first_place: u32,
  #[doc = "source-name: FrontlineTotalSecondPlace"]
  pub frontline_total_second_place: u32,
  #[doc = "source-name: FrontlineTotalThirdPlace"]
  pub frontline_total_third_place: u32,
  #[doc = "source-name: FrontlineWeeklyMatches"]
  pub frontline_weekly_matches: u16,
  #[doc = "source-name: FrontlineWeeklyFirstPlace"]
  pub frontline_weekly_first_place: u16,
  #[doc = "source-name: FrontlineWeeklySecondPlace"]
  pub frontline_weekly_second_place: u16,
  #[doc = "source-name: FrontlineWeeklyThirdPlace"]
  pub frontline_weekly_third_place: u16,
  pub __pad_4: [u8; 1],
  #[doc = "source-name: CrystallineConflictSeason"]
  pub crystalline_conflict_season: u8,
  #[doc = "source-name: CrystallineConflictCasualMatches"]
  pub crystalline_conflict_casual_matches: u16,
  #[doc = "source-name: CrystallineConflictCasualMatchesWon"]
  pub crystalline_conflict_casual_matches_won: u16,
  #[doc = "source-name: CrystallineConflictRankedMatches"]
  pub crystalline_conflict_ranked_matches: u16,
  #[doc = "source-name: CrystallineConflictRankedMatchesWon"]
  pub crystalline_conflict_ranked_matches_won: u16,
  pub __pad_5: [u8; 4],
  #[doc = "source-name: CrystallineConflictCurrentCrystalCredit"]
  pub crystalline_conflict_current_crystal_credit: u16,
  #[doc = "source-name: CrystallineConflictHighestCrystalCredit"]
  pub crystalline_conflict_highest_crystal_credit: u16,
  pub __pad_6: [u8; 4],
  #[doc = "source-name: CrystallineConflictCurrentRank"]
  pub crystalline_conflict_current_rank: u8,
  #[doc = "source-name: CrystallineConflictHighestRank"]
  pub crystalline_conflict_highest_rank: u8,
  #[doc = "source-name: CrystallineConflictCurrentRiser"]
  pub crystalline_conflict_current_riser: u8,
  #[doc = "source-name: CrystallineConflictHighestRiser"]
  pub crystalline_conflict_highest_riser: u8,
  #[doc = "source-name: CrystallineConflictCurrentRisingStars"]
  pub crystalline_conflict_current_rising_stars: u8,
  #[doc = "source-name: CrystallineConflictHighestRisingStars"]
  pub crystalline_conflict_highest_rising_stars: u8,
  pub __pad_7: [u8; 20],
  #[doc = "source-name: RivalWingsTotalMatches"]
  pub rival_wings_total_matches: u32,
  #[doc = "source-name: RivalWingsTotalMatchesWon"]
  pub rival_wings_total_matches_won: u32,
  #[doc = "source-name: RivalWingsWeeklyMatches"]
  pub rival_wings_weekly_matches: u32,
  #[doc = "source-name: RivalWingsWeeklyMatchesWon"]
  pub rival_wings_weekly_matches_won: u32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::PvPProfile {
  /// source-name: GetPreviousSeriesClaimedRank
  /// Generated native callable for GetPreviousSeriesClaimedRank.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_previous_series_claimed_rank_c0be46dcf4<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c0be46dcf442>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::PvPProfile {
  /// source-name: GetPreviousSeriesRank
  /// Generated native callable for GetPreviousSeriesRank.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_previous_series_rank_37af9b72a3<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_37af9b72a325>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::PvPProfile {
  /// source-name: GetPvPCurrentRankExperience
  /// Generated native callable for GetPvPCurrentRankExperience.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_pv_p_current_rank_experience_a41bfd0e6f<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a41bfd0e6ff2>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::PvPProfile {
  /// source-name: GetPvPCurrentRankNeededExperience
  /// Generated native callable for GetPvPCurrentRankNeededExperience.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_pv_p_current_rank_needed_experience_80f39fc417<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_80f39fc41768>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::PvPProfile {
  /// source-name: GetPvPRank
  /// Generated native callable for GetPvPRank.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_pv_p_rank_e5acfef01a<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e5acfef01a2b>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::PvPProfile {
  /// source-name: GetPvPTotalExperience
  /// Generated native callable for GetPvPTotalExperience.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_pv_p_total_experience_2019ba3d48<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2019ba3d4878>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::PvPProfile {
  /// source-name: GetSeriesClaimedRank
  /// Generated native callable for GetSeriesClaimedRank.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_series_claimed_rank_ff3390a7cf<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ff3390a7cf5e>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::PvPProfile {
  /// source-name: GetSeriesCurrentRank
  /// Generated native callable for GetSeriesCurrentRank.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_series_current_rank_52347b139c<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_52347b139c06>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::PvPProfile {
  /// source-name: GetSeriesExperience
  /// Generated native callable for GetSeriesExperience.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_series_experience_23bd040ba3<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u16, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_23bd040ba33f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u16 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::PvPProfile {
  /// source-name: HasPreviousSeriesRank
  /// Generated native callable for HasPreviousSeriesRank.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn has_previous_series_rank_4d21a187e1<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4d21a187e10b>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::PvPProfile {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_966809dd0b<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_966809dd0b71>()?;
    __andromeda_prepared.revalidate(context)
  }
}