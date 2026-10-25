// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct EfficiencyCalculation {
  #[doc = "source-name: BaseActionId"]
  pub base_action_id: u32,
  #[doc = "source-name: ActionId"]
  pub action_id: u32,
  #[doc = "source-name: ProgressEfficiency"]
  pub progress_efficiency: u16,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: ProgressIncrease"]
  pub progress_increase: u32,
  #[doc = "source-name: QualityEfficiency"]
  pub quality_efficiency: u16,
  pub __pad_1: [u8; 2],
  #[doc = "source-name: QualityIncrease"]
  pub quality_increase: u32,
  pub __pad_2: [u8; 2],
  #[doc = "source-name: ActionStatus"]
  pub action_status: crate::native::client::ui::agent::SimulatorActionStatus,
  pub __tail: [u8; 1]
}
