// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Storage {
  #[doc = "source-name: Agent"]
  pub agent: *mut crate::native::client::ui::agent::AgentInterface,
  #[doc = "source-name: UIModule"]
  pub ui_module: *mut crate::native::client::ui::UIModule,
  pub __pad_0: [u8; 16],
  #[doc = "source-name: _characters"]
  pub _characters:
    [crate::native::client::ui::agent::agent_banner_interface_members::storage_members::CharacterData; 8],
  pub __tail: [u8; 16]
}
