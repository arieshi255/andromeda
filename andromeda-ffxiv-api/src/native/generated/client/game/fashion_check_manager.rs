// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct FashionCheckManager {
  #[doc = "source-name: PlayerInfo"]
  pub player_info: crate::native::client::game::fashion_check_manager_members::PlayerInfoData,
  #[doc = "source-name: Theme"]
  pub theme: crate::native::client::game::fashion_check_manager_members::ThemeData,
  #[doc = "source-name: EquipEvaluations"]
  pub equip_evaluations: crate::native::client::game::fashion_check_manager_members::EquipEvaluationData,
  #[doc = "source-name: HighScore"]
  pub high_score: crate::native::client::game::fashion_check_manager_members::HighScoreData,
  #[doc = "source-name: Preview"]
  pub preview: crate::native::client::game::fashion_check_manager_members::PreviewData,
  #[doc = "source-name: IsCommandSent"]
  pub is_command_sent: u8,
  #[doc = "source-name: IsInfoRequested"]
  pub is_info_requested: u8,
  #[doc = "source-name: IsCustomTalkActive"]
  pub is_custom_talk_active: u8,
  pub __tail: [u8; 5]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::FashionCheckManager {
  /// source-name: Instance
  /// Generated native callable for Instance.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn instance_fd961d35f2<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::client::game::FashionCheckManager, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_fd961d35f263>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn() -> *mut crate::native::client::game::FashionCheckManager =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function() });
    }
  }
}