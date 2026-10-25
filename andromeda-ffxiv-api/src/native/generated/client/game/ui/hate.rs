// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct Hate {
  #[doc = "source-name: _hateInfo"]
  pub _hate_info: [crate::native::client::game::ui::HateInfo; 32],
  #[doc = "source-name: HateArrayLength"]
  pub hate_array_length: i32,
  #[doc = "source-name: HateTargetId"]
  pub hate_target_id: u32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct HateInfo {
  #[doc = "source-name: EntityId"]
  pub entity_id: u32,
  #[doc = "source-name: Enmity"]
  pub enmity: i32
}
