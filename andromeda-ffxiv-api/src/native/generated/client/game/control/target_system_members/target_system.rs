// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CircleManager {
  #[doc = "source-name: IFilterCommand"]
  pub i_filter_command: crate::native::client::game::object::IFilterCommand,
  #[doc = "source-name: WeaponDrawn"]
  pub weapon_drawn: u8,
  pub __pad_0: [u8; 7],
  #[doc = "source-name: Framework"]
  pub framework: *mut crate::native::client::system::framework::Framework,
  #[doc = "source-name: FilterGroupIndex"]
  pub filter_group_index: u32,
  #[doc = "source-name: FilterGroupIndex2"]
  pub filter_group_index2: u32,
  #[doc = "source-name: CyclingEnabled"]
  pub cycling_enabled: u8,
  #[doc = "source-name: CustomFilterEnabled"]
  pub custom_filter_enabled: u8,
  #[doc = "source-name: _customFilters"]
  pub _custom_filters: [u8; 4],
  #[doc = "source-name: _targetFilters"]
  pub _target_filters: [u8; 11],
  pub __tail: [u8; 7]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct OutlineInfo {
  #[doc = "source-name: MouseOverTarget"]
  pub mouse_over_target: *mut crate::native::client::game::object::GameObject,
  #[doc = "source-name: SoftTarget"]
  pub soft_target: *mut crate::native::client::game::object::GameObject
}
