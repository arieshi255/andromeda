// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct ChocoboTaxiManager {
  #[doc = "source-name: Id"]
  pub id: u32,
  #[doc = "source-name: ClientPathId"]
  pub client_path_id: u32,
  pub __pad_0: [u8; 24],
  #[doc = "source-name: DismountPosition"]
  pub dismount_position: crate::native::common::math::Vector3,
  #[doc = "source-name: State"]
  pub state: crate::native::client::game::ChocoboTaxiState,
  #[doc = "source-name: RegisteredForDutyErrorShown"]
  pub registered_for_duty_error_shown: u8,
  pub __tail: [u8; 11]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ChocoboTaxiState(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChocoboTaxiState {
  #[doc = "source-name: Landing"]
  pub const LANDING: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChocoboTaxiState {
  #[doc = "source-name: Mounting"]
  pub const MOUNTING: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChocoboTaxiState {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChocoboTaxiState {
  #[doc = "source-name: Traveling"]
  pub const TRAVELING: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChocoboTaxiState {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ChocoboTaxiManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_e9bb2d2c6f<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_e9bb2d2c6f1d>()?;
    __andromeda_prepared.revalidate(context)
  }
}