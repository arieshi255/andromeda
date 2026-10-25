// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Telepo {
  pub __storage: [u8; 88]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Telepo {
  #[doc = "source-name: ActiveTeleportRequest"]
  pub const ACTIVE_TELEPORT_REQUEST_OFFSET: usize = 81;
  #[doc = "source-name: ActiveTeleportRequest"]
  pub unsafe fn active_teleport_request(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTIVE_TELEPORT_REQUEST_OFFSET).cast())
  }
  #[doc = "source-name: ActiveTeleportRequest"]
  pub unsafe fn set_active_teleport_request(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ACTIVE_TELEPORT_REQUEST_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Telepo {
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
impl Telepo {
  #[doc = "source-name: TeleportList"]
  pub const TELEPORT_LIST_OFFSET: usize = 16;
  #[doc = "source-name: TeleportList"]
  pub unsafe fn teleport_list(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_ui_teleportinfo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TELEPORT_LIST_OFFSET).cast())
  }
  #[doc = "source-name: TeleportList"]
  pub unsafe fn set_teleport_list(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_ui_teleportinfo
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TELEPORT_LIST_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Telepo {
  #[doc = "source-name: UseTicketInvoker"]
  pub const USE_TICKET_INVOKER_OFFSET: usize = 40;
  #[doc = "source-name: UseTicketInvoker"]
  pub unsafe fn use_ticket_invoker(&self) -> crate::native::client::game::ui::telepo_members::SelectUseTicketInvoker {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::USE_TICKET_INVOKER_OFFSET).cast())
  }
  #[doc = "source-name: UseTicketInvoker"]
  pub unsafe fn set_use_ticket_invoker(
    &mut self,
    value: crate::native::client::game::ui::telepo_members::SelectUseTicketInvoker
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::USE_TICKET_INVOKER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Telepo {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::game::ui::telepo_members::TelepoVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::ui::telepo_members::TelepoVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Telepo {
  #[doc = "source-name: AtkEventInterface.VirtualTable"]
  pub const BASE_ATK_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventInterface.VirtualTable"]  pub unsafe fn base_atk_event_interface_virtual_table_ptr(&self) -> *const *mut crate::native::component::gui::atk_module_interface_members::atk_event_interface_members::AtkEventInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TeleportInfo {
  #[doc = "source-name: AetheryteId"]
  pub aetheryte_id: u32,
  #[doc = "source-name: GilCost"]
  pub gil_cost: u32,
  #[doc = "source-name: TerritoryId"]
  pub territory_id: u16,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: EstateType"]
  pub estate_type: crate::native::client::game::EstateType,
  #[doc = "source-name: HouseId"]
  pub house_id: crate::native::client::game::HouseId,
  #[doc = "source-name: Ward"]
  pub ward: u8,
  #[doc = "source-name: Plot"]
  pub plot: u8,
  #[doc = "source-name: SubIndex"]
  pub sub_index: u8,
  #[doc = "source-name: IsFavourite"]
  pub is_favourite: u8,
  #[doc = "source-name: IsFreeAetheryte"]
  pub is_free_aetheryte: u8,
  pub __tail: [u8; 3]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::Telepo {
  /// source-name: GetTeleportCost
  /// Generated native callable for GetTeleportCost.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_teleport_cost_7c65cdd06d<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    aetheryte_row: *mut core::ffi::c_void,
    multiplier: i16,
    favored: u8,
    resident_area: u8
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7c65cdd06dc8>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut core::ffi::c_void, i16, u8, u8) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(__andromeda_receiver, aetheryte_row, multiplier, favored, resident_area)
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::Telepo {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_a9048194ff<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_a9048194ff14>()?;
    __andromeda_prepared.revalidate(context)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::Telepo {
  /// source-name: Teleport
  /// Generated native callable for Teleport.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn teleport_ee5019da10<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    aetheryte_id: u32,
    sub_index: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ee5019da10f2>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u8) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, aetheryte_id, sub_index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::Telepo {
  /// source-name: UpdateAetheryteList
  /// Generated native callable for UpdateAetheryteList.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_aetheryte_list_91e0e3161c<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<
    *mut crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_ui_teleportinfo,
    crate::native::support::CallError
  > {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_91e0e3161c4f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_ui_teleportinfo = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}