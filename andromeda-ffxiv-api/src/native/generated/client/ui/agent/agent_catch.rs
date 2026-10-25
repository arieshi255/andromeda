// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentCatch {
  pub __storage: [u8; 64]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCatch {
  #[doc = "source-name: AgentInterface"]
  pub const AGENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AgentInterface"]
  pub unsafe fn agent_interface(&self) -> crate::native::client::ui::agent::AgentInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AGENT_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: AgentInterface"]
  pub unsafe fn set_agent_interface(&mut self, value: crate::native::client::ui::agent::AgentInterface) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::AGENT_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCatch {
  #[doc = "source-name: Amount"]
  pub const AMOUNT_OFFSET: usize = 46;
  #[doc = "source-name: Amount"]
  pub unsafe fn amount(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AMOUNT_OFFSET).cast())
  }
  #[doc = "source-name: Amount"]
  pub unsafe fn set_amount(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::AMOUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCatch {
  #[doc = "source-name: IsFirstTimeCatch"]
  pub const IS_FIRST_TIME_CATCH_OFFSET: usize = 52;
  #[doc = "source-name: IsFirstTimeCatch"]
  pub unsafe fn is_first_time_catch(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_FIRST_TIME_CATCH_OFFSET).cast())
  }
  #[doc = "source-name: IsFirstTimeCatch"]
  pub unsafe fn set_is_first_time_catch(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_FIRST_TIME_CATCH_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCatch {
  #[doc = "source-name: IsLarge"]
  pub const IS_LARGE_OFFSET: usize = 50;
  #[doc = "source-name: IsLarge"]
  pub unsafe fn is_large(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_LARGE_OFFSET).cast())
  }
  #[doc = "source-name: IsLarge"]
  pub unsafe fn set_is_large(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IS_LARGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCatch {
  #[doc = "source-name: IsMoochable"]
  pub const IS_MOOCHABLE_OFFSET: usize = 51;
  #[doc = "source-name: IsMoochable"]
  pub unsafe fn is_moochable(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_MOOCHABLE_OFFSET).cast())
  }
  #[doc = "source-name: IsMoochable"]
  pub unsafe fn set_is_moochable(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IS_MOOCHABLE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCatch {
  #[doc = "source-name: ItemId"]
  pub const ITEM_ID_OFFSET: usize = 40;
  #[doc = "source-name: ItemId"]
  pub unsafe fn item_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_ID_OFFSET).cast())
  }
  #[doc = "source-name: ItemId"]
  pub unsafe fn set_item_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEM_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCatch {
  #[doc = "source-name: Level"]
  pub const LEVEL_OFFSET: usize = 47;
  #[doc = "source-name: Level"]
  pub unsafe fn level(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LEVEL_OFFSET).cast())
  }
  #[doc = "source-name: Level"]
  pub unsafe fn set_level(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LEVEL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCatch {
  #[doc = "source-name: OceanStars"]
  pub const OCEAN_STARS_OFFSET: usize = 49;
  #[doc = "source-name: OceanStars"]
  pub unsafe fn ocean_stars(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OCEAN_STARS_OFFSET).cast())
  }
  #[doc = "source-name: OceanStars"]
  pub unsafe fn set_ocean_stars(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OCEAN_STARS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCatch {
  #[doc = "source-name: Size"]
  pub const SIZE_OFFSET: usize = 44;
  #[doc = "source-name: Size"]
  pub unsafe fn size(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SIZE_OFFSET).cast())
  }
  #[doc = "source-name: Size"]
  pub unsafe fn set_size(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SIZE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCatch {
  #[doc = "source-name: Stars"]
  pub const STARS_OFFSET: usize = 48;
  #[doc = "source-name: Stars"]
  pub unsafe fn stars(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STARS_OFFSET).cast())
  }
  #[doc = "source-name: Stars"]
  pub unsafe fn set_stars(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STARS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCatch {
  #[doc = "source-name: Unk35"]
  pub const UNK35_OFFSET: usize = 53;
  #[doc = "source-name: Unk35"]
  pub unsafe fn unk35(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK35_OFFSET).cast())
  }
  #[doc = "source-name: Unk35"]
  pub unsafe fn set_unk35(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK35_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCatch {
  #[doc = "source-name: Unk36"]
  pub const UNK36_OFFSET: usize = 54;
  #[doc = "source-name: Unk36"]
  pub unsafe fn unk36(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK36_OFFSET).cast())
  }
  #[doc = "source-name: Unk36"]
  pub unsafe fn set_unk36(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK36_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCatch {
  #[doc = "source-name: Unk38"]
  pub const UNK38_OFFSET: usize = 56;
  #[doc = "source-name: Unk38"]
  pub unsafe fn unk38(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK38_OFFSET).cast())
  }
  #[doc = "source-name: Unk38"]
  pub unsafe fn set_unk38(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK38_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCatch {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_catch_members::AgentCatchVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_catch_members::AgentCatchVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCatch {
  #[doc = "source-name: AgentInterface.AddonId"]
  pub const BASE_AGENT_INTERFACE_ADDON_ID_OFFSET: usize = 32;
  #[doc = "source-name: AgentInterface.AddonId"]
  pub unsafe fn base_agent_interface_addon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_ADDON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCatch {
  #[doc = "source-name: AgentInterface.AtkEventInterface"]
  pub const BASE_AGENT_INTERFACE_ATK_EVENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AgentInterface.AtkEventInterface"]
  pub unsafe fn base_agent_interface_atk_event_interface_ptr(
    &self
  ) -> *const crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_ATK_EVENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCatch {
  #[doc = "source-name: AgentInterface.OpenerEventInterface"]
  pub const BASE_AGENT_INTERFACE_OPENER_EVENT_INTERFACE_OFFSET: usize = 24;
  #[doc = "source-name: AgentInterface.OpenerEventInterface"]
  pub unsafe fn base_agent_interface_opener_event_interface_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_OPENER_EVENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCatch {
  #[doc = "source-name: AgentInterface.UIModuleInterface"]
  pub const BASE_AGENT_INTERFACE_UI_MODULE_INTERFACE_OFFSET: usize = 16;
  #[doc = "source-name: AgentInterface.UIModuleInterface"]
  pub unsafe fn base_agent_interface_ui_module_interface_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::UIModuleInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_UI_MODULE_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCatch {
  #[doc = "source-name: AgentInterface.VirtualTable"]
  pub const BASE_AGENT_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AgentInterface.VirtualTable"]
  pub unsafe fn base_agent_interface_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::agent::agent_interface_members::AgentInterfaceVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentCatch {
  /// source-name: UpdateCatch
  /// Generated native callable for UpdateCatch.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_catch_3ba8989931<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    item_id: u32,
    is_large: u8,
    size: u16,
    amount: u8,
    level: u8,
    stars: u8,
    ocean_stars: u8,
    is_moochable: u8,
    is_first_time_catch: u8,
    a11: u8,
    a12: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_3ba89899315a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32,
        u8,
        u16,
        u8,
        u8,
        u8,
        u8,
        u8,
        u8,
        u8,
        u8
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          item_id,
          is_large,
          size,
          amount,
          level,
          stars,
          ocean_stars,
          is_moochable,
          is_first_time_catch,
          a11,
          a12
        )
      });
    }
  }
}