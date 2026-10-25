// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AstralStackSimple {
  #[doc = "source-name: Active"]
  pub active: u8,
  pub __pad_0: [u8; 7],
  #[doc = "source-name: StackComponent"]
  pub stack_component: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: GlowNode"]
  pub glow_node: *mut crate::native::component::gui::AtkResNode
}
