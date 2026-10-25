// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct EventHandlerSelector {
  pub __storage: [u8; 1064]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerSelector {
  #[doc = "source-name: AddonId"]
  pub const ADDON_ID_OFFSET: usize = 1052;
  #[doc = "source-name: AddonId"]
  pub unsafe fn addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: AddonId"]
  pub unsafe fn set_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ADDON_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerSelector {
  #[doc = "source-name: AtkEventInterface"]
  pub const ATK_EVENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventInterface"]
  pub unsafe fn atk_event_interface(
    &self
  ) -> crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_EVENT_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: AtkEventInterface"]
  pub unsafe fn set_atk_event_interface(
    &mut self,
    value: crate::native::component::gui::atk_module_interface_members::AtkEventInterface
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_EVENT_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerSelector {
  #[doc = "source-name: OptionsCount"]
  pub const OPTIONS_COUNT_OFFSET: usize = 1048;
  #[doc = "source-name: OptionsCount"]
  pub unsafe fn options_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OPTIONS_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: OptionsCount"]
  pub unsafe fn set_options_count(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::OPTIONS_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerSelector {
  #[doc = "source-name: Target"]
  pub const TARGET_OFFSET: usize = 16;
  #[doc = "source-name: Target"]
  pub unsafe fn target(&self) -> *mut crate::native::client::game::object::GameObject {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_OFFSET).cast())
  }
  #[doc = "source-name: Target"]
  pub unsafe fn set_target(&mut self, value: *mut crate::native::client::game::object::GameObject) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TARGET_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerSelector {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::event::event_handler_selector_members::EventHandlerSelectorVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::event::event_handler_selector_members::EventHandlerSelectorVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerSelector {
  #[doc = "source-name: _options"]
  pub const _OPTIONS_OFFSET: usize = 24;
  #[doc = "source-name: _options"]
  pub unsafe fn _options(&self) -> [crate::native::client::game::event::event_handler_selector_members::Option; 32] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_OPTIONS_OFFSET).cast())
  }
  #[doc = "source-name: _options"]
  pub unsafe fn set__options(
    &mut self,
    value: [crate::native::client::game::event::event_handler_selector_members::Option; 32]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_OPTIONS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerSelector {
  #[doc = "source-name: AtkEventInterface.VirtualTable"]
  pub const BASE_ATK_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventInterface.VirtualTable"]  pub unsafe fn base_atk_event_interface_virtual_table_ptr(&self) -> *const *mut crate::native::component::gui::atk_module_interface_members::atk_event_interface_members::AtkEventInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::EventHandlerSelector {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_0cddee80ba<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_0cddee80ba80>()?;
    __andromeda_prepared.revalidate(context)
  }
}