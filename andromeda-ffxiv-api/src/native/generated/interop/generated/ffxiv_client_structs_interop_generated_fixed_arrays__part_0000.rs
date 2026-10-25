// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray1`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray1 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray10`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray10 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray100`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray100 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray1000`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray1000 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray10000`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray10000 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:generic-instance:fa51d4f1ad224ec032136974143ceef10c377a6e69e27260f7595b42013b9b57: generic-layout-not-observed
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct FixedSizeArray10000__ffxivclientstructs_ffxiv_component_gui_atkevent;
pub struct FixedSizeArray10000__ffxivclientstructs_ffxiv_component_gui_atkeventView<'a> {
  bytes: &'a [u8]
}
impl<'a> FixedSizeArray10000__ffxivclientstructs_ffxiv_component_gui_atkeventView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field _element0 at source offset 0; provenance: FFXIVClientStructs.Interop.Generated.FixedArrays.g.cs
impl<'a> FixedSizeArray10000__ffxivclientstructs_ffxiv_component_gui_atkeventView<'a> {
  pub fn _element0(&self) -> Option<crate::native::component::gui::AtkEvent> {
    let bytes = self.bytes.get(0..0 + 48)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:generic-instance:976831f58fa9304a28b40c283613ad4101a85f1a79bd47cd059047cec0981242: generic-layout-not-observed
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct FixedSizeArray1000__ffxivclientstructs_ffxiv_client_ui_agent_agentxbmstagedetaillist_stagedetailentry;
pub struct FixedSizeArray1000__ffxivclientstructs_ffxiv_client_ui_agent_agentxbmstagedetaillist_stagedetailentryView<'a>
{
  bytes: &'a [u8]
}
impl<'a> FixedSizeArray1000__ffxivclientstructs_ffxiv_client_ui_agent_agentxbmstagedetaillist_stagedetailentryView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field _element0 at source offset 0; provenance: FFXIVClientStructs.Interop.Generated.FixedArrays.g.cs
impl<'a> FixedSizeArray1000__ffxivclientstructs_ffxiv_client_ui_agent_agentxbmstagedetaillist_stagedetailentryView<'a> {
  pub fn _element0(
    &self
  ) -> Option<crate::native::client::ui::agent::agent_xbm_stage_detail_list_members::StageDetailEntry> {
    let bytes = self.bytes.get(0..0 + 160)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray1002`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray1002 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray1002__interopgenerator_runtime_cstringpointer {
  #[doc = "source-name: _element0"]
  pub _element0: *const core::ffi::c_char,
  pub __tail: [u8; 8008]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray100__bool {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 99]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray100__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 99]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray100__ffxivclientstructs_ffxiv_client_system_string_utf8string {
  pub __storage: [u8; 10400]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray100__ffxivclientstructs_ffxiv_client_system_string_utf8string {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray100__ffxivclientstructs_ffxiv_client_ui_addongearsetlist_gearsetentry {
  pub __storage: [u8; 14400]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray100__ffxivclientstructs_ffxiv_client_ui_addongearsetlist_gearsetentry {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::addon_gear_set_list_members::GearsetEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::addon_gear_set_list_members::GearsetEntry) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray100__ffxivclientstructs_ffxiv_client_ui_agent_agentitemsearch_listingitem {
  pub __storage: [u8; 3200]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray100__ffxivclientstructs_ffxiv_client_ui_agent_agentitemsearch_listingitem {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::agent_item_search_members::ListingItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::agent::agent_item_search_members::ListingItem
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray100__ffxivclientstructs_ffxiv_client_ui_agent_minimapmarker {
  pub __storage: [u8; 6400]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray100__ffxivclientstructs_ffxiv_client_ui_agent_minimapmarker {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::MiniMapMarker {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::agent::MiniMapMarker) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray100__ffxivclientstructs_ffxiv_client_ui_arrays_letternumberarray_letterletternumberarray {
  #[doc = "source-name: _element0"]
  pub _element0: crate::native::client::ui::arrays::letter_number_array_members::LetterLetterNumberArray,
  pub __tail: [u8; 396]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray100__ffxivclientstructs_ffxiv_client_ui_info_marketboardlisting {
  pub __storage: [u8; 18400]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray100__ffxivclientstructs_ffxiv_client_ui_info_marketboardlisting {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::info::MarketBoardListing {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::info::MarketBoardListing) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray100__ffxivclientstructs_ffxiv_client_ui_misc_rapturegearsetmodule_gearsetentry {
  pub __storage: [u8; 45200]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray100__ffxivclientstructs_ffxiv_client_ui_misc_rapturegearsetmodule_gearsetentry {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::misc::rapture_gearset_module_members::GearsetEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::misc::rapture_gearset_module_members::GearsetEntry
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:generic-instance:1dc8b722d30c1463c29db04d212e85d58c626c6b77f2565d493fba04210eba4c: generic-layout-not-observed
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct FixedSizeArray100__ffxivclientstructs_ffxiv_client_ui_misc_rapturemacromodule_macro;
pub struct FixedSizeArray100__ffxivclientstructs_ffxiv_client_ui_misc_rapturemacromodule_macroView<'a> {
  bytes: &'a [u8]
}
impl<'a> FixedSizeArray100__ffxivclientstructs_ffxiv_client_ui_misc_rapturemacromodule_macroView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field _element0 at source offset 0; provenance: FFXIVClientStructs.Interop.Generated.FixedArrays.g.cs
impl<'a> FixedSizeArray100__ffxivclientstructs_ffxiv_client_ui_misc_rapturemacromodule_macroView<'a> {
  pub fn _element0(&self) -> Option<crate::native::client::ui::misc::rapture_macro_module_members::Macro> {
    let bytes = self.bytes.get(0..0 + 1672)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray100__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_character_battlechara
{
  pub __storage: [u8; 800]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray100__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_character_battlechara {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_character_battlechara {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_character_battlechara
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray100__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_object_reactioneventobject
{
  pub __storage: [u8; 800]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl
  FixedSizeArray100__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_object_reactioneventobject
{
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_object_reactioneventobject {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_object_reactioneventobject
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray100__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_string_utf8string
{
  pub __storage: [u8; 800]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray100__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_string_utf8string {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_string_utf8string {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_string_utf8string
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray100__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponentdragdrop
{
  pub __storage: [u8; 800]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray100__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponentdragdrop {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentdragdrop {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentdragdrop
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray100__int {
  #[doc = "source-name: _element0"]
  pub _element0: i32,
  pub __tail: [u8; 396]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray100__interopgenerator_runtime_cstringpointer {
  #[doc = "source-name: _element0"]
  pub _element0: *const core::ffi::c_char,
  pub __tail: [u8; 792]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray100__uint {
  #[doc = "source-name: _element0"]
  pub _element0: u32,
  pub __tail: [u8; 396]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray101`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray101 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray101__ffxivclientstructs_ffxiv_client_ui_navimapmarker {
  pub __storage: [u8; 4848]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray101__ffxivclientstructs_ffxiv_client_ui_navimapmarker {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::NaviMapMarker {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::NaviMapMarker) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray102`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray102 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray1024`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray1024 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray1024__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 1023]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray102__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 101]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray1037`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray1037 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray1037__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 1036]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray1056`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray1056 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray1056__int {
  #[doc = "source-name: _element0"]
  pub _element0: i32,
  pub __tail: [u8; 4220]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray109`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray109 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray109__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 108]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray109__ushort {
  #[doc = "source-name: _element0"]
  pub _element0: u16,
  pub __tail: [u8; 216]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__addoncastbarenemy_castbarinfostruct {
  pub __storage: [u8; 240]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__addoncastbarenemy_castbarinfostruct {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::legacy::addon_cast_bar_enemy_members::CastBarInfoStruct {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::legacy::addon_cast_bar_enemy_members::CastBarInfoStruct
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__addoncastbarenemy_castbarnodestruct {
  pub __storage: [u8; 320]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__addoncastbarenemy_castbarnodestruct {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::legacy::addon_cast_bar_enemy_members::CastBarNodeStruct {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::legacy::addon_cast_bar_enemy_members::CastBarNodeStruct
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:generic-instance:e904291758c286ec9cd026e268620e4e0d340eae6ad543e0fea5c0971e1050c7: by-value-address-copy-type:T:AddonCastBarEnemy.CastBarPositionStruct
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct FixedSizeArray10__addoncastbarenemy_castbarpositionstruct;
pub struct FixedSizeArray10__addoncastbarenemy_castbarpositionstructView<'a> {
  bytes: &'a [u8]
}
impl<'a> FixedSizeArray10__addoncastbarenemy_castbarpositionstructView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field _element0 at source offset 0; provenance: FFXIVClientStructs.Interop.Generated.FixedArrays.g.cs
impl<'a> FixedSizeArray10__addoncastbarenemy_castbarpositionstructView<'a> {
  pub fn _element0(
    &self
  ) -> Option<crate::native::client::legacy::addon_cast_bar_enemy_members::CastBarPositionStructBytes> {
    let bytes = self.bytes.get(0..0 + 20)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__bool {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 9]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 9]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_application_network_workdefinitions_trackingwork {
  #[doc = "source-name: _element0"]
  pub _element0: crate::native::application::network::work_definitions::TrackingWork,
  pub __tail: [u8; 144]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_game_character_equipmentmodelid {
  pub __storage: [u8; 80]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__ffxivclientstructs_ffxiv_client_game_character_equipmentmodelid {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::character::EquipmentModelId {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::character::EquipmentModelId) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_game_character_legacyequipmentmodelid {
  pub __storage: [u8; 40]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__ffxivclientstructs_ffxiv_client_game_character_legacyequipmentmodelid {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::character::LegacyEquipmentModelId {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::character::LegacyEquipmentModelId) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_game_event_shopeventhandler_buybackitem {
  pub __storage: [u8; 1840]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__ffxivclientstructs_ffxiv_client_game_event_shopeventhandler_buybackitem {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::event::shop_event_handler_members::BuybackItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::game::event::shop_event_handler_members::BuybackItem
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_game_instancecontent_instancecontentcrucibleoftheunbroken_inventoryslot
{
  pub __storage: [u8; 120]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__ffxivclientstructs_ffxiv_client_game_instancecontent_instancecontentcrucibleoftheunbroken_inventoryslot {
    #[doc = "source-name: _element0"]
    pub const _ELEMENT0_OFFSET: usize = 0;
    #[doc = "source-name: _element0"]
    pub unsafe fn _element0(&self) -> crate::native::client::game::instance_content::instance_content_crucible_of_the_unbroken_members::InventorySlot { core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast()) }
    #[doc = "source-name: _element0"]
    pub unsafe fn set__element0(&mut self, value: crate::native::client::game::instance_content::instance_content_crucible_of_the_unbroken_members::InventorySlot) { core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value); }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_game_instancecontent_instancecontentoceanfishing_allresultstruct
{
  pub __storage: [u8; 400]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl
  FixedSizeArray10__ffxivclientstructs_ffxiv_client_game_instancecontent_instancecontentoceanfishing_allresultstruct
{
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::client::game::instance_content::instance_content_ocean_fishing_members::AllResultStruct {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::game::instance_content::instance_content_ocean_fishing_members::AllResultStruct
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_game_rankdata {
  #[doc = "source-name: _element0"]
  pub _element0: crate::native::client::game::RankData,
  pub __tail: [u8; 36]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_game_retainermanager_retainer {
  pub __storage: [u8; 720]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__ffxivclientstructs_ffxiv_client_game_retainermanager_retainer {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::retainer_manager_members::Retainer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::retainer_manager_members::Retainer) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_system_string_utf8string {
  pub __storage: [u8; 1040]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__ffxivclientstructs_ffxiv_client_system_string_utf8string {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_addoncastbarenemy_castbarinfostruct {
  pub __storage: [u8; 240]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_addoncastbarenemy_castbarinfostruct {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::addon_cast_bar_enemy_members::CastBarInfoStruct {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::addon_cast_bar_enemy_members::CastBarInfoStruct
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_addoncastbarenemy_castbarnodestruct {
  pub __storage: [u8; 320]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_addoncastbarenemy_castbarnodestruct {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::addon_cast_bar_enemy_members::CastBarNodeStruct {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::addon_cast_bar_enemy_members::CastBarNodeStruct
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:generic-instance:58513a62df0180b15a854bd76721bc9d22305f7341eb7e819063bbe627f51004: by-value-address-copy-type:T:FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.CastBarPositionStruct
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_addoncastbarenemy_castbarpositionstruct;
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_addoncastbarenemy_castbarpositionstructView<'a> {
  bytes: &'a [u8]
}
impl<'a> FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_addoncastbarenemy_castbarpositionstructView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field _element0 at source offset 0; provenance: FFXIVClientStructs.Interop.Generated.FixedArrays.g.cs
impl<'a> FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_addoncastbarenemy_castbarpositionstructView<'a> {
  pub fn _element0(
    &self
  ) -> Option<crate::native::client::ui::addon_cast_bar_enemy_members::CastBarPositionStructBytes> {
    let bytes = self.bytes.get(0..0 + 20)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_addonitemdonationinfo {
  pub __storage: [u8; 480]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_addonitemdonationinfo {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::AddonItemDonationInfo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::AddonItemDonationInfo) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_addonminitalk_talkbubbleentry {
  pub __storage: [u8; 560]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_addonminitalk_talkbubbleentry {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::addon_mini_talk_members::TalkBubbleEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::addon_mini_talk_members::TalkBubbleEntry) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_agent_agentfishingnote_fishslot {
  pub __storage: [u8; 120]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_agent_agentfishingnote_fishslot {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::agent_fishing_note_members::FishSlot {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::agent::agent_fishing_note_members::FishSlot
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_agent_agentikdfishinglog_logentry {
  pub __storage: [u8; 160]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_agent_agentikdfishinglog_logentry {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::agent_ikd_fishing_log_members::LogEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::agent::agent_ikd_fishing_log_members::LogEntry
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_agent_agentikdresult_resultentry {
  pub __storage: [u8; 1200]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_agent_agentikdresult_resultentry {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::agent_ikd_result_members::ResultEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::agent::agent_ikd_result_members::ResultEntry
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_agent_agentretainerlist_retainer {
  pub __storage: [u8; 1120]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_agent_agentretainerlist_retainer {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::agent_retainer_list_members::Retainer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::agent::agent_retainer_list_members::Retainer
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_agent_balloonslot {
  pub __storage: [u8; 80]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_agent_balloonslot {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::BalloonSlot {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::agent::BalloonSlot) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_agent_explorationresultdataitemreturn {
  pub __storage: [u8; 1760]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_agent_explorationresultdataitemreturn {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::ExplorationResultDataItemReturn {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::agent::ExplorationResultDataItemReturn) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_agent_hudpartymember {
  pub __storage: [u8; 400]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_agent_hudpartymember {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::HudPartyMember {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::agent::HudPartyMember) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_agent_hudpartymemberenmity {
  pub __storage: [u8; 120]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_agent_hudpartymemberenmity {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::HudPartyMemberEnmity {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::agent::HudPartyMemberEnmity) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_agent_reconstructionboxitemdonation {
  #[doc = "source-name: _element0"]
  pub _element0: crate::native::client::ui::agent::ReconstructionBoxItemDonation,
  pub __tail: [u8; 216]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_arrays_castbarenemynumberarray_castbararraydata {
  pub __storage: [u8; 160]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_arrays_castbarenemynumberarray_castbararraydata {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::client::ui::arrays::cast_bar_enemy_number_array_members::CastBarArrayData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::arrays::cast_bar_enemy_number_array_members::CastBarArrayData
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_arrays_letternumberarray_letterletternumberarray {
  #[doc = "source-name: _element0"]
  pub _element0: crate::native::client::ui::arrays::letter_number_array_members::LetterLetterNumberArray,
  pub __tail: [u8; 36]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_arrays_todolistnumberarray_barcolor {
  pub __storage: [u8; 40]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_arrays_todolistnumberarray_barcolor {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::arrays::to_do_list_number_array_members::BarColor {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::arrays::to_do_list_number_array_members::BarColor
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_arrays_todolistnumberarray_objectivetype {
  pub __storage: [u8; 40]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_arrays_todolistnumberarray_objectivetype {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::arrays::to_do_list_number_array_members::ObjectiveType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::arrays::to_do_list_number_array_members::ObjectiveType
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_arrays_tradenumberarray_tradeitem {
  pub __storage: [u8; 240]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_arrays_tradenumberarray_tradeitem {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::arrays::trade_number_array_members::TradeItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::arrays::trade_number_array_members::TradeItem
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_info_playerretainerinfo {
  pub __storage: [u8; 1200]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_info_playerretainerinfo {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::info::PlayerRetainerInfo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::info::PlayerRetainerInfo) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_misc_aoznotemodule_aozhotbar {
  #[doc = "source-name: _element0"]
  pub _element0: crate::native::client::ui::misc::aoz_note_module_members::AozHotBar,
  pub __tail: [u8; 108]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_misc_aoznotemodule_aozhotbarmacroflag {
  #[doc = "source-name: _element0"]
  pub _element0: crate::native::client::ui::misc::aoz_note_module_members::AozHotBarMacroFlag,
  pub __tail: [u8; 108]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_misc_goldsaucermodule_tripletriaddeck {
  #[doc = "source-name: _element0"]
  pub _element0: crate::native::client::ui::misc::gold_saucer_module_members::TripleTriadDeck,
  pub __tail: [u8; 522]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_misc_mjicraftworkspresetmodule_mjicraftworkspreset {
  #[doc = "source-name: _element0"]
  pub _element0: crate::native::client::ui::misc::mji_craftworks_preset_module_members::MJICraftworksPreset,
  pub __tail: [u8; 216]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_misc_mycitemmodule_mycitemset {
  #[doc = "source-name: _element0"]
  pub _element0: crate::native::client::ui::misc::myc_item_module_members::MycItemSet,
  pub __tail: [u8; 2358]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_misc_recipefavoritemodule_recipeentry {
  pub __storage: [u8; 40]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_misc_recipefavoritemodule_recipeentry {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::misc::recipe_favorite_module_members::RecipeEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::misc::recipe_favorite_module_members::RecipeEntry
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_misc_retainercommentmodule_retainercomment {
  pub __storage: [u8; 1360]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_misc_retainercommentmodule_retainercomment {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::misc::retainer_comment_module_members::RetainerComment {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::misc::retainer_comment_module_members::RetainerComment
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_misc_termfiltermodule_termfilterentry {
  #[doc = "source-name: _element0"]
  pub _element0: crate::native::client::ui::misc::term_filter_module_members::TermFilterEntry,
  pub __tail: [u8; 288]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_misc_tofuboardoverview {
  pub __storage: [u8; 1360]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_misc_tofuboardoverview {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::misc::TofuBoardOverview {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::misc::TofuBoardOverview) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_misc_tofupackedboardshare {
  pub __storage: [u8; 11040]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_misc_tofupackedboardshare {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::misc::TofuPackedBoardShare {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::misc::TofuPackedBoardShare) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_raptureatkmodule_itemcache {
  pub __storage: [u8; 1360]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__ffxivclientstructs_ffxiv_client_ui_raptureatkmodule_itemcache {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::rapture_atk_module_members::ItemCache {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::rapture_atk_module_members::ItemCache) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_texture
{
  pub __storage: [u8; 80]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_texture {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_file_fileinterface
{
  pub __storage: [u8; 80]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_file_fileinterface {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_file_fileinterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_file_fileinterface
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_resource_handle_materialresourcehandle
{
  pub __storage: [u8; 80]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_resource_handle_materialresourcehandle {
    #[doc = "source-name: _element0"]
    pub const _ELEMENT0_OFFSET: usize = 0;
    #[doc = "source-name: _element0"]
    pub unsafe fn _element0(&self) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_materialresourcehandle { core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast()) }
    #[doc = "source-name: _element0"]
    pub unsafe fn set__element0(&mut self, value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_materialresourcehandle) { core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value); }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_resource_handle_textureresourcehandle
{
  pub __storage: [u8; 80]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_resource_handle_textureresourcehandle {
    #[doc = "source-name: _element0"]
    pub const _ELEMENT0_OFFSET: usize = 0;
    #[doc = "source-name: _element0"]
    pub unsafe fn _element0(&self) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_textureresourcehandle { core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast()) }
    #[doc = "source-name: _element0"]
    pub unsafe fn set__element0(&mut self, value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_textureresourcehandle) { core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value); }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_hudpartymemberenmity
{
  pub __storage: [u8; 80]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl
  FixedSizeArray10__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_hudpartymemberenmity
{
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_ui_agent_hudpartymemberenmity {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_ui_agent_hudpartymemberenmity
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_misc_helperinterface
{
  pub __storage: [u8; 80]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_misc_helperinterface {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_ui_misc_helperinterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_ui_misc_helperinterface
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_common_component_excel_excelsheetwaiter
{
  pub __storage: [u8; 80]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl
  FixedSizeArray10__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_common_component_excel_excelsheetwaiter
{
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_common_component_excel_excelsheetwaiter {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_common_component_excel_excelsheetwaiter
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponenticontext
{
  pub __storage: [u8; 80]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponenticontext {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponenticontext {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponenticontext
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponentradiobutton
{
  pub __storage: [u8; 80]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl
  FixedSizeArray10__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponentradiobutton
{
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentradiobutton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentradiobutton
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray10__ffxivclientstructs_std_stdvector_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_resource_hand_9e2b700b
{
  pub __storage: [u8; 240]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray10__ffxivclientstructs_std_stdvector_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_resource_hand_9e2b700b {
    #[doc = "source-name: _element0"]
    pub const _ELEMENT0_OFFSET: usize = 0;
    #[doc = "source-name: _element0"]
    pub unsafe fn _element0(&self) -> crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_resource_handle_partialanimationpackresourceha_653fd9a9 { core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast()) }
    #[doc = "source-name: _element0"]
    pub unsafe fn set__element0(&mut self, value: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_resource_handle_partialanimationpackresourceha_653fd9a9) { core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value); }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray10__float {
  #[doc = "source-name: _element0"]
  pub _element0: f32,
  pub __tail: [u8; 36]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray10__int {
  #[doc = "source-name: _element0"]
  pub _element0: i32,
  pub __tail: [u8; 36]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray10__interopgenerator_runtime_cstringpointer {
  #[doc = "source-name: _element0"]
  pub _element0: *const core::ffi::c_char,
  pub __tail: [u8; 72]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray10__short {
  #[doc = "source-name: _element0"]
  pub _element0: i16,
  pub __tail: [u8; 18]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray10__uint {
  #[doc = "source-name: _element0"]
  pub _element0: u32,
  pub __tail: [u8; 36]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray10__ushort {
  #[doc = "source-name: _element0"]
  pub _element0: u16,
  pub __tail: [u8; 18]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray11`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray11 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray110`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray110 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray1103`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray1103 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray1103__ffxivclientstructs_ffxiv_client_ui_misc_addonconfigentry {
  pub __storage: [u8; 39708]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray1103__ffxivclientstructs_ffxiv_client_ui_misc_addonconfigentry {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::misc::AddonConfigEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::misc::AddonConfigEntry) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray110__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 109]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray110__ffxivclientstructs_ffxiv_client_ui_misc_bannermoduleentry {
  pub __storage: [u8; 15840]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray110__ffxivclientstructs_ffxiv_client_ui_misc_bannermoduleentry {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::misc::BannerModuleEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::misc::BannerModuleEntry) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray111`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray111 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray111__interopgenerator_runtime_cstringpointer {
  #[doc = "source-name: _element0"]
  pub _element0: *const core::ffi::c_char,
  pub __tail: [u8; 880]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray112`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray112 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray112__bool {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 111]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray112__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 111]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray115`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray115 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray115__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_resource_handle_resourcehandle
{
  pub __storage: [u8; 920]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray115__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_resource_handle_resourcehandle {
    #[doc = "source-name: _element0"]
    pub const _ELEMENT0_OFFSET: usize = 0;
    #[doc = "source-name: _element0"]
    pub unsafe fn _element0(&self) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_resourcehandle { core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast()) }
    #[doc = "source-name: _element0"]
    pub unsafe fn set__element0(&mut self, value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_resourcehandle) { core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value); }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray11__bool {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 10]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray11__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 10]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray11__ffxivclientstructs_ffxiv_client_game_wks_wksmanager_wksjobstate {
  pub __storage: [u8; 3608]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray11__ffxivclientstructs_ffxiv_client_game_wks_wksmanager_wksjobstate {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::wks::wks_manager_members::WKSJobState {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::wks::wks_manager_members::WKSJobState) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray11__ffxivclientstructs_ffxiv_client_system_string_utf8string {
  pub __storage: [u8; 1144]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray11__ffxivclientstructs_ffxiv_client_system_string_utf8string {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray11__ffxivclientstructs_ffxiv_client_ui_agent_agentbannereditorstate_characarddesigncategoryentry
{
  pub __storage: [u8; 176]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray11__ffxivclientstructs_ffxiv_client_ui_agent_agentbannereditorstate_characarddesigncategoryentry {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::client::ui::agent::agent_banner_editor_state_members::CharaCardDesignCategoryEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::agent::agent_banner_editor_state_members::CharaCardDesignCategoryEntry
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray11__ffxivclientstructs_ffxiv_client_ui_agent_agentfashion_itemdata {
  pub __storage: [u8; 308]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray11__ffxivclientstructs_ffxiv_client_ui_agent_agentfashion_itemdata {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::agent_fashion_members::ItemData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::agent::agent_fashion_members::ItemData) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray11__ffxivclientstructs_ffxiv_client_ui_agent_contentsrouletterole {
  #[doc = "source-name: _element0"]
  pub _element0: crate::native::client::ui::agent::ContentsRouletteRole,
  pub __tail: [u8; 10]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray11__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_agentbannereditorstate_characarddesigncatego_3c4d3c7e
{
  pub __storage: [u8; 88]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray11__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_agentbannereditorstate_characarddesigncatego_3c4d3c7e {
    #[doc = "source-name: _element0"]
    pub const _ELEMENT0_OFFSET: usize = 0;
    #[doc = "source-name: _element0"]
    pub unsafe fn _element0(&self) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_ui_agent_agentbannereditorstate_characarddesigncategoryentry { core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast()) }
    #[doc = "source-name: _element0"]
    pub unsafe fn set__element0(&mut self, value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_ui_agent_agentbannereditorstate_characarddesigncategoryentry) { core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value); }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray11__int {
  #[doc = "source-name: _element0"]
  pub _element0: i32,
  pub __tail: [u8; 40]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray11__uint {
  #[doc = "source-name: _element0"]
  pub _element0: u32,
  pub __tail: [u8; 40]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray11__ushort {
  #[doc = "source-name: _element0"]
  pub _element0: u16,
  pub __tail: [u8; 20]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray12`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray12 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray120`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray120 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray120__ffxivclientstructs_ffxiv_client_game_object_standobjectmanager_characterentry {
  pub __storage: [u8; 1920]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray120__ffxivclientstructs_ffxiv_client_game_object_standobjectmanager_characterentry {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::object::stand_object_manager_members::CharacterEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::game::object::stand_object_manager_members::CharacterEntry
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray124`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray124 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray124__ffxivclientstructs_ffxiv_client_ui_arrays_inventorynumberarray_inventorykeyitemnumberarray
{
  pub __storage: [u8; 1488]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray124__ffxivclientstructs_ffxiv_client_ui_arrays_inventorynumberarray_inventorykeyitemnumberarray {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::client::ui::arrays::inventory_number_array_members::InventoryKeyItemNumberArray {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::arrays::inventory_number_array_members::InventoryKeyItemNumberArray
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray125`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray125 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray125__uint {
  #[doc = "source-name: _element0"]
  pub _element0: u32,
  pub __tail: [u8; 496]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray128`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray128 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray128__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 127]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray128__ffxivclientstructs_ffxiv_client_game_instancecontent_contentdirector_mapeffectitem {
  pub __storage: [u8; 1536]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray128__ffxivclientstructs_ffxiv_client_game_instancecontent_contentdirector_mapeffectitem {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::client::game::instance_content::content_director_members::MapEffectItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::game::instance_content::content_director_members::MapEffectItem
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray128__ffxivclientstructs_ffxiv_client_game_inventorymanager_inventoryoperation {
  pub __storage: [u8; 7680]
}
