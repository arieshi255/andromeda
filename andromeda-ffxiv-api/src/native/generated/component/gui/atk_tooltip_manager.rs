// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkTooltipManager {
  pub __storage: [u8; 504]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTooltipManager {
  #[doc = "source-name: AtkEventListener"]
  pub const ATK_EVENT_LISTENER_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventListener"]
  pub unsafe fn atk_event_listener(&self) -> crate::native::component::gui::AtkEventListener {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_EVENT_LISTENER_OFFSET).cast())
  }
  #[doc = "source-name: AtkEventListener"]
  pub unsafe fn set_atk_event_listener(&mut self, value: crate::native::component::gui::AtkEventListener) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_EVENT_LISTENER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTooltipManager {
  #[doc = "source-name: AtkStage"]
  pub const ATK_STAGE_OFFSET: usize = 24;
  #[doc = "source-name: AtkStage"]
  pub unsafe fn atk_stage(&self) -> *mut crate::native::component::gui::AtkStage {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_STAGE_OFFSET).cast())
  }
  #[doc = "source-name: AtkStage"]
  pub unsafe fn set_atk_stage(&mut self, value: *mut crate::native::component::gui::AtkStage) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ATK_STAGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTooltipManager {
  #[doc = "source-name: ParentAddonId"]
  pub const PARENT_ADDON_ID_OFFSET: usize = 488;
  #[doc = "source-name: ParentAddonId"]
  pub unsafe fn parent_addon_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PARENT_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: ParentAddonId"]
  pub unsafe fn set_parent_addon_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PARENT_ADDON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTooltipManager {
  #[doc = "source-name: TargetNode"]
  pub const TARGET_NODE_OFFSET: usize = 32;
  #[doc = "source-name: TargetNode"]
  pub unsafe fn target_node(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_NODE_OFFSET).cast())
  }
  #[doc = "source-name: TargetNode"]
  pub unsafe fn set_target_node(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TARGET_NODE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTooltipManager {
  #[doc = "source-name: TooltipMap"]
  pub const TOOLTIP_MAP_OFFSET: usize = 8;
  #[doc = "source-name: TooltipMap"]
  pub unsafe fn tooltip_map(&self) -> crate::native::std::StdMap__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkresnode__ffxivclientstructs_interop_pointer_c27e0147{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TOOLTIP_MAP_OFFSET).cast())
  }
  #[doc = "source-name: TooltipMap"]
  pub unsafe fn set_tooltip_map(
    &mut self,
    value: crate::native::std::StdMap__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkresnode__ffxivclientstructs_interop_pointer_c27e0147
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TOOLTIP_MAP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTooltipManager {
  #[doc = "source-name: TooltipType"]
  pub const TOOLTIP_TYPE_OFFSET: usize = 500;
  #[doc = "source-name: TooltipType"]
  pub unsafe fn tooltip_type(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TOOLTIP_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: TooltipType"]
  pub unsafe fn set_tooltip_type(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TOOLTIP_TYPE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTooltipManager {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::component::gui::atk_tooltip_manager_members::AtkTooltipManagerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::gui::atk_tooltip_manager_members::AtkTooltipManagerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTooltipManager {
  #[doc = "source-name: _managedInterfaces"]
  pub const _MANAGED_INTERFACES_OFFSET: usize = 40;
  #[doc = "source-name: _managedInterfaces"]
  pub unsafe fn _managed_interfaces(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkmanagedinterface; 8] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_MANAGED_INTERFACES_OFFSET).cast())
  }
  #[doc = "source-name: _managedInterfaces"]
  pub unsafe fn set__managed_interfaces(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkmanagedinterface; 8]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_MANAGED_INTERFACES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTooltipManager {
  #[doc = "source-name: _timers"]
  pub const _TIMERS_OFFSET: usize = 104;
  #[doc = "source-name: _timers"]
  pub unsafe fn _timers(&self) -> [crate::native::component::gui::AtkTimer; 8] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_TIMERS_OFFSET).cast())
  }
  #[doc = "source-name: _timers"]
  pub unsafe fn set__timers(&mut self, value: [crate::native::component::gui::AtkTimer; 8]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_TIMERS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTooltipManager {
  #[doc = "source-name: AtkEventListener.VirtualTable"]
  pub const BASE_ATK_EVENT_LISTENER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventListener.VirtualTable"]
  pub unsafe fn base_atk_event_listener_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_event_listener_members::AtkEventListenerVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_EVENT_LISTENER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct AtkTooltipType(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTooltipType {
  #[doc = "source-name: Action"]
  pub const ACTION: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTooltipType {
  #[doc = "source-name: Item"]
  pub const ITEM: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTooltipType {
  #[doc = "source-name: LovmAction"]
  pub const LOVM_ACTION: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTooltipType {
  #[doc = "source-name: MiragePrismPrismItem"]
  pub const MIRAGE_PRISM_PRISM_ITEM: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTooltipType {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTooltipType {
  #[doc = "source-name: Text"]
  pub const TEXT: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTooltipType {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkTooltipManager {
  /// source-name: DetachTooltip
  /// Generated native callable for DetachTooltip.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn detach_tooltip_63a2aa4cd6<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    target_node: *mut crate::native::component::gui::AtkResNode
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_63a2aa4cd6d0>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkResNode
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, target_node) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkTooltipManager {
  /// source-name: DetachTooltipByAddonId
  /// Generated native callable for DetachTooltipByAddonId.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn detach_tooltip_by_addon_id_1c38c2dccc<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    addon_id: u16,
    remove_events: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_1c38c2dccca2>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u16, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, addon_id, remove_events) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkTooltipManager {
  /// source-name: HideTooltip
  /// Generated native callable for HideTooltip.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn hide_tooltip_cde7a0e0b1<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    parent_id: u16,
    unk: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_cde7a0e0b17c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u16, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, parent_id, unk) });
    }
  }
}