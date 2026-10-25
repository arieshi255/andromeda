// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct WKSContentInventoryContainer {
  pub __storage: [u8; 64]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryContainer {
  #[doc = "source-name: ContentInventoryContainer"]
  pub const CONTENT_INVENTORY_CONTAINER_OFFSET: usize = 0;
  #[doc = "source-name: ContentInventoryContainer"]
  pub unsafe fn content_inventory_container(&self) -> crate::native::client::game::ContentInventoryContainer {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONTENT_INVENTORY_CONTAINER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ContentInventoryContainer"]
  pub unsafe fn set_content_inventory_container(
    &mut self,
    value: crate::native::client::game::ContentInventoryContainer
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONTENT_INVENTORY_CONTAINER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryContainer {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::game::wks::wks_content_inventory_container_members::WKSContentInventoryContainerVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::wks::wks_content_inventory_container_members::WKSContentInventoryContainerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryContainer {
  #[doc = "source-name: WKSItems"]
  pub const WKS_ITEMS_OFFSET: usize = 40;
  #[doc = "source-name: WKSItems"]
  pub unsafe fn wks_items(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_wks_wkscontentinventoryitem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WKS_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: WKSItems"]
  pub unsafe fn set_wks_items(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_wks_wkscontentinventoryitem
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::WKS_ITEMS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryContainer {
  #[doc = "source-name: ContentInventoryContainer.InventoryContainer"]
  pub const BASE_CONTENT_INVENTORY_CONTAINER_INVENTORY_CONTAINER_OFFSET: usize = 0;
  #[doc = "source-name: ContentInventoryContainer.InventoryContainer"]
  pub unsafe fn base_content_inventory_container_inventory_container_ptr(
    &self
  ) -> *const crate::native::client::game::InventoryContainer {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_INVENTORY_CONTAINER_INVENTORY_CONTAINER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryContainer {
  #[doc = "source-name: ContentInventoryContainer.InventoryType"]
  pub const BASE_CONTENT_INVENTORY_CONTAINER_INVENTORY_TYPE_OFFSET: usize = 32;
  #[doc = "source-name: ContentInventoryContainer.InventoryType"]
  pub unsafe fn base_content_inventory_container_inventory_type_ptr(
    &self
  ) -> *const crate::native::client::game::InventoryType {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_INVENTORY_CONTAINER_INVENTORY_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryContainer {
  #[doc = "source-name: ContentInventoryContainer.IsLoaded"]
  pub const BASE_CONTENT_INVENTORY_CONTAINER_IS_LOADED_OFFSET: usize = 24;
  #[doc = "source-name: ContentInventoryContainer.IsLoaded"]
  pub unsafe fn base_content_inventory_container_is_loaded_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_INVENTORY_CONTAINER_IS_LOADED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryContainer {
  #[doc = "source-name: ContentInventoryContainer.Items"]
  pub const BASE_CONTENT_INVENTORY_CONTAINER_ITEMS_OFFSET: usize = 8;
  #[doc = "source-name: ContentInventoryContainer.Items"]
  pub unsafe fn base_content_inventory_container_items_ptr(
    &self
  ) -> *const *mut crate::native::client::game::InventoryItem {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_INVENTORY_CONTAINER_ITEMS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryContainer {
  #[doc = "source-name: ContentInventoryContainer.Size"]
  pub const BASE_CONTENT_INVENTORY_CONTAINER_SIZE_OFFSET: usize = 20;
  #[doc = "source-name: ContentInventoryContainer.Size"]
  pub unsafe fn base_content_inventory_container_size_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_INVENTORY_CONTAINER_SIZE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryContainer {
  #[doc = "source-name: ContentInventoryContainer.Type"]
  pub const BASE_CONTENT_INVENTORY_CONTAINER_TYPE__OFFSET: usize = 16;
  #[doc = "source-name: ContentInventoryContainer.Type"]
  pub unsafe fn base_content_inventory_container_type__ptr(&self) -> *const crate::native::client::game::InventoryType {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_INVENTORY_CONTAINER_TYPE__OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryContainer {
  #[doc = "source-name: ContentInventoryContainer.VirtualTable"]
  pub const BASE_CONTENT_INVENTORY_CONTAINER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ContentInventoryContainer.VirtualTable"]
  pub unsafe fn base_content_inventory_container_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::content_inventory_container_members::ContentInventoryContainerVirtualTable
  {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_INVENTORY_CONTAINER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::wks::WKSContentInventoryContainer {
  /// source-name: ClearItems
  /// Generated native callable for ClearItems.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn clear_items_1275691998<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_1275691998b8>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}