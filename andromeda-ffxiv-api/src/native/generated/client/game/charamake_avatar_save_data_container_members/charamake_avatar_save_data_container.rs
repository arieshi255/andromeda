// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ContainerInterface {
    #[doc = "source-name: VirtualTable"]
    pub virtual_table: *mut crate::native::client::game::charamake_avatar_save_data_container_members::container_interface_members::ContainerInterfaceVirtualTable,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct FixedContainer {
  pub __storage: [u8; 12824]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedContainer {
  #[doc = "source-name: ContainerInterface"]
  pub const CONTAINER_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: ContainerInterface"]
  pub unsafe fn container_interface(
    &self
  ) -> crate::native::client::game::charamake_avatar_save_data_container_members::ContainerInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTAINER_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: ContainerInterface"]
  pub unsafe fn set_container_interface(
    &mut self,
    value: crate::native::client::game::charamake_avatar_save_data_container_members::ContainerInterface
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTAINER_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedContainer {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::game::charamake_avatar_save_data_container_members::fixed_container_members::FixedContainerVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::charamake_avatar_save_data_container_members::fixed_container_members::FixedContainerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedContainer {
  #[doc = "source-name: _slots"]
  pub const _SLOTS_OFFSET: usize = 8;
  #[doc = "source-name: _slots"]
  pub unsafe fn _slots(
    &self
  ) -> [crate::native::client::game::charamake_avatar_save_data_container_members::SavedAppearanceSlot; 40] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_SLOTS_OFFSET).cast())
  }
  #[doc = "source-name: _slots"]
  pub unsafe fn set__slots(
    &mut self,
    value: [crate::native::client::game::charamake_avatar_save_data_container_members::SavedAppearanceSlot; 40]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_SLOTS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedContainer {
  #[doc = "source-name: ContainerInterface.VirtualTable"]
  pub const BASE_CONTAINER_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ContainerInterface.VirtualTable"]  pub unsafe fn base_container_interface_virtual_table_ptr(&self) -> *const *mut crate::native::client::game::charamake_avatar_save_data_container_members::container_interface_members::ContainerInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTAINER_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct FreeTrialContainer {
  pub __storage: [u8; 2000]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FreeTrialContainer {
  #[doc = "source-name: ContainerInterface"]
  pub const CONTAINER_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: ContainerInterface"]
  pub unsafe fn container_interface(
    &self
  ) -> crate::native::client::game::charamake_avatar_save_data_container_members::ContainerInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTAINER_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: ContainerInterface"]
  pub unsafe fn set_container_interface(
    &mut self,
    value: crate::native::client::game::charamake_avatar_save_data_container_members::ContainerInterface
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTAINER_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FreeTrialContainer {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::game::charamake_avatar_save_data_container_members::free_trial_container_members::FreeTrialContainerVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::charamake_avatar_save_data_container_members::free_trial_container_members::FreeTrialContainerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FreeTrialContainer {
  #[doc = "source-name: ContainerInterface.VirtualTable"]
  pub const BASE_CONTAINER_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ContainerInterface.VirtualTable"]  pub unsafe fn base_container_interface_virtual_table_ptr(&self) -> *const *mut crate::native::client::game::charamake_avatar_save_data_container_members::container_interface_members::ContainerInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTAINER_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct SavedAppearanceSlot {
  #[doc = "source-name: Magic"]
  pub magic: u32,
  #[doc = "source-name: Version"]
  pub version: u32,
  #[doc = "source-name: CustomizeDataHash"]
  pub customize_data_hash: u32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: CustomizeData"]
  pub customize_data: crate::native::client::game::character::CustomizeData,
  pub __pad_1: [u8; 2],
  #[doc = "source-name: Timestamp"]
  pub timestamp: i32,
  #[doc = "source-name: _label"]
  pub _label: [u8; 64],
  pub __pad_2: [u8; 196],
  #[doc = "source-name: Status"]
  pub status: crate::native::client::game::SavedAppearanceSlotStatus,
  pub __pad_3: [u8; 4],
  #[doc = "source-name: SlotIndex"]
  pub slot_index: u8,
  pub __tail: [u8; 3]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct VariableContainer {
  pub __storage: [u8; 48]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VariableContainer {
  #[doc = "source-name: ContainerInterface"]
  pub const CONTAINER_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: ContainerInterface"]
  pub unsafe fn container_interface(
    &self
  ) -> crate::native::client::game::charamake_avatar_save_data_container_members::ContainerInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTAINER_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: ContainerInterface"]
  pub unsafe fn set_container_interface(
    &mut self,
    value: crate::native::client::game::charamake_avatar_save_data_container_members::ContainerInterface
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTAINER_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VariableContainer {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::game::charamake_avatar_save_data_container_members::variable_container_members::VariableContainerVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::charamake_avatar_save_data_container_members::variable_container_members::VariableContainerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VariableContainer {
  #[doc = "source-name: ContainerInterface.VirtualTable"]
  pub const BASE_CONTAINER_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ContainerInterface.VirtualTable"]  pub unsafe fn base_container_interface_virtual_table_ptr(&self) -> *const *mut crate::native::client::game::charamake_avatar_save_data_container_members::container_interface_members::ContainerInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTAINER_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::charamake_avatar_save_data_container_members::ContainerInterface {
  /// source-name: GetMaxSlotCount
  /// Generated native callable for GetMaxSlotCount.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_max_slot_count_1689b23e61<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_1689b23e613c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::charamake_avatar_save_data_container_members::ContainerInterface {
  /// source-name: GetSlot
  /// Generated native callable for GetSlot.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_slot_6802dc9be2<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    slot_index: u8
  ) -> Result<
    *mut crate::native::client::game::charamake_avatar_save_data_container_members::SavedAppearanceSlot,
    crate::native::support::CallError
  > {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6802dc9be2cf>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> *mut crate::native::client::game::charamake_avatar_save_data_container_members::SavedAppearanceSlot = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, slot_index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::charamake_avatar_save_data_container_members::ContainerInterface {
  /// source-name: GetValidSlotCount
  /// Generated native callable for GetValidSlotCount.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_valid_slot_count_c6d9571395<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c6d95713957e>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::charamake_avatar_save_data_container_members::ContainerInterface {
  /// source-name: IsSlotValid
  /// Generated native callable for IsSlotValid.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_slot_valid_110507f570<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    slot_index: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_110507f5707d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, slot_index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::charamake_avatar_save_data_container_members::ContainerInterface {
  /// source-name: UpdateValidSlotCount
  /// Generated native callable for UpdateValidSlotCount.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_valid_slot_count_588fcee05e<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_588fcee05e9e>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}