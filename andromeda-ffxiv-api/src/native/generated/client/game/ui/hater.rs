// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct Hater {
  #[doc = "source-name: _haters"]
  pub _haters: [crate::native::client::game::ui::HaterInfo; 32],
  #[doc = "source-name: HaterCount"]
  pub hater_count: i32,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct HaterInfo {
  #[doc = "source-name: _name"]
  pub _name: [u8; 64],
  #[doc = "source-name: EntityId"]
  pub entity_id: u32,
  #[doc = "source-name: Enmity"]
  pub enmity: i32
}
