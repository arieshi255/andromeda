// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TofuBoardOverview {
  #[doc = "source-name: Objects"]
  pub objects: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_misc_tofufullobject,
  #[doc = "source-name: BoardName"]
  pub board_name: crate::native::client::system::string::Utf8String,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: BoardBackground"]
  pub board_background: u8,
  pub __tail: [u8; 3]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TofuHelper {
  pub __storage: [u8; 32]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuHelper {
  #[doc = "source-name: Data"]
  pub const DATA_OFFSET: usize = 16;
  #[doc = "source-name: Data"]
  pub unsafe fn data(&self) -> *mut crate::native::client::ui::misc::tofu_helper_members::TofuHelperData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DATA_OFFSET).cast())
  }
  #[doc = "source-name: Data"]
  pub unsafe fn set_data(&mut self, value: *mut crate::native::client::ui::misc::tofu_helper_members::TofuHelperData) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuHelper {
  #[doc = "source-name: HelperInterface"]
  pub const HELPER_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: HelperInterface"]
  pub unsafe fn helper_interface(&self) -> crate::native::client::ui::misc::HelperInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HELPER_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: HelperInterface"]
  pub unsafe fn set_helper_interface(&mut self, value: crate::native::client::ui::misc::HelperInterface) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HELPER_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuHelper {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::misc::tofu_helper_members::TofuHelperVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::misc::tofu_helper_members::TofuHelperVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuHelper {
  #[doc = "source-name: HelperInterface.UIModule"]
  pub const BASE_HELPER_INTERFACE_UI_MODULE_OFFSET: usize = 8;
  #[doc = "source-name: HelperInterface.UIModule"]
  pub unsafe fn base_helper_interface_ui_module_ptr(&self) -> *const *mut crate::native::client::ui::UIModule {
    (self as *const Self as *const u8)
      .add(Self::BASE_HELPER_INTERFACE_UI_MODULE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuHelper {
  #[doc = "source-name: HelperInterface.VirtualTable"]
  pub const BASE_HELPER_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: HelperInterface.VirtualTable"]
  pub unsafe fn base_helper_interface_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::misc::helper_interface_members::HelperInterfaceVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_HELPER_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct TofuPackedBoardShare {
  #[doc = "source-name: PackedBoard"]
  pub packed_board: crate::native::client::ui::misc::TofuPackedBoard,
  #[doc = "source-name: _boardName"]
  pub _board_name: [u8; 60],
  #[doc = "source-name: Unk44C"]
  pub unk44c: u32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TofuShareData {
  #[doc = "source-name: _boardIndex"]
  pub _board_index: [u32; 10],
  #[doc = "source-name: SenderContentId"]
  pub sender_content_id: u64,
  #[doc = "source-name: FolderIndex"]
  pub folder_index: u32,
  #[doc = "source-name: TotalBoardsInSharedFolder"]
  pub total_boards_in_shared_folder: u8,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: IsLastBoardInSharedFolder"]
  pub is_last_board_in_shared_folder: u8,
  pub __pad_1: [u8; 7],
  #[doc = "source-name: ShareSession"]
  pub share_session: crate::native::client::ui::misc::TofuShareSession
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TofuShareSession {
  #[doc = "source-name: _boardOverviews"]
  pub _board_overviews: [crate::native::client::ui::misc::TofuBoardOverview; 10],
  #[doc = "source-name: _boards"]
  pub _boards: [crate::native::client::ui::misc::TofuPackedBoardShare; 10],
  #[doc = "source-name: _folderName"]
  pub _folder_name: [u8; 60],
  #[doc = "source-name: SendCooldownSeconds"]
  pub send_cooldown_seconds: f32,
  #[doc = "source-name: SendState"]
  pub send_state: crate::native::client::ui::misc::SendState,
  #[doc = "source-name: CurrentBoardIndex"]
  pub current_board_index: u32,
  #[doc = "source-name: TotalBoardsInSharedFolder"]
  pub total_boards_in_shared_folder: u32,
  pub __pad_0: [u8; 12],
  #[doc = "source-name: CurrentShareContentId"]
  pub current_share_content_id: u64,
  pub __pad_1: [u8; 232],
  #[doc = "source-name: IsNotSending"]
  pub is_not_sending: u8,
  pub __pad_2: [u8; 7],
  #[doc = "source-name: Data"]
  pub data: *mut crate::native::client::ui::misc::tofu_helper_members::TofuHelperData,
  pub __pad_3: [u8; 8],
  #[doc = "source-name: TofuHelper"]
  pub tofu_helper: *mut crate::native::client::ui::misc::TofuHelper,
  #[doc = "source-name: UIModule"]
  pub ui_module: *mut crate::native::client::ui::UIModule,
  pub __tail: [u8; 24]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::TofuBoardOverview {
  /// source-name: WriteToUnpackedBoard
  /// Generated native callable for WriteToUnpackedBoard.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn write_to_unpacked_board_64c6891f26<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    target: *mut crate::native::client::ui::misc::TofuUnpackedBoard,
    size: i32,
    color_data_manager: *mut crate::native::client::ui::RaptureAtkColorDataManager
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_64c6891f263c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::ui::misc::TofuUnpackedBoard,
        i32,
        *mut crate::native::client::ui::RaptureAtkColorDataManager
      ) -> u32 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, target, size, color_data_manager) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::TofuHelper {
  /// source-name: HandleRealTimeUpdatePacket
  /// Generated native callable for HandleRealTimeUpdatePacket.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn handle_real_time_update_packet_26c06811e3<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    packet: *mut core::ffi::c_void
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_26c06811e321>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut core::ffi::c_void) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, packet) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::TofuHelper {
  /// source-name: HandleStartSharingPacket
  /// Generated native callable for HandleStartSharingPacket.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn handle_start_sharing_packet_0fb4fc5bcd<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    packet: *mut core::ffi::c_void
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0fb4fc5bcdd2>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut core::ffi::c_void) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, packet) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::TofuHelper {
  /// source-name: HandleStopSharingPacket
  /// Generated native callable for HandleStopSharingPacket.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn handle_stop_sharing_packet_e95fc03374<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    packet: *mut core::ffi::c_void
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e95fc03374ec>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut core::ffi::c_void) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, packet) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::TofuHelper {
  /// source-name: HandleTofuConfirmationPacket
  /// Generated native callable for HandleTofuConfirmationPacket.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn handle_tofu_confirmation_packet_0ba7a599bb<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    packet: *mut core::ffi::c_void
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0ba7a599bb62>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut core::ffi::c_void) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, packet) });
    }
  }
}