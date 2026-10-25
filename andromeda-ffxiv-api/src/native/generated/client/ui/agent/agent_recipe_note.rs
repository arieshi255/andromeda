// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentRecipeNote {
  pub __storage: [u8; 1392]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRecipeNote {
  #[doc = "source-name: ActiveCraftRecipeId"]
  pub const ACTIVE_CRAFT_RECIPE_ID_OFFSET: usize = 980;
  #[doc = "source-name: ActiveCraftRecipeId"]
  pub unsafe fn active_craft_recipe_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTIVE_CRAFT_RECIPE_ID_OFFSET).cast())
  }
  #[doc = "source-name: ActiveCraftRecipeId"]
  pub unsafe fn set_active_craft_recipe_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ACTIVE_CRAFT_RECIPE_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRecipeNote {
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
impl AgentRecipeNote {
  #[doc = "source-name: ContextMenuResultItemId"]
  pub const CONTEXT_MENU_RESULT_ITEM_ID_OFFSET: usize = 920;
  #[doc = "source-name: ContextMenuResultItemId"]
  pub unsafe fn context_menu_result_item_id(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONTEXT_MENU_RESULT_ITEM_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ContextMenuResultItemId"]
  pub unsafe fn set_context_menu_result_item_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONTEXT_MENU_RESULT_ITEM_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRecipeNote {
  #[doc = "source-name: RecipeSearch"]
  pub const RECIPE_SEARCH_OFFSET: usize = 1032;
  #[doc = "source-name: RecipeSearch"]
  pub unsafe fn recipe_search(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RECIPE_SEARCH_OFFSET).cast())
  }
  #[doc = "source-name: RecipeSearch"]
  pub unsafe fn set_recipe_search(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RECIPE_SEARCH_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRecipeNote {
  #[doc = "source-name: RecipeSearchHistory"]
  pub const RECIPE_SEARCH_HISTORY_OFFSET: usize = 1184;
  #[doc = "source-name: RecipeSearchHistory"]
  pub unsafe fn recipe_search_history(
    &self
  ) -> crate::native::std::StdDeque__ffxivclientstructs_ffxiv_client_system_string_utf8string {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RECIPE_SEARCH_HISTORY_OFFSET).cast())
  }
  #[doc = "source-name: RecipeSearchHistory"]
  pub unsafe fn set_recipe_search_history(
    &mut self,
    value: crate::native::std::StdDeque__ffxivclientstructs_ffxiv_client_system_string_utf8string
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RECIPE_SEARCH_HISTORY_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRecipeNote {
  #[doc = "source-name: RecipeSearchHistorySelected"]
  pub const RECIPE_SEARCH_HISTORY_SELECTED_OFFSET: usize = 1176;
  #[doc = "source-name: RecipeSearchHistorySelected"]
  pub unsafe fn recipe_search_history_selected(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::RECIPE_SEARCH_HISTORY_SELECTED_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: RecipeSearchHistorySelected"]
  pub unsafe fn set_recipe_search_history_selected(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RECIPE_SEARCH_HISTORY_SELECTED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRecipeNote {
  #[doc = "source-name: RecipeSearchOpen"]
  pub const RECIPE_SEARCH_OPEN_OFFSET: usize = 1004;
  #[doc = "source-name: RecipeSearchOpen"]
  pub unsafe fn recipe_search_open(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RECIPE_SEARCH_OPEN_OFFSET).cast())
  }
  #[doc = "source-name: RecipeSearchOpen"]
  pub unsafe fn set_recipe_search_open(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RECIPE_SEARCH_OPEN_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRecipeNote {
  #[doc = "source-name: RecipeSearchProcessing"]
  pub const RECIPE_SEARCH_PROCESSING_OFFSET: usize = 1030;
  #[doc = "source-name: RecipeSearchProcessing"]
  pub unsafe fn recipe_search_processing(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::RECIPE_SEARCH_PROCESSING_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: RecipeSearchProcessing"]
  pub unsafe fn set_recipe_search_processing(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RECIPE_SEARCH_PROCESSING_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRecipeNote {
  #[doc = "source-name: SearchContext"]
  pub const SEARCH_CONTEXT_OFFSET: usize = 1144;
  #[doc = "source-name: SearchContext"]
  pub unsafe fn search_context(&self) -> *mut crate::native::client::ui::agent::RecipeSearchContext {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SEARCH_CONTEXT_OFFSET).cast())
  }
  #[doc = "source-name: SearchContext"]
  pub unsafe fn set_search_context(&mut self, value: *mut crate::native::client::ui::agent::RecipeSearchContext) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SEARCH_CONTEXT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRecipeNote {
  #[doc = "source-name: SearchResults"]
  pub const SEARCH_RESULTS_OFFSET: usize = 1152;
  #[doc = "source-name: SearchResults"]
  pub unsafe fn search_results(&self) -> crate::native::std::StdVector__uint {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SEARCH_RESULTS_OFFSET).cast())
  }
  #[doc = "source-name: SearchResults"]
  pub unsafe fn set_search_results(&mut self, value: crate::native::std::StdVector__uint) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SEARCH_RESULTS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRecipeNote {
  #[doc = "source-name: SelectedCraftType"]
  pub const SELECTED_CRAFT_TYPE_OFFSET: usize = 944;
  #[doc = "source-name: SelectedCraftType"]
  pub unsafe fn selected_craft_type(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_CRAFT_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: SelectedCraftType"]
  pub unsafe fn set_selected_craft_type(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_CRAFT_TYPE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRecipeNote {
  #[doc = "source-name: SelectedRecipeCategory"]
  pub const SELECTED_RECIPE_CATEGORY_OFFSET: usize = 952;
  #[doc = "source-name: SelectedRecipeCategory"]
  pub unsafe fn selected_recipe_category(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SELECTED_RECIPE_CATEGORY_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SelectedRecipeCategory"]
  pub unsafe fn set_selected_recipe_category(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECTED_RECIPE_CATEGORY_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRecipeNote {
  #[doc = "source-name: SelectedRecipeCategoryPage"]
  pub const SELECTED_RECIPE_CATEGORY_PAGE_OFFSET: usize = 948;
  #[doc = "source-name: SelectedRecipeCategoryPage"]
  pub unsafe fn selected_recipe_category_page(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SELECTED_RECIPE_CATEGORY_PAGE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SelectedRecipeCategoryPage"]
  pub unsafe fn set_selected_recipe_category_page(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECTED_RECIPE_CATEGORY_PAGE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRecipeNote {
  #[doc = "source-name: SelectedRecipeIndex"]
  pub const SELECTED_RECIPE_INDEX_OFFSET: usize = 956;
  #[doc = "source-name: SelectedRecipeIndex"]
  pub unsafe fn selected_recipe_index(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_RECIPE_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: SelectedRecipeIndex"]
  pub unsafe fn set_selected_recipe_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECTED_RECIPE_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRecipeNote {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_recipe_note_members::AgentRecipeNoteVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_recipe_note_members::AgentRecipeNoteVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRecipeNote {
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
impl AgentRecipeNote {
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
impl AgentRecipeNote {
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
impl AgentRecipeNote {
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
impl AgentRecipeNote {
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
pub struct RecipeSearchContext {
  #[doc = "source-name: VirtualTable"]
  pub virtual_table:
    *mut crate::native::client::ui::agent::recipe_search_context_members::RecipeSearchContextVirtualTable,
  pub __pad_0: [u8; 216],
  #[doc = "source-name: IsExact"]
  pub is_exact: u8,
  #[doc = "source-name: IsComplete"]
  pub is_complete: u8,
  #[doc = "source-name: CanIterate"]
  pub can_iterate: u8,
  pub __pad_1: [u8; 1],
  #[doc = "source-name: RowEndIdx"]
  pub row_end_idx: u32,
  #[doc = "source-name: RowStartIdx"]
  pub row_start_idx: u32,
  pub __pad_2: [u8; 4],
  #[doc = "source-name: CtxData"]
  pub ctx_data: crate::native::client::ui::agent::RecipeSearchContextData,
  #[doc = "source-name: CtxData2"]
  pub ctx_data2: crate::native::client::ui::agent::RecipeSearchContextData,
  pub __pad_3: [u8; 40],
  #[doc = "source-name: VectorPtr"]
  pub vector_ptr: *mut crate::native::std::StdVector__uint
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RecipeSearchContextData {
  pub __pad_0: [u8; 48],
  #[doc = "source-name: Results"]
  pub results: crate::native::std::StdDeque__ffxivclientstructs_std_stdpair_ulong_ulong,
  pub __tail: [u8; 72]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentRecipeNote {
  /// source-name: IsNoteBookDivisionUnlocked
  /// Generated native callable for IsNoteBookDivisionUnlocked.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_note_book_division_unlocked_31aec965b6<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    note_book_division_id: u32,
    craft_type: i32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_31aec965b603>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, i32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, note_book_division_id, craft_type) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentRecipeNote {
  /// source-name: OpenRecipeByRecipeIdInternal
  /// Generated native callable for OpenRecipeByRecipeIdInternal.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn open_recipe_by_recipe_id_internal_546dcf6084<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    internal_recipe_id: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_546dcf6084ae>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, internal_recipe_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentRecipeNote {
  /// source-name: SearchRecipe
  /// Generated native callable for SearchRecipe.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn search_recipe_c461092ff5<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    text: *mut crate::native::client::system::string::Utf8String,
    a3: u8,
    push_history: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c461092ff59c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::system::string::Utf8String,
        u8,
        u8
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, text, a3, push_history) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentRecipeNote {
  /// source-name: SearchRecipeByItemId
  /// Generated native callable for SearchRecipeByItemId.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn search_recipe_by_item_id_ae317ac8c1<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    item_id: u32,
    opener_addon_id: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ae317ac8c167>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, item_id, opener_addon_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::RecipeSearchContext {
  /// source-name: Dtor
  /// Generated native callable for Dtor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn dtor_d60310225d<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    free_flags: u8
  ) -> Result<*mut crate::native::client::ui::agent::RecipeSearchContext, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d60310225dfe>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u8
      )
        -> *mut crate::native::client::ui::agent::RecipeSearchContext =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, free_flags) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::RecipeSearchContext {
  /// source-name: GetIsComplete
  /// Generated native callable for GetIsComplete.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_is_complete_07c96d8cd7<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_07c96d8cd7a3>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::RecipeSearchContext {
  /// source-name: Iterate
  /// Generated native callable for Iterate.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn iterate_1e835d7a78<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_1e835d7a78b6>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}