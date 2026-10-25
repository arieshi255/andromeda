// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentTofuList {
  pub __storage: [u8; 56]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTofuList {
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
impl AgentTofuList {
  #[doc = "source-name: Data"]
  pub const DATA_OFFSET: usize = 40;
  #[doc = "source-name: Data"]
  pub unsafe fn data(&self) -> *mut crate::native::client::ui::agent::TofuListData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DATA_OFFSET).cast())
  }
  #[doc = "source-name: Data"]
  pub unsafe fn set_data(&mut self, value: *mut crate::native::client::ui::agent::TofuListData) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTofuList {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_tofu_list_members::AgentTofuListVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_tofu_list_members::AgentTofuListVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTofuList {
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
impl AgentTofuList {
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
impl AgentTofuList {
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
impl AgentTofuList {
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
impl AgentTofuList {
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
#[repr(C, align(8))]
pub struct TofuBoard {
  #[doc = "source-name: Objects"]
  pub objects: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_misc_tofufullobject,
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Background"]
  pub background: u8,
  pub __tail: [u8; 3]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TofuBoardShort {
  #[doc = "source-name: Board"]
  pub board: *mut crate::native::client::ui::agent::TofuBoard,
  #[doc = "source-name: Name"]
  pub name: *const core::ffi::c_char,
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TofuListData {
  #[doc = "source-name: _boards"]
  pub _boards: [crate::native::client::ui::agent::TofuBoard; 70],
  #[doc = "source-name: _boardShorts"]
  pub _board_shorts: [crate::native::client::ui::agent::TofuBoardShort; 70],
  #[doc = "source-name: TotalSavedList"]
  pub total_saved_list: u32,
  #[doc = "source-name: TotalSavedBoards"]
  pub total_saved_boards: u32,
  #[doc = "source-name: TotalSaved"]
  pub total_saved: u32,
  #[doc = "source-name: SavedSelectedIndex"]
  pub saved_selected_index: i32,
  #[doc = "source-name: TotalSharedList"]
  pub total_shared_list: u32,
  #[doc = "source-name: TotalSharedBoards"]
  pub total_shared_boards: u32,
  #[doc = "source-name: TotalShared"]
  pub total_shared: u32,
  #[doc = "source-name: SharedSelectedIndex"]
  pub shared_selected_index: i32,
  #[doc = "source-name: MoveToFolderDialog"]
  pub move_to_folder_dialog: crate::native::client::ui::agent::TofuMoveToFolder,
  #[doc = "source-name: SettingsDialog"]
  pub settings_dialog: crate::native::client::ui::agent::TofuSettings,
  #[doc = "source-name: SelectYesNoText"]
  pub select_yes_no_text: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Agent"]
  pub agent: *mut crate::native::client::ui::agent::AgentTofuList,
  #[doc = "source-name: UIModule"]
  pub ui_module: *mut crate::native::client::ui::UIModule,
  #[doc = "source-name: Unk3E70"]
  pub unk3e70: isize,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Unk3E7C"]
  pub unk3e7c: u8,
  pub __pad_1: [u8; 7],
  #[doc = "source-name: IsSharedListOpen"]
  pub is_shared_list_open: u32,
  #[doc = "source-name: Unk3E88"]
  pub unk3e88: i32,
  #[doc = "source-name: ChildAddonId"]
  pub child_addon_id: u32,
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TofuMoveToFolder {
  pub __pad_0: [u8; 24],
  #[doc = "source-name: Unk18"]
  pub unk18: u8,
  pub __pad_1: [u8; 71],
  #[doc = "source-name: _selectedBoardObjects"]
  pub _selected_board_objects: [crate::native::client::ui::misc::TofuShortObject; 75],
  pub __pad_2: [u8; 4],
  #[doc = "source-name: _boardName"]
  pub _board_name: [u8; 64],
  pub __pad_3: [u8; 12],
  #[doc = "source-name: Unk1118"]
  pub unk1118: isize,
  #[doc = "source-name: NumberOfFolders"]
  pub number_of_folders: u8,
  pub __pad_4: [u8; 7],
  #[doc = "source-name: Agent"]
  pub agent: *mut crate::native::client::ui::agent::AgentTofuList,
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TofuSettings {
  pub __pad_0: [u8; 72],
  #[doc = "source-name: IsSeparate"]
  pub is_separate: u8,
  pub __pad_1: [u8; 123],
  #[doc = "source-name: IconHighlight"]
  pub icon_highlight: u8,
  pub __pad_2: [u8; 11],
  #[doc = "source-name: Agent"]
  pub agent: *mut crate::native::client::ui::agent::AgentTofuList,
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentTofuList {
  /// source-name: ContextMenuOptions
  /// Generated native callable for ContextMenuOptions.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn context_menu_options_54c5a9f29f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    values: *mut crate::native::component::gui::AtkValue,
    value_count: u32,
    code: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_54c5a9f29fe6>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkValue,
        u32,
        u32
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, values, value_count, code) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::TofuListData {
  /// source-name: RenameItem
  /// Generated native callable for RenameItem.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn rename_item_e4b127940d<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: i32,
    new_name: *mut crate::native::client::system::string::Utf8String
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e4b127940dc8>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        i32,
        *mut crate::native::client::system::string::Utf8String
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index, new_name) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::TofuListData {
  /// source-name: ReviewSelectedBoard
  /// Generated native callable for ReviewSelectedBoard.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn review_selected_board_5d4f2c7358<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_5d4f2c73583c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::TofuListData {
  /// source-name: SwapBoards
  /// Generated native callable for SwapBoards.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn swap_boards_6df91f37f3<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    board_index: i32,
    target_index: i32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6df91f37f347>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32, i32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, board_index, target_index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::TofuListData {
  /// source-name: SwapFolders
  /// Generated native callable for SwapFolders.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn swap_folders_d894592da1<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    folder_index: i32,
    target_index: i32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d894592da196>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32, i32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, folder_index, target_index) });
    }
  }
}