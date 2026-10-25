// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray128__ffxivclientstructs_ffxiv_client_game_inventorymanager_inventoryoperation {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::inventory_manager_members::InventoryOperation {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::game::inventory_manager_members::InventoryOperation
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray128__ffxivclientstructs_ffxiv_client_system_framework_environmentmanager_modeupdateop {
  pub __storage: [u8; 1536]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray128__ffxivclientstructs_ffxiv_client_system_framework_environmentmanager_modeupdateop {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::client::system::framework::environment_manager_members::ModeUpdateOp {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::system::framework::environment_manager_members::ModeUpdateOp
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray128__ffxivclientstructs_ffxiv_client_system_framework_jobqueue_jobqueuelistdata {
  pub __storage: [u8; 19456]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray128__ffxivclientstructs_ffxiv_client_system_framework_jobqueue_jobqueuelistdata {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::system::framework::job_queue_members::JobQueueListData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::system::framework::job_queue_members::JobQueueListData
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray128__int {
  #[doc = "source-name: _element0"]
  pub _element0: i32,
  pub __tail: [u8; 508]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray128__ushort {
  #[doc = "source-name: _element0"]
  pub _element0: u16,
  pub __tail: [u8; 254]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray12__bool {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 11]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray12__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 11]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray12__ffxivclientstructs_ffxiv_application_network_workdefinitions_dailyquestwork {
  pub __storage: [u8; 192]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray12__ffxivclientstructs_ffxiv_application_network_workdefinitions_dailyquestwork {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::application::network::work_definitions::DailyQuestWork {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::application::network::work_definitions::DailyQuestWork) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray12__ffxivclientstructs_ffxiv_client_game_monsternoterankinfo {
  pub __storage: [u8; 768]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray12__ffxivclientstructs_ffxiv_client_game_monsternoterankinfo {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::MonsterNoteRankInfo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::MonsterNoteRankInfo) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray12__ffxivclientstructs_ffxiv_client_system_string_utf8string {
  pub __storage: [u8; 1248]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray12__ffxivclientstructs_ffxiv_client_system_string_utf8string {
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
pub struct FixedSizeArray12__ffxivclientstructs_ffxiv_client_ui_addonglassselect_glassesentry {
  pub __storage: [u8; 2592]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray12__ffxivclientstructs_ffxiv_client_ui_addonglassselect_glassesentry {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::addon_glass_select_members::GlassesEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::addon_glass_select_members::GlassesEntry) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray12__ffxivclientstructs_ffxiv_client_ui_agent_agentmirageprismmirageplatedata_dispellitem {
  pub __storage: [u8; 144]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray12__ffxivclientstructs_ffxiv_client_ui_agent_agentmirageprismmirageplatedata_dispellitem {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::client::ui::agent::agent_mirage_prism_mirage_plate_data_members::DispellItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::agent::agent_mirage_prism_mirage_plate_data_members::DispellItem
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray12__ffxivclientstructs_ffxiv_client_ui_agent_agentmirageprismmirageplatedata_mirageplateitem {
  pub __storage: [u8; 720]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray12__ffxivclientstructs_ffxiv_client_ui_agent_agentmirageprismmirageplatedata_mirageplateitem {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::client::ui::agent::agent_mirage_prism_mirage_plate_data_members::MiragePlateItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::agent::agent_mirage_prism_mirage_plate_data_members::MiragePlateItem
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray12__ffxivclientstructs_ffxiv_client_ui_agent_mapmarkerbase {
  pub __storage: [u8; 672]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray12__ffxivclientstructs_ffxiv_client_ui_agent_mapmarkerbase {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::MapMarkerBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::agent::MapMarkerBase) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray12__ffxivclientstructs_ffxiv_client_ui_agent_tempmapmarker {
  pub __storage: [u8; 3360]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray12__ffxivclientstructs_ffxiv_client_ui_agent_tempmapmarker {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::TempMapMarker {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::agent::TempMapMarker) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray12__ffxivclientstructs_ffxiv_client_ui_arrays_common_actionbarslotnumberarray {
  pub __storage: [u8; 816]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray12__ffxivclientstructs_ffxiv_client_ui_arrays_common_actionbarslotnumberarray {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::arrays::common::ActionBarSlotNumberArray {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::arrays::common::ActionBarSlotNumberArray) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray12__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_misc_itemordermodulesorter
{
  pub __storage: [u8; 96]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl
  FixedSizeArray12__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_misc_itemordermodulesorter
{
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_ui_misc_itemordermodulesorter {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_ui_misc_itemordermodulesorter
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray12__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponentdragdrop
{
  pub __storage: [u8; 96]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray12__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponentdragdrop {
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
pub struct FixedSizeArray12__float {
  #[doc = "source-name: _element0"]
  pub _element0: f32,
  pub __tail: [u8; 44]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray12__int {
  #[doc = "source-name: _element0"]
  pub _element0: i32,
  pub __tail: [u8; 44]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray12__uint {
  #[doc = "source-name: _element0"]
  pub _element0: u32,
  pub __tail: [u8; 44]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray12__ushort {
  #[doc = "source-name: _element0"]
  pub _element0: u16,
  pub __tail: [u8; 22]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray13`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray13 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray130`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray130 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray130__ffxivclientstructs_ffxiv_client_ui_arrays_letternumberarray_letterletternumberarray {
  #[doc = "source-name: _element0"]
  pub _element0: crate::native::client::ui::arrays::letter_number_array_members::LetterLetterNumberArray,
  pub __tail: [u8; 516]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray130__ffxivclientstructs_ffxiv_client_ui_info_infoproxyletter_letter {
  pub __storage: [u8; 30160]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray130__ffxivclientstructs_ffxiv_client_ui_info_infoproxyletter_letter {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::info::info_proxy_letter_members::Letter {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::info::info_proxy_letter_members::Letter) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray130__interopgenerator_runtime_cstringpointer {
  #[doc = "source-name: _element0"]
  pub _element0: *const core::ffi::c_char,
  pub __tail: [u8; 1032]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray132`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray132 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray132__ffxivclientstructs_ffxiv_client_ui_agent_mapmarkerinfo {
  pub __storage: [u8; 9504]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray132__ffxivclientstructs_ffxiv_client_ui_agent_mapmarkerinfo {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::MapMarkerInfo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::agent::MapMarkerInfo) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray133`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray133 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray133__int {
  #[doc = "source-name: _element0"]
  pub _element0: i32,
  pub __tail: [u8; 528]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray1351`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray1351 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray1351__int {
  #[doc = "source-name: _element0"]
  pub _element0: i32,
  pub __tail: [u8; 5400]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray13__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 12]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray13__ffxivclientstructs_ffxiv_client_graphics_allocatorlowlevel {
  pub __storage: [u8; 312]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray13__ffxivclientstructs_ffxiv_client_graphics_allocatorlowlevel {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::graphics::AllocatorLowLevel {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::graphics::AllocatorLowLevel) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray13__ffxivclientstructs_ffxiv_client_ui_agent_agentikdresult_contentbonusentry {
  pub __storage: [u8; 2912]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray13__ffxivclientstructs_ffxiv_client_ui_agent_agentikdresult_contentbonusentry {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::agent_ikd_result_members::ContentBonusEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::agent::agent_ikd_result_members::ContentBonusEntry
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray13__ffxivclientstructs_ffxiv_client_ui_agent_agentinspect_itemdata {
  pub __storage: [u8; 364]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray13__ffxivclientstructs_ffxiv_client_ui_agent_agentinspect_itemdata {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::agent_inspect_members::ItemData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::agent::agent_inspect_members::ItemData) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray13__ffxivclientstructs_ffxiv_client_ui_raptureatkmodule_itemcache {
  pub __storage: [u8; 1768]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray13__ffxivclientstructs_ffxiv_client_ui_raptureatkmodule_itemcache {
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
pub struct FixedSizeArray13__ffxivclientstructs_ffxiv_component_gui_atkunitlist {
  pub __storage: [u8; 26832]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray13__ffxivclientstructs_ffxiv_component_gui_atkunitlist {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::component::gui::AtkUnitList {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::component::gui::AtkUnitList) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray13__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_iallocator {
  pub __storage: [u8; 104]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray13__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_iallocator {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_iallocator {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_iallocator
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray13__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_agentikdresult_contentbonusentry
{
  pub __storage: [u8; 104]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray13__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_agentikdresult_contentbonusentry {
    #[doc = "source-name: _element0"]
    pub const _ELEMENT0_OFFSET: usize = 0;
    #[doc = "source-name: _element0"]
    pub unsafe fn _element0(&self) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_ui_agent_agentikdresult_contentbonusentry { core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast()) }
    #[doc = "source-name: _element0"]
    pub unsafe fn set__element0(&mut self, value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_ui_agent_agentikdresult_contentbonusentry) { core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value); }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray13__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponentradiobutton
{
  pub __storage: [u8; 104]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl
  FixedSizeArray13__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponentradiobutton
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
#[repr(C, packed(1))]
pub struct FixedSizeArray13__interopgenerator_runtime_cstringpointer {
  #[doc = "source-name: _element0"]
  pub _element0: *const core::ffi::c_char,
  pub __tail: [u8; 96]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray13__uint {
  #[doc = "source-name: _element0"]
  pub _element0: u32,
  pub __tail: [u8; 48]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray13__ushort {
  #[doc = "source-name: _element0"]
  pub _element0: u16,
  pub __tail: [u8; 24]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray14`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray14 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray140`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray140 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray1401`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray1401 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray1401__interopgenerator_runtime_cstringpointer {
  #[doc = "source-name: _element0"]
  pub _element0: *const core::ffi::c_char,
  pub __tail: [u8; 11200]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray140__ffxivclientstructs_ffxiv_client_game_inventoryitemref {
  pub __storage: [u8; 2240]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray140__ffxivclientstructs_ffxiv_client_game_inventoryitemref {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::InventoryItemRef {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::InventoryItemRef) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray140__ffxivclientstructs_ffxiv_client_ui_addoncabinet_itemslot {
  pub __storage: [u8; 17920]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray140__ffxivclientstructs_ffxiv_client_ui_addoncabinet_itemslot {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::addon_cabinet_members::ItemSlot {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::addon_cabinet_members::ItemSlot) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray140__ffxivclientstructs_ffxiv_client_ui_addonsalvageitemselector_salvageitem {
  pub __storage: [u8; 6720]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray140__ffxivclientstructs_ffxiv_client_ui_addonsalvageitemselector_salvageitem {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::addon_salvage_item_selector_members::SalvageItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::addon_salvage_item_selector_members::SalvageItem
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray140__ffxivclientstructs_ffxiv_client_ui_agent_agenthousingplant_selectableitem {
  pub __storage: [u8; 2240]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray140__ffxivclientstructs_ffxiv_client_ui_agent_agenthousingplant_selectableitem {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::agent_housing_plant_members::SelectableItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::agent::agent_housing_plant_members::SelectableItem
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray140__ffxivclientstructs_ffxiv_client_ui_agent_agentrepair_itementry {
  pub __storage: [u8; 1120]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray140__ffxivclientstructs_ffxiv_client_ui_agent_agentrepair_itementry {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::agent_repair_members::ItemEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::agent::agent_repair_members::ItemEntry) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray140__ffxivclientstructs_ffxiv_client_ui_agent_agentretaineritemtransferdata_duplicateitementry
{
  pub __storage: [u8; 16800]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray140__ffxivclientstructs_ffxiv_client_ui_agent_agentretaineritemtransferdata_duplicateitementry {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::client::ui::agent::agent_retainer_item_transfer_data_members::DuplicateItemEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::agent::agent_retainer_item_transfer_data_members::DuplicateItemEntry
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray140__ffxivclientstructs_ffxiv_client_ui_agent_prismboxcrystallizeitem {
  pub __storage: [u8; 3920]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray140__ffxivclientstructs_ffxiv_client_ui_agent_prismboxcrystallizeitem {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::PrismBoxCrystallizeItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::agent::PrismBoxCrystallizeItem) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray140__ffxivclientstructs_ffxiv_client_ui_arrays_inventorynumberarray_inventoryitemnumberarray {
  pub __storage: [u8; 3360]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray140__ffxivclientstructs_ffxiv_client_ui_arrays_inventorynumberarray_inventoryitemnumberarray {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::client::ui::arrays::inventory_number_array_members::InventoryItemNumberArray {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::arrays::inventory_number_array_members::InventoryItemNumberArray
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray140__ffxivclientstructs_ffxiv_client_ui_raptureatkmodule_itemcache {
  pub __storage: [u8; 19040]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray140__ffxivclientstructs_ffxiv_client_ui_raptureatkmodule_itemcache {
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
pub struct FixedSizeArray140__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_inventoryitem {
  pub __storage: [u8; 1120]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray140__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_inventoryitem {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_inventoryitem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_inventoryitem
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray146`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray146 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray1462`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray1462 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:generic-instance:0792892671f1d5c0dbbb501c182e096f345af7cbf7ecf28eb44d4e1c5c0646b3: generic-layout-not-observed
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct FixedSizeArray1462__ffxivclientstructs_ffxiv_client_game_housingfurniture;
pub struct FixedSizeArray1462__ffxivclientstructs_ffxiv_client_game_housingfurnitureView<'a> {
  bytes: &'a [u8]
}
impl<'a> FixedSizeArray1462__ffxivclientstructs_ffxiv_client_game_housingfurnitureView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field _element0 at source offset 0; provenance: FFXIVClientStructs.Interop.Generated.FixedArrays.g.cs
impl<'a> FixedSizeArray1462__ffxivclientstructs_ffxiv_client_game_housingfurnitureView<'a> {
  pub fn _element0(&self) -> Option<crate::native::client::game::HousingFurniture> {
    let bytes = self.bytes.get(0..0 + 48)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray146__int {
  #[doc = "source-name: _element0"]
  pub _element0: i32,
  pub __tail: [u8; 580]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray14__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 13]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray14__ffxivclientstructs_ffxiv_client_system_string_utf8string {
  pub __storage: [u8; 1456]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray14__ffxivclientstructs_ffxiv_client_system_string_utf8string {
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
pub struct FixedSizeArray14__ffxivclientstructs_ffxiv_client_ui_agent_agentgearset_contextmenuparam {
  pub __storage: [u8; 168]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray14__ffxivclientstructs_ffxiv_client_ui_agent_agentgearset_contextmenuparam {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::agent_gear_set_members::ContextMenuParam {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::agent::agent_gear_set_members::ContextMenuParam
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray14__ffxivclientstructs_ffxiv_client_ui_agent_agenttryon_tryonitem {
  pub __storage: [u8; 392]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray14__ffxivclientstructs_ffxiv_client_ui_agent_agenttryon_tryonitem {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::agent_tryon_members::TryOnItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::agent::agent_tryon_members::TryOnItem) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray14__ffxivclientstructs_ffxiv_client_ui_info_infoproxyfreecompany_rankdata {
  pub __storage: [u8; 1232]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray14__ffxivclientstructs_ffxiv_client_ui_info_infoproxyfreecompany_rankdata {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::info::info_proxy_free_company_members::RankData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::info::info_proxy_free_company_members::RankData
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray14__ffxivclientstructs_ffxiv_client_ui_misc_charaviewitem {
  pub __storage: [u8; 448]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray14__ffxivclientstructs_ffxiv_client_ui_misc_charaviewitem {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::misc::CharaViewItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::misc::CharaViewItem) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray14__ffxivclientstructs_ffxiv_client_ui_misc_rapturegearsetmodule_gearsetitem {
  pub __storage: [u8; 392]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray14__ffxivclientstructs_ffxiv_client_ui_misc_rapturegearsetmodule_gearsetitem {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::misc::rapture_gearset_module_members::GearsetItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::misc::rapture_gearset_module_members::GearsetItem
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray14__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_inventoryitem {
  pub __storage: [u8; 112]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray14__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_inventoryitem {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_inventoryitem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_inventoryitem
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray14__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_scene_camera {
  pub __storage: [u8; 112]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray14__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_scene_camera {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_scene_camera {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_scene_camera
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray14__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_vfx_vfxdata {
  pub __storage: [u8; 112]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray14__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_vfx_vfxdata {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_vfx_vfxdata {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_vfx_vfxdata
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray14__ffxivclientstructs_interop_pointer_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_scheduler_b_ad364283
{
  pub __storage: [u8; 112]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray14__ffxivclientstructs_interop_pointer_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_scheduler_b_ad364283 {
    #[doc = "source-name: _element0"]
    pub const _ELEMENT0_OFFSET: usize = 0;
    #[doc = "source-name: _element0"]
    pub unsafe fn _element0(&self) -> crate::native::interop::Pointer__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_scheduler_base_schedulertimeline { core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast()) }
    #[doc = "source-name: _element0"]
    pub unsafe fn set__element0(&mut self, value: crate::native::interop::Pointer__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_scheduler_base_schedulertimeline) { core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value); }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray14__float {
  #[doc = "source-name: _element0"]
  pub _element0: f32,
  pub __tail: [u8; 52]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray14__uint {
  #[doc = "source-name: _element0"]
  pub _element0: u32,
  pub __tail: [u8; 52]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray14__ushort {
  #[doc = "source-name: _element0"]
  pub _element0: u16,
  pub __tail: [u8; 26]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray15`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray15 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray151`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray151 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray151__ffxivclientstructs_ffxiv_component_gui_atkvalue {
  pub __storage: [u8; 2416]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray151__ffxivclientstructs_ffxiv_component_gui_atkvalue {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::component::gui::AtkValue {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::component::gui::AtkValue) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray158`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray158 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray158__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 157]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray159`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray159 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray159__ffxivclientstructs_ffxiv_client_system_input_keystateflags {
  pub __storage: [u8; 636]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray159__ffxivclientstructs_ffxiv_client_system_input_keystateflags {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::system::input::KeyStateFlags {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::system::input::KeyStateFlags) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray15__bool {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 14]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray15__ffxivclientstructs_ffxiv_client_system_string_utf8string {
  pub __storage: [u8; 1560]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray15__ffxivclientstructs_ffxiv_client_system_string_utf8string {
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
#[repr(C, packed(1))]
pub struct FixedSizeArray15__uint {
  #[doc = "source-name: _element0"]
  pub _element0: u32,
  pub __tail: [u8; 56]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray16`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray16 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray160`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray160 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray160__ffxivclientstructs_ffxiv_client_ui_raptureatkmodule_itemcache {
  pub __storage: [u8; 21760]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray160__ffxivclientstructs_ffxiv_client_ui_raptureatkmodule_itemcache {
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
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray162`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray162 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray162__ffxivclientstructs_ffxiv_client_game_mapdiscoverymanager_discoverytable16 {
  #[doc = "source-name: _element0"]
  pub _element0: crate::native::client::game::map_discovery_manager_members::DiscoveryTable16,
  pub __tail: [u8; 2576]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray163`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray163 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray163__int {
  #[doc = "source-name: _element0"]
  pub _element0: i32,
  pub __tail: [u8; 648]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray16__bool {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 15]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray16__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 15]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray16__ffxivclientstructs_ffxiv_application_network_workdefinitions_levework {
  pub __storage: [u8; 384]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray16__ffxivclientstructs_ffxiv_application_network_workdefinitions_levework {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::application::network::work_definitions::LeveWork {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::application::network::work_definitions::LeveWork) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray16__ffxivclientstructs_ffxiv_client_game_instancecontent_dynamicevent {
  pub __storage: [u8; 7424]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray16__ffxivclientstructs_ffxiv_client_game_instancecontent_dynamicevent {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::instance_content::DynamicEvent {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::instance_content::DynamicEvent) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray16__ffxivclientstructs_ffxiv_client_game_instancecontent_instancecontentdeepdungeon_deepdungeonchestinfo
{
  #[doc = "source-name: _element0"]
  pub _element0:
    crate::native::client::game::instance_content::instance_content_deep_dungeon_members::DeepDungeonChestInfo,
  pub __tail: [u8; 30]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray16__ffxivclientstructs_ffxiv_client_game_instancecontent_instancecontentdeepdungeon_deepdungeoniteminfo
{
  #[doc = "source-name: _element0"]
  pub _element0:
    crate::native::client::game::instance_content::instance_content_deep_dungeon_members::DeepDungeonItemInfo,
  pub __tail: [u8; 45]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray16__ffxivclientstructs_ffxiv_client_game_ui_lootitem {
  pub __storage: [u8; 1088]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray16__ffxivclientstructs_ffxiv_client_game_ui_lootitem {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::ui::LootItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::ui::LootItem) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray16__ffxivclientstructs_ffxiv_client_game_ui_markerinfo {
  pub __storage: [u8; 2304]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray16__ffxivclientstructs_ffxiv_client_game_ui_markerinfo {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::ui::MarkerInfo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::ui::MarkerInfo) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray16__ffxivclientstructs_ffxiv_client_graphics_render_subview {
  pub __storage: [u8; 384]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray16__ffxivclientstructs_ffxiv_client_graphics_render_subview {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::graphics::render::SubView {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::graphics::render::SubView) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray16__ffxivclientstructs_ffxiv_client_layoutengine_group_sgtransformactioncontroller_object {
  pub __storage: [u8; 256]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray16__ffxivclientstructs_ffxiv_client_layoutengine_group_sgtransformactioncontroller_object {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::client::layout_engine::group::sg_transform_action_controller_members::Object {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::layout_engine::group::sg_transform_action_controller_members::Object
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray16__ffxivclientstructs_ffxiv_client_ui_addonaoznotebook_spellbookblock {
  pub __storage: [u8; 1152]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray16__ffxivclientstructs_ffxiv_client_ui_addonaoznotebook_spellbookblock {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::addon_aoz_notebook_members::SpellbookBlock {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::addon_aoz_notebook_members::SpellbookBlock) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray16__ffxivclientstructs_ffxiv_client_ui_agent_deepdungeonstatusitem {
  pub __storage: [u8; 1792]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray16__ffxivclientstructs_ffxiv_client_ui_agent_deepdungeonstatusitem {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::DeepDungeonStatusItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::agent::DeepDungeonStatusItem) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray16__ffxivclientstructs_ffxiv_client_ui_agent_hudqueuedbattletalk {
  pub __storage: [u8; 3712]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray16__ffxivclientstructs_ffxiv_client_ui_agent_hudqueuedbattletalk {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::HudQueuedBattleTalk {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::agent::HudQueuedBattleTalk) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray16__ffxivclientstructs_ffxiv_client_ui_lootiteminfo {
  pub __storage: [u8; 768]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray16__ffxivclientstructs_ffxiv_client_ui_lootiteminfo {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::LootItemInfo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::LootItemInfo) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray16__ffxivclientstructs_ffxiv_client_ui_misc_acquaintancemodule_acquaintance {
  pub __storage: [u8; 3712]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray16__ffxivclientstructs_ffxiv_client_ui_misc_acquaintancemodule_acquaintance {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::misc::acquaintance_module_members::Acquaintance {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::misc::acquaintance_module_members::Acquaintance
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray16__ffxivclientstructs_ffxiv_client_ui_misc_inputtimermodule_inputtimerdata {
  pub __storage: [u8; 896]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray16__ffxivclientstructs_ffxiv_client_ui_misc_inputtimermodule_inputtimerdata {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::misc::input_timer_module_members::InputTimerData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::misc::input_timer_module_members::InputTimerData
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray16__ffxivclientstructs_ffxiv_client_ui_misc_rapturehotbarmodule_hotbarslot {
  pub __storage: [u8; 3712]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray16__ffxivclientstructs_ffxiv_client_ui_misc_rapturehotbarmodule_hotbarslot {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlot {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlot
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:generic-instance:65b4eef96f602ed00ce6f449a225b51d1d6af41af466e2cdcb0f67df77b55ab8: by-value-address-copy-type:T:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule.SavedHotbarSlot
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct FixedSizeArray16__ffxivclientstructs_ffxiv_client_ui_misc_rapturehotbarmodule_savedhotbarslot;
pub struct FixedSizeArray16__ffxivclientstructs_ffxiv_client_ui_misc_rapturehotbarmodule_savedhotbarslotView<'a> {
  bytes: &'a [u8]
}
impl<'a> FixedSizeArray16__ffxivclientstructs_ffxiv_client_ui_misc_rapturehotbarmodule_savedhotbarslotView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field _element0 at source offset 0; provenance: FFXIVClientStructs.Interop.Generated.FixedArrays.g.cs
impl<'a> FixedSizeArray16__ffxivclientstructs_ffxiv_client_ui_misc_rapturehotbarmodule_savedhotbarslotView<'a> {
  pub fn _element0(
    &self
  ) -> Option<crate::native::client::ui::misc::rapture_hotbar_module_members::SavedHotbarSlotBytes> {
    let bytes = self.bytes.get(0..0 + 5)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray16__ffxivclientstructs_ffxiv_common_lua_lua_longjmp_jmp_buf {
  pub __storage: [u8; 256]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray16__ffxivclientstructs_ffxiv_common_lua_lua_longjmp_jmp_buf {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::common::lua::lua_longjmp_members::jmp_buf {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::common::lua::lua_longjmp_members::jmp_buf) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray16__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_inventoryitem {
  pub __storage: [u8; 128]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray16__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_inventoryitem {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_inventoryitem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_inventoryitem
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray16__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_resource_handle_shadercoderesourcehandle
{
  pub __storage: [u8; 128]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray16__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_resource_handle_shadercoderesourcehandle {
    #[doc = "source-name: _element0"]
    pub const _ELEMENT0_OFFSET: usize = 0;
    #[doc = "source-name: _element0"]
    pub unsafe fn _element0(&self) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_shadercoderesourcehandle { core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast()) }
    #[doc = "source-name: _element0"]
    pub unsafe fn set__element0(&mut self, value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_shadercoderesourcehandle) { core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value); }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray16__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_common_component_bgcollision_collider
{
  pub __storage: [u8; 128]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl
  FixedSizeArray16__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_common_component_bgcollision_collider
{
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_common_component_bgcollision_collider {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_common_component_bgcollision_collider
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray16__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponentradiobutton
{
  pub __storage: [u8; 128]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl
  FixedSizeArray16__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponentradiobutton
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
pub struct FixedSizeArray16__ffxivclientstructs_interop_pointer_uint {
  pub __storage: [u8; 128]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray16__ffxivclientstructs_interop_pointer_uint {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::interop::Pointer__uint {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::interop::Pointer__uint) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray16__float {
  #[doc = "source-name: _element0"]
  pub _element0: f32,
  pub __tail: [u8; 60]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray16__int {
  #[doc = "source-name: _element0"]
  pub _element0: i32,
  pub __tail: [u8; 60]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray16__interopgenerator_runtime_cstringpointer {
  #[doc = "source-name: _element0"]
  pub _element0: *const core::ffi::c_char,
  pub __tail: [u8; 120]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray16__uint {
  #[doc = "source-name: _element0"]
  pub _element0: u32,
  pub __tail: [u8; 60]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray16__ulong {
  #[doc = "source-name: _element0"]
  pub _element0: u64,
  pub __tail: [u8; 120]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray16__ushort {
  #[doc = "source-name: _element0"]
  pub _element0: u16,
  pub __tail: [u8; 30]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray17`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray17 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray175`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray175 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray175__uint {
  #[doc = "source-name: _element0"]
  pub _element0: u32,
  pub __tail: [u8; 696]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray175__ushort {
  #[doc = "source-name: _element0"]
  pub _element0: u16,
  pub __tail: [u8; 348]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray17__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 16]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray17__ffxivclientstructs_ffxiv_client_game_object_gameobjectid {
  pub __storage: [u8; 136]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray17__ffxivclientstructs_ffxiv_client_game_object_gameobjectid {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::object::GameObjectId {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::object::GameObjectId) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray17__ffxivclientstructs_ffxiv_client_ui_agent_agentmacro_macrohistoryevent {
  pub __storage: [u8; 57120]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray17__ffxivclientstructs_ffxiv_client_ui_agent_agentmacro_macrohistoryevent {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::agent_macro_members::MacroHistoryEvent {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::agent::agent_macro_members::MacroHistoryEvent
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray17__ffxivclientstructs_ffxiv_client_ui_arrays_partyliststringarray_partylistmemberstringarray {
  pub __storage: [u8; 3128]
}
