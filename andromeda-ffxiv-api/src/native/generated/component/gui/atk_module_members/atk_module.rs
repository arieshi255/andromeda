// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AddonCallbackEntry {
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonCallbackEntry {
  #[doc = "source-name: AgentInterface"]
  pub const AGENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AgentInterface"]
  pub unsafe fn agent_interface(&self) -> *mut crate::native::client::ui::agent::AgentInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AGENT_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: AgentInterface"]
  pub unsafe fn set_agent_interface(&mut self, value: *mut crate::native::client::ui::agent::AgentInterface) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::AGENT_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonCallbackEntry {
  #[doc = "source-name: EventInterface"]
  pub const EVENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: EventInterface"]
  pub unsafe fn event_interface(
    &self
  ) -> *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVENT_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: EventInterface"]
  pub unsafe fn set_event_interface(
    &mut self,
    value: *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EVENT_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonCallbackEntry {
  #[doc = "source-name: EventKind"]
  pub const EVENT_KIND_OFFSET: usize = 8;
  #[doc = "source-name: EventKind"]
  pub unsafe fn event_kind(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVENT_KIND_OFFSET).cast())
  }
  #[doc = "source-name: EventKind"]
  pub unsafe fn set_event_kind(&mut self, value: u64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EVENT_KIND_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Component.GUI.AtkModule.CallbackHandlerDelegate: unsupported-native-kind-delegate
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum CallbackHandlerDelegate {}
