// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GaugeFill {
  #[doc = "source-name: MainFillNode"]
  pub main_fill_node: *mut crate::native::component::gui::AtkNineGridNode,
  #[doc = "source-name: IncreaseFillNode"]
  pub increase_fill_node: *mut crate::native::component::gui::AtkNineGridNode,
  #[doc = "source-name: DecreaseFillNode"]
  pub decrease_fill_node: *mut crate::native::component::gui::AtkNineGridNode
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct GaugeValue {
  #[doc = "source-name: ValueInt"]
  pub value_int: i32,
  #[doc = "source-name: ValueFloatIncreasing"]
  pub value_float_increasing: f32,
  #[doc = "source-name: ValueFloat"]
  pub value_float: f32,
  #[doc = "source-name: ValueFloatDecreasing"]
  pub value_float_decreasing: f32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct GaugeValueTransition {
  #[doc = "source-name: StartValue"]
  pub start_value: i32,
  #[doc = "source-name: EndValue"]
  pub end_value: i32,
  #[doc = "source-name: Progress"]
  pub progress: f32,
  #[doc = "source-name: TransitionLength"]
  pub transition_length: f32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct GaugeValueTransitionData {
  #[doc = "source-name: Increase"]
  pub increase: crate::native::component::gui::atk_component_gauge_bar_members::GaugeValueTransition,
  #[doc = "source-name: Decrease"]
  pub decrease: crate::native::component::gui::atk_component_gauge_bar_members::GaugeValueTransition
}
