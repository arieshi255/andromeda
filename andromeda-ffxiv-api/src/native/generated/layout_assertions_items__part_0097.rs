use core::mem::{align_of, size_of};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::common::math::Rectangle>() == 16);
  assert!(align_of::<crate::native::common::math::Rectangle>() == 4);
  assert!(core::mem::offset_of!(crate::native::common::math::Rectangle, left) == 0);
  assert!(core::mem::offset_of!(crate::native::common::math::Rectangle, top) == 4);
  assert!(core::mem::offset_of!(crate::native::common::math::Rectangle, right) == 8);
  assert!(core::mem::offset_of!(crate::native::common::math::Rectangle, bottom) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::common::math::Size>() == 8);
  assert!(align_of::<crate::native::common::math::Size>() == 8);
  assert!(crate::native::common::math::Size::VALUE_OFFSET == 0);
  assert!(crate::native::common::math::Size::WIDTH_OFFSET == 0);
  assert!(crate::native::common::math::Size::HEIGHT_OFFSET == 4);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::common::math::SphereBounds>() == 16);
  assert!(align_of::<crate::native::common::math::SphereBounds>() == 4);
  assert!(core::mem::offset_of!(crate::native::common::math::SphereBounds, center_point_radius) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::common::math::Vector2>() == 8);
  assert!(align_of::<crate::native::common::math::Vector2>() == 4);
  assert!(core::mem::offset_of!(crate::native::common::math::Vector2, x) == 0);
  assert!(core::mem::offset_of!(crate::native::common::math::Vector2, y) == 4);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::common::math::Vector3>() == 16);
  assert!(align_of::<crate::native::common::math::Vector3>() == 4);
  assert!(core::mem::offset_of!(crate::native::common::math::Vector3, x) == 0);
  assert!(core::mem::offset_of!(crate::native::common::math::Vector3, y) == 4);
  assert!(core::mem::offset_of!(crate::native::common::math::Vector3, z) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::common::math::Vector4>() == 16);
  assert!(align_of::<crate::native::common::math::Vector4>() == 4);
  assert!(core::mem::offset_of!(crate::native::common::math::Vector4, x) == 0);
  assert!(core::mem::offset_of!(crate::native::common::math::Vector4, y) == 4);
  assert!(core::mem::offset_of!(crate::native::common::math::Vector4, z) == 8);
  assert!(core::mem::offset_of!(crate::native::common::math::Vector4, w) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::completion::CategoryData>() == 192);
  assert!(align_of::<crate::native::component::completion::CategoryData>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::completion::CategoryData, completion_texts) == 8);
  assert!(core::mem::offset_of!(crate::native::component::completion::CategoryData, completion_data) == 32);
  assert!(core::mem::offset_of!(crate::native::component::completion::CategoryData, unk50) == 80);
  assert!(core::mem::offset_of!(crate::native::component::completion::CategoryData, group) == 184);
  assert!(core::mem::offset_of!(crate::native::component::completion::CategoryData, sheet_name_index) == 185);
  assert!(core::mem::offset_of!(crate::native::component::completion::CategoryData, unk_ba) == 186);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::completion::CompletionModule>() == 888);
  assert!(align_of::<crate::native::component::completion::CompletionModule>() == 8);
  assert!(crate::native::component::completion::CompletionModule::COMPLETION_MODULE_INTERFACE_OFFSET == 0);
  assert!(crate::native::component::completion::CompletionModule::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::completion::CompletionModule::FIXED_SHEET_INTERFACE_OFFSET == 8);
  assert!(crate::native::component::completion::CompletionModule::EXCEL_LANGUAGE_EVENT_OFFSET == 16);
  assert!(crate::native::component::completion::CompletionModule::EXCEL_MODULE_INTERFACE_OFFSET == 24);
  assert!(crate::native::component::completion::CompletionModule::RAPTURE_TEXT_MODULE_OFFSET == 32);
  assert!(crate::native::component::completion::CompletionModule::UNK28_OFFSET == 40);
  assert!(crate::native::component::completion::CompletionModule::UNK29_OFFSET == 41);
  assert!(crate::native::component::completion::CompletionModule::CATEGORY_DATA_OFFSET == 48);
  assert!(crate::native::component::completion::CompletionModule::CATEGORY_NAMES_OFFSET == 72);
  assert!(crate::native::component::completion::CompletionModule::UNK60_OFFSET == 96);
  assert!(crate::native::component::completion::CompletionModule::UNK78_OFFSET == 120);
  assert!(crate::native::component::completion::CompletionModule::UNK_D0_OFFSET == 208);
  assert!(crate::native::component::completion::CompletionModule::UNK138_OFFSET == 312);
  assert!(crate::native::component::completion::CompletionModule::UNK1A0_OFFSET == 416);
  assert!(crate::native::component::completion::CompletionModule::UNK208_OFFSET == 520);
  assert!(crate::native::component::completion::CompletionModule::COMPANION_NAMES_OFFSET == 632);
  assert!(crate::native::component::completion::CompletionModule::SHEET_NAMES_OFFSET == 656);
  assert!(crate::native::component::completion::CompletionModule::OPEN_ICON_MACRO_OFFSET == 680);
  assert!(crate::native::component::completion::CompletionModule::CLOSE_ICON_MACRO_OFFSET == 784);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::completion::CompletionModuleInterface>() == 8);
  assert!(align_of::<crate::native::component::completion::CompletionModuleInterface>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::completion::category_data_members::CompletionDataStruct>() == 8);
  assert!(align_of::<crate::native::component::completion::category_data_members::CompletionDataStruct>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::component::completion::category_data_members::CompletionDataStruct,
      group
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::completion::category_data_members::CompletionDataStruct,
      key
    ) == 2
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::completion::category_data_members::CompletionDataStruct,
      row_id
    ) == 4
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::component::completion::completion_module_members::CompletionModuleVirtualTable>() == 48
  );
  assert!(
    align_of::<crate::native::component::completion::completion_module_members::CompletionModuleVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::completion::completion_module_members::CompletionModuleVirtualTable,
      get_selection
    ) == 40
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::completion::completion_module_members::SheetName>() == 112);
  assert!(align_of::<crate::native::component::completion::completion_module_members::SheetName>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::component::completion::completion_module_members::SheetName,
      name
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::completion::completion_module_members::SheetName,
      is_noun
    ) == 104
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::excel::ExcelLanguageEvent>() == 8);
  assert!(align_of::<crate::native::component::excel::ExcelLanguageEvent>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::excel::ExcelModuleInterface>() == 16);
  assert!(align_of::<crate::native::component::excel::ExcelModuleInterface>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::excel::ExcelModuleInterface, exd_module) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::excel::ExcelPage>() == 704);
  assert!(align_of::<crate::native::component::excel::ExcelPage>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::excel::ExcelPage, base) == 0);
  assert!(core::mem::offset_of!(crate::native::component::excel::ExcelPage, sheet) == 32);
  assert!(core::mem::offset_of!(crate::native::component::excel::ExcelPage, sheet_name_var) == 40);
  assert!(core::mem::offset_of!(crate::native::component::excel::ExcelPage, start_row_id) == 56);
  assert!(core::mem::offset_of!(crate::native::component::excel::ExcelPage, end_row_id) == 60);
  assert!(core::mem::offset_of!(crate::native::component::excel::ExcelPage, row_count) == 64);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::excel::ExcelRow>() == 16);
  assert!(align_of::<crate::native::component::excel::ExcelRow>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::excel::ExcelRow, data) == 0);
  assert!(core::mem::offset_of!(crate::native::component::excel::ExcelRow, sheet) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::excel::ExcelRowDescriptor>() == 16);
  assert!(align_of::<crate::native::component::excel::ExcelRowDescriptor>() == 4);
  assert!(core::mem::offset_of!(crate::native::component::excel::ExcelRowDescriptor, row_id) == 0);
  assert!(core::mem::offset_of!(crate::native::component::excel::ExcelRowDescriptor, lower_row_id_part) == 4);
  assert!(core::mem::offset_of!(crate::native::component::excel::ExcelRowDescriptor, sub_row_count) == 6);
  assert!(core::mem::offset_of!(crate::native::component::excel::ExcelRowDescriptor, _sub_row_ids) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::excel::IExcelPageRowResolver>() == 8);
  assert!(align_of::<crate::native::component::excel::IExcelPageRowResolver>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::excel::IExcelPageRowResolver, virtual_table) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::excel::IExcelRowWrapper>() == 16);
  assert!(align_of::<crate::native::component::excel::IExcelRowWrapper>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::excel::IExcelRowWrapper, virtual_table) == 0);
  assert!(core::mem::offset_of!(crate::native::component::excel::IExcelRowWrapper, row) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::excel::RingBufferExcelPageRowResolver>() == 80);
  assert!(align_of::<crate::native::component::excel::RingBufferExcelPageRowResolver>() == 8);
  assert!(crate::native::component::excel::RingBufferExcelPageRowResolver::I_EXCEL_PAGE_ROW_RESOLVER_OFFSET == 0);
  assert!(crate::native::component::excel::RingBufferExcelPageRowResolver::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::excel::RingBufferExcelPageRowResolver::FIRST_OFFSET == 16);
  assert!(crate::native::component::excel::RingBufferExcelPageRowResolver::LAST_OFFSET == 40);
  assert!(crate::native::component::excel::RingBufferExcelPageRowResolver::ROWS_ALLOCATED_OFFSET == 64);
  assert!(crate::native::component::excel::RingBufferExcelPageRowResolver::ROWS_CAPACITY_OFFSET == 72);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::component::excel::i_excel_page_row_resolver_members::IExcelPageRowResolverVirtualTable>() ==
      72
  );
  assert!(
    align_of::<crate::native::component::excel::i_excel_page_row_resolver_members::IExcelPageRowResolverVirtualTable>() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::excel::i_excel_page_row_resolver_members::IExcelPageRowResolverVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::excel::i_excel_page_row_resolver_members::IExcelPageRowResolverVirtualTable,
      set_desired_capacity
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::excel::i_excel_page_row_resolver_members::IExcelPageRowResolverVirtualTable,
      get_allocated_row_count
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::excel::i_excel_page_row_resolver_members::IExcelPageRowResolverVirtualTable,
      store_row
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::excel::i_excel_page_row_resolver_members::IExcelPageRowResolverVirtualTable,
      clear
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::excel::i_excel_page_row_resolver_members::IExcelPageRowResolverVirtualTable,
      get_row_by_descriptor
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::excel::i_excel_page_row_resolver_members::IExcelPageRowResolverVirtualTable,
      get_row_by_index
    ) == 64
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::component::excel::i_excel_row_wrapper_members::IExcelRowWrapperVirtualTable>() == 16
  );
  assert!(
    align_of::<crate::native::component::excel::i_excel_row_wrapper_members::IExcelRowWrapperVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::excel::i_excel_row_wrapper_members::IExcelRowWrapperVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::excel::i_excel_row_wrapper_members::IExcelRowWrapperVirtualTable,
      dec_ref
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::excel::ring_buffer_excel_page_row_resolver_members::RingBufferExcelPageRowResolverVirtualTable>() == 72);
  assert!(align_of::<crate::native::component::excel::ring_buffer_excel_page_row_resolver_members::RingBufferExcelPageRowResolverVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::excel::ring_buffer_excel_page_row_resolver_members::RingBufferExcelPageRowResolverVirtualTable, dtor) == 0);
  assert!(core::mem::offset_of!(crate::native::component::excel::ring_buffer_excel_page_row_resolver_members::RingBufferExcelPageRowResolverVirtualTable, set_desired_capacity) == 8);
  assert!(core::mem::offset_of!(crate::native::component::excel::ring_buffer_excel_page_row_resolver_members::RingBufferExcelPageRowResolverVirtualTable, get_allocated_row_count) == 16);
  assert!(core::mem::offset_of!(crate::native::component::excel::ring_buffer_excel_page_row_resolver_members::RingBufferExcelPageRowResolverVirtualTable, store_row) == 24);
  assert!(core::mem::offset_of!(crate::native::component::excel::ring_buffer_excel_page_row_resolver_members::RingBufferExcelPageRowResolverVirtualTable, clear) == 40);
  assert!(core::mem::offset_of!(crate::native::component::excel::ring_buffer_excel_page_row_resolver_members::RingBufferExcelPageRowResolverVirtualTable, get_row_by_descriptor) == 56);
  assert!(core::mem::offset_of!(crate::native::component::excel::ring_buffer_excel_page_row_resolver_members::RingBufferExcelPageRowResolverVirtualTable, get_row_by_index) == 64);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::excel::ring_buffer_excel_page_row_resolver_members::RowWrapper>() == 24);
  assert!(align_of::<crate::native::component::excel::ring_buffer_excel_page_row_resolver_members::RowWrapper>() == 8);
  assert!(crate::native::component::excel::ring_buffer_excel_page_row_resolver_members::RowWrapper::I_EXCEL_ROW_WRAPPER_OFFSET == 0);
  assert!(
    crate::native::component::excel::ring_buffer_excel_page_row_resolver_members::RowWrapper::VIRTUAL_TABLE_OFFSET == 0
  );
  assert!(
    crate::native::component::excel::ring_buffer_excel_page_row_resolver_members::RowWrapper::REF_COUNT_OFFSET == 16
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::component::excel::ring_buffer_excel_page_row_resolver_members::RowWrapperList>() == 64
  );
  assert!(
    align_of::<crate::native::component::excel::ring_buffer_excel_page_row_resolver_members::RowWrapperList>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::excel::ring_buffer_excel_page_row_resolver_members::RowWrapperList,
      linked_list
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::excel::ring_buffer_excel_page_row_resolver_members::RowWrapperList,
      row_descriptor
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::excel::ring_buffer_excel_page_row_resolver_members::RowWrapperList,
      row_wrapper
    ) == 40
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::excel::ring_buffer_excel_page_row_resolver_members::row_wrapper_members::RowWrapperVirtualTable>() == 16);
  assert!(align_of::<crate::native::component::excel::ring_buffer_excel_page_row_resolver_members::row_wrapper_members::RowWrapperVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::excel::ring_buffer_excel_page_row_resolver_members::row_wrapper_members::RowWrapperVirtualTable, dtor) == 0);
  assert!(core::mem::offset_of!(crate::native::component::excel::ring_buffer_excel_page_row_resolver_members::row_wrapper_members::RowWrapperVirtualTable, dec_ref) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::exd::ExdEnvironment>() == 360);
  assert!(align_of::<crate::native::component::exd::ExdEnvironment>() == 8);
  assert!(crate::native::component::exd::ExdEnvironment::I_EXCEL_LISTENER_OFFSET == 0);
  assert!(crate::native::component::exd::ExdEnvironment::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::exd::ExdEnvironment::RESOURCE_EVENT_LISTENER_OFFSET == 24);
  assert!(crate::native::component::exd::ExdEnvironment::FIRST_OFFSET == 304);
  assert!(crate::native::component::exd::ExdEnvironment::LAST_OFFSET == 328);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::exd::ExdModule>() == 40);
  assert!(align_of::<crate::native::component::exd::ExdModule>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::exd::ExdModule, exd_environment) == 24);
  assert!(core::mem::offset_of!(crate::native::component::exd::ExdModule, excel_module) == 32);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::exd::ExdModuleResourceHandle>() == 184);
  assert!(align_of::<crate::native::component::exd::ExdModuleResourceHandle>() == 8);
  assert!(crate::native::component::exd::ExdModuleResourceHandle::RESOURCE_HANDLE_INTERFACE_OFFSET == 0);
  assert!(crate::native::component::exd::ExdModuleResourceHandle::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::exd::ExdModuleResourceHandle::LINKED_LIST_OFFSET == 8);
  assert!(crate::native::component::exd::ExdModuleResourceHandle::RESOURCE_HANDLE_OFFSET == 32);
  assert!(crate::native::component::exd::ExdModuleResourceHandle::_SHEET_PATH_OFFSET == 40);
  assert!(crate::native::component::exd::ExdModuleResourceHandle::EXCEL_MODULE_OFFSET == 168);
  assert!(crate::native::component::exd::ExdModuleResourceHandle::UNK_PTR_OFFSET == 176);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::exd::exd_environment_members::ExdEnvironmentVirtualTable>() == 24);
  assert!(align_of::<crate::native::component::exd::exd_environment_members::ExdEnvironmentVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::component::exd::exd_environment_members::ExdEnvironmentVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::exd::exd_environment_members::ExdEnvironmentVirtualTable,
      mem_alloc
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::exd::exd_environment_members::ExdEnvironmentVirtualTable,
      free
    ) == 16
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::component::exd::exd_module_resource_handle_members::ExdModuleResourceHandleVirtualTable>() ==
      48
  );
  assert!(
    align_of::<crate::native::component::exd::exd_module_resource_handle_members::ExdModuleResourceHandleVirtualTable>(
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::exd::exd_module_resource_handle_members::ExdModuleResourceHandleVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::exd::exd_module_resource_handle_members::ExdModuleResourceHandleVirtualTable,
      get_path
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::exd::exd_module_resource_handle_members::ExdModuleResourceHandleVirtualTable,
      is_load_succeed
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::exd::exd_module_resource_handle_members::ExdModuleResourceHandleVirtualTable,
      is_load_fail
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::exd::exd_module_resource_handle_members::ExdModuleResourceHandleVirtualTable,
      get_data
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::exd::exd_module_resource_handle_members::ExdModuleResourceHandleVirtualTable,
      get_size
    ) == 40
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AddonCollision>() == 16);
  assert!(align_of::<crate::native::component::gui::AddonCollision>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AddonCollision, unit_base) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AddonCollision, collision_node) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkAddonControl>() == 96);
  assert!(align_of::<crate::native::component::gui::AtkAddonControl>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkAddonControl, atk_event_target) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkAddonControl, atk_event_listener) == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkAddonControl, child_addons) == 16);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkAddonControl, event_manager) == 32);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkAddonControl, parent_addon) == 40);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkAddonControl, atk_stage) == 48);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkAddonControl,
      window_header_collision_node
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkAddonControl,
      temp_child_addon_info_ptr
    ) == 80
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkAddonControl, is_parent_addon_linked) == 92);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkAddonControl, is_child_setup_complete) == 93);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkArrayData>() == 40);
  assert!(align_of::<crate::native::component::gui::AtkArrayData>() == 4);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkArrayData, size) == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkArrayData, _subscribed_addons) == 12);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkArrayData, unk1c) == 28);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkArrayData, unk1d) == 29);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkArrayData, subscribed_addons_count) == 30);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkArrayData, update_state) == 31);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkArrayData, ref_count) == 32);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkArrayDataHolder>() == 80);
  assert!(align_of::<crate::native::component::gui::AtkArrayDataHolder>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkArrayDataHolder, number_array_count) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkArrayDataHolder, string_array_count) == 2);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkArrayDataHolder, extend_array_count) == 4);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkArrayDataHolder, number_array_keys) == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkArrayDataHolder, _number_arrays) == 16);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkArrayDataHolder, number_arrays) == 24);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkArrayDataHolder, string_array_keys) == 32);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkArrayDataHolder, _string_arrays) == 40);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkArrayDataHolder, string_arrays) == 48);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkArrayDataHolder, extend_array_keys) == 56);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkArrayDataHolder, _extend_arrays) == 64);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkArrayDataHolder, extend_arrays) == 72);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkClippingMaskNode>() == 208);
  assert!(align_of::<crate::native::component::gui::AtkClippingMaskNode>() == 8);
  assert!(crate::native::component::gui::AtkClippingMaskNode::ATK_RES_NODE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkClippingMaskNode::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkClippingMaskNode::PARTS_LIST_OFFSET == 192);
  assert!(crate::native::component::gui::AtkClippingMaskNode::PART_ID_OFFSET == 200);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkCollisionManager>() == 64);
  assert!(align_of::<crate::native::component::gui::AtkCollisionManager>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkCollisionManager, ui_input_data) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkCollisionManager, intersecting_addon) == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkCollisionManager,
      intersecting_collision_node
    ) == 16
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkCollisionNode>() == 208);
  assert!(align_of::<crate::native::component::gui::AtkCollisionNode>() == 8);
  assert!(crate::native::component::gui::AtkCollisionNode::ATK_RES_NODE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkCollisionNode::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkCollisionNode::COLLISION_TYPE_OFFSET == 192);
  assert!(crate::native::component::gui::AtkCollisionNode::USES_OFFSET == 194);
  assert!(crate::native::component::gui::AtkCollisionNode::LINKED_COMPONENT_OFFSET == 200);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkComponentBase>() == 192);
  assert!(align_of::<crate::native::component::gui::AtkComponentBase>() == 8);
  assert!(crate::native::component::gui::AtkComponentBase::ATK_EVENT_LISTENER_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentBase::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentBase::ULD_MANAGER_OFFSET == 8);
  assert!(crate::native::component::gui::AtkComponentBase::COMPONENT_FLAGS_OFFSET == 152);
  assert!(crate::native::component::gui::AtkComponentBase::ATK_RES_NODE_OFFSET == 160);
  assert!(crate::native::component::gui::AtkComponentBase::OWNER_NODE_OFFSET == 168);
  assert!(crate::native::component::gui::AtkComponentBase::SOUND_EFFECT_ID_OFFSET == 176);
  assert!(crate::native::component::gui::AtkComponentBase::CURSOR_NAVIGATION_INFO_OFFSET == 180);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkComponentButton>() == 240);
  assert!(align_of::<crate::native::component::gui::AtkComponentButton>() == 8);
  assert!(crate::native::component::gui::AtkComponentButton::ATK_COMPONENT_BASE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentButton::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentButton::LEFT_OFFSET == 192);
  assert!(crate::native::component::gui::AtkComponentButton::TOP_OFFSET == 194);
  assert!(crate::native::component::gui::AtkComponentButton::RIGHT_OFFSET == 196);
  assert!(crate::native::component::gui::AtkComponentButton::BOTTOM_OFFSET == 198);
  assert!(crate::native::component::gui::AtkComponentButton::BUTTON_TEXT_NODE_OFFSET == 200);
  assert!(crate::native::component::gui::AtkComponentButton::BUTTON_BG_NODE_OFFSET == 208);
  assert!(crate::native::component::gui::AtkComponentButton::FLAGS_OFFSET == 232);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkComponentCheckBox>() == 272);
  assert!(align_of::<crate::native::component::gui::AtkComponentCheckBox>() == 8);
  assert!(crate::native::component::gui::AtkComponentCheckBox::ATK_COMPONENT_BUTTON_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentCheckBox::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkComponentDragDrop>() == 272);
  assert!(align_of::<crate::native::component::gui::AtkComponentDragDrop>() == 8);
  assert!(crate::native::component::gui::AtkComponentDragDrop::ATK_COMPONENT_BASE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentDragDrop::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentDragDrop::ATK_DRAG_DROP_INTERFACE_OFFSET == 192);
  assert!(crate::native::component::gui::AtkComponentDragDrop::ACCEPTED_TYPE_OFFSET == 240);
  assert!(crate::native::component::gui::AtkComponentDragDrop::ATK_COMPONENT_ICON_OFFSET == 248);
  assert!(crate::native::component::gui::AtkComponentDragDrop::VISIBILITY_FLAGS_OFFSET == 264);
  assert!(crate::native::component::gui::AtkComponentDragDrop::INPUT_MODE_OFFSET == 265);
  assert!(crate::native::component::gui::AtkComponentDragDrop::FLAGS_OFFSET == 266);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkComponentDropDownList>() == 224);
  assert!(align_of::<crate::native::component::gui::AtkComponentDropDownList>() == 8);
  assert!(crate::native::component::gui::AtkComponentDropDownList::ATK_COMPONENT_BASE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentDropDownList::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentDropDownList::CHECKBOX_OFFSET == 192);
  assert!(crate::native::component::gui::AtkComponentDropDownList::LIST_OFFSET == 200);
  assert!(crate::native::component::gui::AtkComponentDropDownList::IS_OPEN_OFFSET == 216);
  assert!(crate::native::component::gui::AtkComponentDropDownList::OPEN_STATE_CHANGE_PENDING_OFFSET == 217);
  assert!(crate::native::component::gui::AtkComponentDropDownList::SHOW_PREVIEW_OFFSET == 218);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkComponentGaugeBar>() == 424);
  assert!(align_of::<crate::native::component::gui::AtkComponentGaugeBar>() == 8);
  assert!(crate::native::component::gui::AtkComponentGaugeBar::ATK_COMPONENT_BASE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentGaugeBar::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentGaugeBar::_TRANSITION_DATA_OFFSET == 192);
  assert!(crate::native::component::gui::AtkComponentGaugeBar::_VALUES_OFFSET == 256);
  assert!(crate::native::component::gui::AtkComponentGaugeBar::BACKDROP_IMAGE_NODE_OFFSET == 288);
  assert!(crate::native::component::gui::AtkComponentGaugeBar::PRIMARY_FILL_OFFSET == 296);
  assert!(crate::native::component::gui::AtkComponentGaugeBar::SECONDARY_FILL_OFFSET == 320);
  assert!(crate::native::component::gui::AtkComponentGaugeBar::SECONDARY_OVERFLOW_OFFSET == 344);
  assert!(crate::native::component::gui::AtkComponentGaugeBar::SECONDARY_OVERFLOW_MAX_ICON_OFFSET == 368);
  assert!(crate::native::component::gui::AtkComponentGaugeBar::RESTED_EXP_NODE_OFFSET == 376);
  assert!(crate::native::component::gui::AtkComponentGaugeBar::BORDER_NINE_GRID_NODE_OFFSET == 384);
  assert!(crate::native::component::gui::AtkComponentGaugeBar::PARAMETER_TEXT_NODE_OFFSET == 392);
  assert!(crate::native::component::gui::AtkComponentGaugeBar::MIN_VALUE_OFFSET == 400);
  assert!(crate::native::component::gui::AtkComponentGaugeBar::MAX_VALUE_OFFSET == 404);
  assert!(crate::native::component::gui::AtkComponentGaugeBar::MARGIN_X_OFFSET == 416);
  assert!(crate::native::component::gui::AtkComponentGaugeBar::MAX_FILL_POSITION_X_OFFSET == 418);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkComponentGuildLeveCard>() == 240);
  assert!(align_of::<crate::native::component::gui::AtkComponentGuildLeveCard>() == 8);
  assert!(crate::native::component::gui::AtkComponentGuildLeveCard::ATK_COMPONENT_BASE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentGuildLeveCard::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkComponentHoldButton>() == 288);
  assert!(align_of::<crate::native::component::gui::AtkComponentHoldButton>() == 8);
  assert!(crate::native::component::gui::AtkComponentHoldButton::ATK_COMPONENT_BUTTON_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentHoldButton::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentHoldButton::PROGRESS_RES_NODE_OFFSET == 240);
  assert!(crate::native::component::gui::AtkComponentHoldButton::PROGRESS_IMAGE_NODE_OFFSET == 248);
  assert!(crate::native::component::gui::AtkComponentHoldButton::IS_TARGET_REACHED_OFFSET == 256);
  assert!(crate::native::component::gui::AtkComponentHoldButton::IS_EVENT_FIRED_OFFSET == 257);
  assert!(crate::native::component::gui::AtkComponentHoldButton::DURATION_OFFSET == 260);
  assert!(crate::native::component::gui::AtkComponentHoldButton::DECREASE_RATE_OFFSET == 264);
  assert!(crate::native::component::gui::AtkComponentHoldButton::PROGRESS_OFFSET == 268);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkComponentIcon>() == 312);
  assert!(align_of::<crate::native::component::gui::AtkComponentIcon>() == 8);
  assert!(crate::native::component::gui::AtkComponentIcon::ATK_COMPONENT_BASE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentIcon::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentIcon::ICON_ID_OFFSET == 192);
  assert!(crate::native::component::gui::AtkComponentIcon::ICON_SUB_FOLDER_OFFSET == 196);
  assert!(crate::native::component::gui::AtkComponentIcon::TEXTURE_OFFSET == 200);
  assert!(crate::native::component::gui::AtkComponentIcon::FRAME_CONTAINER_OFFSET == 208);
  assert!(crate::native::component::gui::AtkComponentIcon::COMBO_BORDER_OFFSET == 216);
  assert!(crate::native::component::gui::AtkComponentIcon::FRAME_OFFSET == 224);
  assert!(crate::native::component::gui::AtkComponentIcon::OUTER_RES_NODE_OFFSET == 232);
  assert!(crate::native::component::gui::AtkComponentIcon::ICON_IMAGE_OFFSET == 240);
  assert!(crate::native::component::gui::AtkComponentIcon::FRAME_ICON_OFFSET == 248);
  assert!(crate::native::component::gui::AtkComponentIcon::QUANTITY_TEXT_OFFSET == 256);
  assert!(crate::native::component::gui::AtkComponentIcon::_DYE_COLORS_OFFSET == 264);
  assert!(crate::native::component::gui::AtkComponentIcon::_INDICATOR_NODES_OFFSET == 272);
  assert!(crate::native::component::gui::AtkComponentIcon::FLAGS_OFFSET == 304);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkComponentIconText>() == 232);
  assert!(align_of::<crate::native::component::gui::AtkComponentIconText>() == 8);
  assert!(crate::native::component::gui::AtkComponentIconText::ATK_COMPONENT_BASE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentIconText::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkComponentInputBase>() == 480);
  assert!(align_of::<crate::native::component::gui::AtkComponentInputBase>() == 8);
  assert!(crate::native::component::gui::AtkComponentInputBase::ATK_COMPONENT_BASE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentInputBase::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentInputBase::IS_ACTIVE_OFFSET == 192);
  assert!(crate::native::component::gui::AtkComponentInputBase::ATK_TEXT_NODE_OFFSET == 200);
  assert!(crate::native::component::gui::AtkComponentInputBase::CURSOR_CONTAINER_OFFSET == 208);
  assert!(crate::native::component::gui::AtkComponentInputBase::COLLISION_NODE_OFFSET == 216);
  assert!(crate::native::component::gui::AtkComponentInputBase::EVALUATED_STRING_OFFSET == 224);
  assert!(crate::native::component::gui::AtkComponentInputBase::RAW_STRING_OFFSET == 328);
  assert!(crate::native::component::gui::AtkComponentInputBase::OWNER_ADDON_OFFSET == 432);
  assert!(crate::native::component::gui::AtkComponentInputBase::CALLBACK_OFFSET == 440);
  assert!(crate::native::component::gui::AtkComponentInputBase::CALLBACK_EVENT_KIND_OFFSET == 448);
  assert!(crate::native::component::gui::AtkComponentInputBase::SELECTION_START_OFFSET == 452);
  assert!(crate::native::component::gui::AtkComponentInputBase::SELECTION_END_OFFSET == 456);
  assert!(crate::native::component::gui::AtkComponentInputBase::CURSOR_POS_OFFSET == 460);
  assert!(crate::native::component::gui::AtkComponentInputBase::INPUT_DATA_BASE_OFFSET == 464);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkComponentJournalCanvas>() == 1608);
  assert!(align_of::<crate::native::component::gui::AtkComponentJournalCanvas>() == 8);
  assert!(crate::native::component::gui::AtkComponentJournalCanvas::ATK_COMPONENT_BASE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentJournalCanvas::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkComponentList>() == 432);
  assert!(align_of::<crate::native::component::gui::AtkComponentList>() == 8);
  assert!(crate::native::component::gui::AtkComponentList::ATK_COMPONENT_BASE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentList::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentList::FIRST_ATK_COMPONENT_LIST_ITEM_RENDERER_OFFSET == 192);
  assert!(crate::native::component::gui::AtkComponentList::SCROLL_BAR_COMPONENT_OFFSET == 200);
  assert!(crate::native::component::gui::AtkComponentList::COLLISION_NODE_OFFSET == 208);
  assert!(crate::native::component::gui::AtkComponentList::BOTTOM_FADE_COMPONENT_OFFSET == 216);
  assert!(crate::native::component::gui::AtkComponentList::TOP_FADE_COMPONENT_OFFSET == 224);
  assert!(crate::native::component::gui::AtkComponentList::CALL_BACK_INTERFACE_OFFSET == 232);
  assert!(crate::native::component::gui::AtkComponentList::ITEM_RENDERER_LIST_OFFSET == 240);
  assert!(crate::native::component::gui::AtkComponentList::ALLOCATED_ITEM_RENDERER_LIST_LENGTH_OFFSET == 248);
  assert!(crate::native::component::gui::AtkComponentList::CATEGORY_ITEM_RENDERER_LIST_OFFSET == 256);
  assert!(crate::native::component::gui::AtkComponentList::DRAG_DROP_INTERFACE_OFFSET == 264);
  assert!(crate::native::component::gui::AtkComponentList::DRAGGING_LIST_ITEM_RENDERER_OFFSET == 272);
  assert!(crate::native::component::gui::AtkComponentList::ITEM_LABELS_OFFSET == 280);
  assert!(crate::native::component::gui::AtkComponentList::LIST_LENGTH_OFFSET == 288);
  assert!(crate::native::component::gui::AtkComponentList::PENDING_FIRST_VISIBLE_ITEM_INDEX_OFFSET == 292);
  assert!(crate::native::component::gui::AtkComponentList::FIRST_VISIBLE_ITEM_INDEX_OFFSET == 296);
  assert!(crate::native::component::gui::AtkComponentList::SCROLL_OFFSET_OFFSET == 300);
  assert!(crate::native::component::gui::AtkComponentList::SCROLL_MAX_INDEX_OFFSET == 304);
  assert!(crate::native::component::gui::AtkComponentList::SELECTED_ITEM_INDEX_OFFSET == 308);
  assert!(crate::native::component::gui::AtkComponentList::HELD_ITEM_INDEX_OFFSET == 312);
  assert!(crate::native::component::gui::AtkComponentList::HOVERED_ITEM_INDEX_OFFSET == 316);
  assert!(crate::native::component::gui::AtkComponentList::UNK140_ITEM_INDEX_OFFSET == 320);
  assert!(crate::native::component::gui::AtkComponentList::UNK144_ITEM_INDEX_OFFSET == 324);
  assert!(crate::native::component::gui::AtkComponentList::DRAG_DROP_ITEM_INDEX_OFFSET == 328);
  assert!(crate::native::component::gui::AtkComponentList::HOVERED_ITEM_COLLISION_NODE_OFFSET == 336);
  assert!(crate::native::component::gui::AtkComponentList::HOVERED_ITEM_INDEX2_OFFSET == 344);
  assert!(crate::native::component::gui::AtkComponentList::UNK15C_OFFSET == 348);
  assert!(crate::native::component::gui::AtkComponentList::HOVERED_ITEM_INDEX3_OFFSET == 352);
  assert!(crate::native::component::gui::AtkComponentList::DRAG_DROP_TYPE_OFFSET == 356);
  assert!(crate::native::component::gui::AtkComponentList::VISIBLE_ROW_COUNT_OFFSET == 360);
  assert!(crate::native::component::gui::AtkComponentList::ROW_STEP_X_OFFSET == 362);
  assert!(crate::native::component::gui::AtkComponentList::ROW_STEP_Y_OFFSET == 364);
  assert!(crate::native::component::gui::AtkComponentList::COLUMN_COUNT_OFFSET == 366);
  assert!(crate::native::component::gui::AtkComponentList::COLUMN_STEP_X_OFFSET == 368);
  assert!(crate::native::component::gui::AtkComponentList::COLUMN_STEP_Y_OFFSET == 370);
  assert!(crate::native::component::gui::AtkComponentList::NUM_VISIBLE_COLUMNS_OFFSET == 372);
  assert!(crate::native::component::gui::AtkComponentList::NUM_VISIBLE_ROWS_OFFSET == 374);
  assert!(crate::native::component::gui::AtkComponentList::NUM_VISIBLE_ITEMS_OFFSET == 376);
  assert!(crate::native::component::gui::AtkComponentList::UNK17A_OFFSET == 378);
  assert!(crate::native::component::gui::AtkComponentList::UNK17C_OFFSET == 380);
  assert!(crate::native::component::gui::AtkComponentList::UNK17E_OFFSET == 382);
  assert!(crate::native::component::gui::AtkComponentList::UNK180_OFFSET == 384);
  assert!(crate::native::component::gui::AtkComponentList::LIST_WIDTH_OFFSET == 386);
  assert!(crate::native::component::gui::AtkComponentList::LIST_HEIGHT_OFFSET == 388);
  assert!(crate::native::component::gui::AtkComponentList::ITEM_WIDTH_OFFSET == 390);
  assert!(crate::native::component::gui::AtkComponentList::ITEM_HEIGHT_OFFSET == 392);
  assert!(crate::native::component::gui::AtkComponentList::BASE_SCROLL_OFFSET_OFFSET == 394);
  assert!(crate::native::component::gui::AtkComponentList::NUM_CATEGORY_RENDERERS_OFFSET == 396);
  assert!(crate::native::component::gui::AtkComponentList::WRAP_OFFSET == 397);
  assert!(crate::native::component::gui::AtkComponentList::UNK18E_OFFSET == 398);
  assert!(crate::native::component::gui::AtkComponentList::MOVE_INPUT_ID_OFFSET == 399);
  assert!(crate::native::component::gui::AtkComponentList::UNK190_INPUT_ID_OFFSET == 400);
  assert!(crate::native::component::gui::AtkComponentList::IS_VERTICAL_SCROLL_OFFSET == 401);
  assert!(crate::native::component::gui::AtkComponentList::UNK192_OFFSET == 402);
  assert!(crate::native::component::gui::AtkComponentList::IS_SCROLL_BAR_ENABLED_OFFSET == 403);
  assert!(crate::native::component::gui::AtkComponentList::IS_SCROLL_SNAPPING_ENABLED_OFFSET == 404);
  assert!(crate::native::component::gui::AtkComponentList::IS_SCROLL_BAR_VISIBLE_OFFSET == 405);
  assert!(crate::native::component::gui::AtkComponentList::IS_DROPPING_DISABLED_OFFSET == 406);
  assert!(crate::native::component::gui::AtkComponentList::IS_ITEM_INTERACTION_ENABLED_OFFSET == 407);
  assert!(crate::native::component::gui::AtkComponentList::UNK198_OFFSET == 408);
  assert!(crate::native::component::gui::AtkComponentList::UNK199_OFFSET == 409);
  assert!(crate::native::component::gui::AtkComponentList::IS_AUTO_RESIZE_HEIGHT_ENABLED_OFFSET == 410);
  assert!(crate::native::component::gui::AtkComponentList::IS_UPDATE_PENDING_OFFSET == 411);
  assert!(crate::native::component::gui::AtkComponentList::IS_SCROLL_REFRESH_PENDING_OFFSET == 412);
  assert!(crate::native::component::gui::AtkComponentList::UNK19D_OFFSET == 413);
  assert!(crate::native::component::gui::AtkComponentList::IS_ITEM_CLICK_ENABLED_OFFSET == 414);
  assert!(crate::native::component::gui::AtkComponentList::UNK19F_OFFSET == 415);
  assert!(crate::native::component::gui::AtkComponentList::IS_INPUT_TOP_BOTTOM_ENABLED_OFFSET == 416);
  assert!(crate::native::component::gui::AtkComponentList::IS_INPUT_MENU_OPTION_ENABLED_OFFSET == 417);
  assert!(crate::native::component::gui::AtkComponentList::UNK1A2_OFFSET == 418);
  assert!(crate::native::component::gui::AtkComponentList::UNK1A3_OFFSET == 419);
  assert!(crate::native::component::gui::AtkComponentList::UNK1A4_OFFSET == 420);
  assert!(crate::native::component::gui::AtkComponentList::UNK1A5_OFFSET == 421);
  assert!(crate::native::component::gui::AtkComponentList::UNK1A6_OFFSET == 422);
  assert!(crate::native::component::gui::AtkComponentList::UNK1A7_OFFSET == 423);
  assert!(crate::native::component::gui::AtkComponentList::IS_CURSOR_NAVIGATION_CROSS_LIST_OFFSET == 424);
  assert!(crate::native::component::gui::AtkComponentList::UNK1A9_OFFSET == 425);
  assert!(crate::native::component::gui::AtkComponentList::UNK1AA_OFFSET == 426);
  assert!(crate::native::component::gui::AtkComponentList::UNK1AB_OFFSET == 427);
  assert!(crate::native::component::gui::AtkComponentList::UNK1AC_OFFSET == 428);
  assert!(crate::native::component::gui::AtkComponentList::UNK1AD_OFFSET == 429);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkComponentListItemPopulator>() == 24);
  assert!(align_of::<crate::native::component::gui::AtkComponentListItemPopulator>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkComponentListItemPopulator,
      event_listener
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkComponentListItemPopulator,
      populate_with_renderer
    ) == 8
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkComponentListItemPopulator, populate) == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkComponentListItemRenderer>() == 424);
  assert!(align_of::<crate::native::component::gui::AtkComponentListItemRenderer>() == 8);
  assert!(crate::native::component::gui::AtkComponentListItemRenderer::ATK_COMPONENT_BUTTON_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentListItemRenderer::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentListItemRenderer::ATK_DRAG_DROP_INTERFACE_OFFSET == 240);
  assert!(crate::native::component::gui::AtkComponentListItemRenderer::ROW_TEMPLATE_NODE_OFFSET == 288);
  assert!(crate::native::component::gui::AtkComponentListItemRenderer::ROW_TEMPLATE_NODE_LIST_OFFSET == 288);
  assert!(crate::native::component::gui::AtkComponentListItemRenderer::POPULATOR_OFFSET == 296);
  assert!(crate::native::component::gui::AtkComponentListItemRenderer::EVENT_NODE_OFFSET == 336);
  assert!(crate::native::component::gui::AtkComponentListItemRenderer::COLLISION_NODE_LIST_OFFSET == 344);
  assert!(crate::native::component::gui::AtkComponentListItemRenderer::DRAG_DROP_COMPONENT_OFFSET == 376);
  assert!(crate::native::component::gui::AtkComponentListItemRenderer::LIST_ITEM_INDEX_OFFSET == 388);
  assert!(crate::native::component::gui::AtkComponentListItemRenderer::ORIGINAL_X_OFFSET == 392);
  assert!(crate::native::component::gui::AtkComponentListItemRenderer::ORIGINAL_Y_OFFSET == 394);
  assert!(crate::native::component::gui::AtkComponentListItemRenderer::ORIGINAL_WIDTH_OFFSET == 396);
  assert!(crate::native::component::gui::AtkComponentListItemRenderer::ORIGINAL_HEIGHT_OFFSET == 398);
  assert!(crate::native::component::gui::AtkComponentListItemRenderer::ORIGINAL_BUTTON_TEXT_HEIGHT_OFFSET == 400);
  assert!(crate::native::component::gui::AtkComponentListItemRenderer::COLLISION_NODE_LIST_COUNT_OFFSET == 404);
  assert!(crate::native::component::gui::AtkComponentListItemRenderer::DRAG_DROP_LIST_ITEM_INDEX_OFFSET == 408);
  assert!(crate::native::component::gui::AtkComponentListItemRenderer::DRAG_DROP_MOUSE_DOWN_POS_X_OFFSET == 412);
  assert!(crate::native::component::gui::AtkComponentListItemRenderer::DRAG_DROP_MOUSE_DOWN_POS_Y_OFFSET == 414);
  assert!(
    crate::native::component::gui::AtkComponentListItemRenderer::UNK1A0_DRAG_DROP_OWNER_NODE_SCREEN_X_OFFSET == 416
  );
  assert!(
    crate::native::component::gui::AtkComponentListItemRenderer::UNK1A2_DRAG_DROP_OWNER_NODE_SCREEN_Y_OFFSET == 418
  );
  assert!(crate::native::component::gui::AtkComponentListItemRenderer::BIT_FIELDS1A4_OFFSET == 420);
  assert!(crate::native::component::gui::AtkComponentListItemRenderer::ROW_TEMPLATE_NODE_COUNT_OFFSET == 420);
  assert!(crate::native::component::gui::AtkComponentListItemRenderer::ROW_TEMPLATE_NODE_COUNT_BYTE_OFFSET == 420);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkComponentMap>() == 1056);
  assert!(align_of::<crate::native::component::gui::AtkComponentMap>() == 8);
  assert!(crate::native::component::gui::AtkComponentMap::ATK_COMPONENT_BASE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentMap::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentMap::MAP_FRAME_IMAGE_OFFSET == 192);
  assert!(crate::native::component::gui::AtkComponentMap::BASE_MAP_IMAGE_OFFSET == 200);
  assert!(crate::native::component::gui::AtkComponentMap::DISCOVERY_PARTS_IMAGE_OFFSET == 208);
  assert!(crate::native::component::gui::AtkComponentMap::PLAYER_CONE_OFFSET == 224);
  assert!(crate::native::component::gui::AtkComponentMap::MARKER_TEMPLATE5_OFFSET == 232);
  assert!(crate::native::component::gui::AtkComponentMap::MARKER_TEMPLATE6_OFFSET == 240);
  assert!(crate::native::component::gui::AtkComponentMap::MARKER_TEMPLATE4_OFFSET == 248);
  assert!(crate::native::component::gui::AtkComponentMap::MARKER_TEMPLATE3_OFFSET == 256);
  assert!(crate::native::component::gui::AtkComponentMap::MARKER_TEMPLATE2_OFFSET == 264);
  assert!(crate::native::component::gui::AtkComponentMap::MARKER_TEMPLATE8_OFFSET == 272);
  assert!(crate::native::component::gui::AtkComponentMap::RESOURCE_RENDERER_MANAGER_OFFSET == 312);
  assert!(crate::native::component::gui::AtkComponentMap::M_DISCOVERY_RENDERER_OFFSET == 592);
  assert!(crate::native::component::gui::AtkComponentMap::DISCOVERY_RENDER_TEXTURE_OFFSET == 616);
  assert!(crate::native::component::gui::AtkComponentMap::DISCOVERY_PARTS_TEXTURE_OFFSET == 784);
  assert!(crate::native::component::gui::AtkComponentMap::MAP_SCALE_OFFSET == 884);
  assert!(crate::native::component::gui::AtkComponentMap::MAP_OFFSET_X_OFFSET == 900);
  assert!(crate::native::component::gui::AtkComponentMap::MAP_OFFSET_Y_OFFSET == 904);
  assert!(crate::native::component::gui::AtkComponentMap::MAP_WIDTH_OFFSET == 908);
  assert!(crate::native::component::gui::AtkComponentMap::MAP_HEIGHT_OFFSET == 912);
  assert!(crate::native::component::gui::AtkComponentMap::NUM_MARKERS_TYPE0_OFFSET == 940);
  assert!(crate::native::component::gui::AtkComponentMap::NUM_MARKERS_TYPE1_OFFSET == 944);
  assert!(crate::native::component::gui::AtkComponentMap::NUM_MARKERS_TYPE2_OFFSET == 948);
  assert!(crate::native::component::gui::AtkComponentMap::NUM_MARKERS_TYPE3_OFFSET == 952);
  assert!(crate::native::component::gui::AtkComponentMap::NUM_MARKERS_TYPE4_OFFSET == 956);
  assert!(crate::native::component::gui::AtkComponentMap::MARKER_NODE_CONTAINER_MEMORY_TYPE0_OFFSET == 960);
  assert!(crate::native::component::gui::AtkComponentMap::MARKER_NODE_CONTAINER_MEMORY_TYPE1_OFFSET == 968);
  assert!(crate::native::component::gui::AtkComponentMap::MARKER_NODE_CONTAINER_MEMORY_TYPE2_OFFSET == 976);
  assert!(crate::native::component::gui::AtkComponentMap::MARKER_NODE_CONTAINER_MEMORY_TYPE3_OFFSET == 984);
  assert!(crate::native::component::gui::AtkComponentMap::MARKER_NODE_CONTAINER_MEMORY_TYPE4_OFFSET == 992);
  assert!(crate::native::component::gui::AtkComponentMap::GRID_OFFSET == 1000);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkComponentMultipurpose>() == 216);
  assert!(align_of::<crate::native::component::gui::AtkComponentMultipurpose>() == 8);
  assert!(crate::native::component::gui::AtkComponentMultipurpose::ATK_COMPONENT_BASE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentMultipurpose::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkComponentNode>() == 208);
  assert!(align_of::<crate::native::component::gui::AtkComponentNode>() == 8);
  assert!(crate::native::component::gui::AtkComponentNode::ATK_RES_NODE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentNode::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentNode::COMPONENT_OFFSET == 192);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkComponentNumericInput>() == 824);
  assert!(align_of::<crate::native::component::gui::AtkComponentNumericInput>() == 8);
  assert!(crate::native::component::gui::AtkComponentNumericInput::ATK_COMPONENT_INPUT_BASE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentNumericInput::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentNumericInput::ATK_TEXT_INPUT_EVENT_INTERFACE_OFFSET == 480);
  assert!(crate::native::component::gui::AtkComponentNumericInput::PLUS_BUTTON_COMPONENT_OFFSET == 488);
  assert!(crate::native::component::gui::AtkComponentNumericInput::MINUS_BUTTON_COMPONENT_OFFSET == 496);
  assert!(crate::native::component::gui::AtkComponentNumericInput::VALUE_OFFSET == 504);
  assert!(crate::native::component::gui::AtkComponentNumericInput::VALUE_BEFORE_INPUT_OFFSET == 508);
  assert!(crate::native::component::gui::AtkComponentNumericInput::DIGITS_OFFSET == 512);
  assert!(crate::native::component::gui::AtkComponentNumericInput::WRAP_VALUE_OFFSET == 516);
  assert!(crate::native::component::gui::AtkComponentNumericInput::ENABLE_TEXT_INPUT_OFFSET == 517);
  assert!(crate::native::component::gui::AtkComponentNumericInput::DEFAULT_TEXT_COLOR_OFFSET == 520);
  assert!(crate::native::component::gui::AtkComponentNumericInput::CURRENT_DIGIT_MULTIPLIER_OFFSET == 524);
  assert!(crate::native::component::gui::AtkComponentNumericInput::ENABLE_OPERATION_GUIDE_OFFSET == 528);
  assert!(crate::native::component::gui::AtkComponentNumericInput::ADD_ZERO_PADDING_OFFSET == 530);
  assert!(crate::native::component::gui::AtkComponentNumericInput::SUFFIX_OFFSET == 536);
  assert!(crate::native::component::gui::AtkComponentNumericInput::FOCUS_COLOR_OFFSET == 544);
  assert!(crate::native::component::gui::AtkComponentNumericInput::HIGHLIGHTED_DIGIT_COLOR_PREFIX_OFFSET == 552);
  assert!(crate::native::component::gui::AtkComponentNumericInput::HIGHLIGHTED_DIGIT_COLOR_SUFFIX_OFFSET == 656);
  assert!(crate::native::component::gui::AtkComponentNumericInput::DATA_OFFSET == 760);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkComponentPortrait>() == 232);
  assert!(align_of::<crate::native::component::gui::AtkComponentPortrait>() == 8);
  assert!(crate::native::component::gui::AtkComponentPortrait::ATK_COMPONENT_BASE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentPortrait::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentPortrait::CHARACTER_IMAGE_NODE_OFFSET == 192);
  assert!(crate::native::component::gui::AtkComponentPortrait::FRAME_IMAGE_NODE_OFFSET == 200);
  assert!(crate::native::component::gui::AtkComponentPortrait::ACCENT_IMAGE_NODE_OFFSET == 208);
  assert!(crate::native::component::gui::AtkComponentPortrait::COLLISION_NODE_OFFSET == 216);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkComponentPreview>() == 216);
  assert!(align_of::<crate::native::component::gui::AtkComponentPreview>() == 8);
  assert!(crate::native::component::gui::AtkComponentPreview::ATK_COMPONENT_BASE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentPreview::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentPreview::DATA_OFFSET == 192);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkComponentRadioButton>() == 248);
  assert!(align_of::<crate::native::component::gui::AtkComponentRadioButton>() == 8);
  assert!(crate::native::component::gui::AtkComponentRadioButton::ATK_COMPONENT_BUTTON_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentRadioButton::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentRadioButton::GROUP_ID_OFFSET == 240);
  assert!(crate::native::component::gui::AtkComponentRadioButton::ALWAYS_FIRE_BUTTON_CLICK_EVENT_OFFSET == 242);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkComponentScrollBar>() == 320);
  assert!(align_of::<crate::native::component::gui::AtkComponentScrollBar>() == 8);
  assert!(crate::native::component::gui::AtkComponentScrollBar::ATK_COMPONENT_BASE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentScrollBar::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentScrollBar::THUMB_NODE_OFFSET == 192);
  assert!(crate::native::component::gui::AtkComponentScrollBar::THUMB_BUTTON_OFFSET == 200);
  assert!(crate::native::component::gui::AtkComponentScrollBar::TRACK_NODE_OFFSET == 208);
  assert!(crate::native::component::gui::AtkComponentScrollBar::TRACK_BUTTON_OFFSET == 216);
  assert!(crate::native::component::gui::AtkComponentScrollBar::ARROW_UP_BUTTON_OFFSET == 224);
  assert!(crate::native::component::gui::AtkComponentScrollBar::ARROW_DOWN_BUTTON_OFFSET == 232);
  assert!(crate::native::component::gui::AtkComponentScrollBar::CONTENT_NODE_OFFSET == 240);
  assert!(crate::native::component::gui::AtkComponentScrollBar::CONTENT_COLLISION_NODE_OFFSET == 248);
  assert!(crate::native::component::gui::AtkComponentScrollBar::FADE_TOP_NODE_OFFSET == 256);
  assert!(crate::native::component::gui::AtkComponentScrollBar::FADE_BOTTOM_NODE_OFFSET == 264);
  assert!(crate::native::component::gui::AtkComponentScrollBar::OWNER_NODE_SCALE_OFFSET == 272);
  assert!(crate::native::component::gui::AtkComponentScrollBar::SCROLL_MAX_POSITION_OFFSET == 276);
  assert!(crate::native::component::gui::AtkComponentScrollBar::SCROLL_POSITION_OFFSET == 280);
  assert!(crate::native::component::gui::AtkComponentScrollBar::PENDING_SCROLL_POSITION_OFFSET == 284);
  assert!(crate::native::component::gui::AtkComponentScrollBar::EMPTY_LENGTH_OFFSET == 288);
  assert!(crate::native::component::gui::AtkComponentScrollBar::THUMB_POSITION_START_OFFSET_OFFSET == 292);
  assert!(crate::native::component::gui::AtkComponentScrollBar::MOUSE_DOWN_SCREEN_POS_OFFSET == 294);
  assert!(crate::native::component::gui::AtkComponentScrollBar::SCROLLBAR_LENGTH_OFFSET == 296);
  assert!(crate::native::component::gui::AtkComponentScrollBar::MIN_THUMB_LENGTH_OFFSET == 298);
  assert!(crate::native::component::gui::AtkComponentScrollBar::MARGIN_OFFSET == 300);
  assert!(crate::native::component::gui::AtkComponentScrollBar::MOUSE_WHEEL_SPEED_OFFSET == 302);
  assert!(crate::native::component::gui::AtkComponentScrollBar::CONTENT_NODE_OFFSET_OFFSET == 304);
  assert!(crate::native::component::gui::AtkComponentScrollBar::CONTENT_NODE_OFF_SCREEN_LENGTH_OFFSET == 306);
  assert!(crate::native::component::gui::AtkComponentScrollBar::IS_VERTICAL_OFFSET == 308);
  assert!(crate::native::component::gui::AtkComponentScrollBar::IS_INPUT_VERTICAL_OFFSET == 309);
  assert!(crate::native::component::gui::AtkComponentScrollBar::IS_THUMB_LENGTH_VERTICAL_OFFSET == 310);
  assert!(crate::native::component::gui::AtkComponentScrollBar::IS_BEING_DRAGGED_OFFSET == 311);
  assert!(crate::native::component::gui::AtkComponentScrollBar::IS_THUMB_LENGTH_FIXED_OFFSET == 312);
  assert!(crate::native::component::gui::AtkComponentScrollBar::IS_SCROLL_DECREMENT_PENDING_OFFSET == 313);
  assert!(crate::native::component::gui::AtkComponentScrollBar::IS_SCROLL_INCREMENT_PENDING_OFFSET == 314);
  assert!(crate::native::component::gui::AtkComponentScrollBar::IS_ACCEPTING_MOUSE_WHEEL_EVENTS_OFFSET == 315);
  assert!(crate::native::component::gui::AtkComponentScrollBar::IS_CONTENT_NODE_TEXT_NODE_OFFSET == 316);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkComponentSlider>() == 256);
  assert!(align_of::<crate::native::component::gui::AtkComponentSlider>() == 8);
  assert!(crate::native::component::gui::AtkComponentSlider::ATK_COMPONENT_BASE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentSlider::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentSlider::MIN_VALUE_OFFSET == 232);
  assert!(crate::native::component::gui::AtkComponentSlider::MAX_VALUE_OFFSET == 236);
  assert!(crate::native::component::gui::AtkComponentSlider::VALUE_OFFSET == 240);
  assert!(crate::native::component::gui::AtkComponentSlider::STEPS_OFFSET == 244);
  assert!(crate::native::component::gui::AtkComponentSlider::OFFSET_L_OFFSET == 248);
  assert!(crate::native::component::gui::AtkComponentSlider::OFFSET_R_OFFSET == 250);
  assert!(crate::native::component::gui::AtkComponentSlider::SLIDER_SIZE_OFFSET == 252);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkComponentTab>() == 360);
  assert!(align_of::<crate::native::component::gui::AtkComponentTab>() == 8);
  assert!(crate::native::component::gui::AtkComponentTab::ATK_COMPONENT_RADIO_BUTTON_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentTab::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentTab::UNK_STRING_OFFSET == 248);
  assert!(crate::native::component::gui::AtkComponentTab::OWNER_NODE_WIDTH_OFFSET == 352);
  assert!(crate::native::component::gui::AtkComponentTab::BUTTON_TEXT_NODE_X_OFFSET == 354);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkComponentTextInput>() == 1544);
  assert!(align_of::<crate::native::component::gui::AtkComponentTextInput>() == 8);
  assert!(crate::native::component::gui::AtkComponentTextInput::ATK_COMPONENT_INPUT_BASE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentTextInput::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentTextInput::ATK_TEXT_INPUT_EVENT_INTERFACE_OFFSET == 480);
  assert!(crate::native::component::gui::AtkComponentTextInput::SOFT_KEYBOARD_INPUT_INTERFACE_OFFSET == 488);
  assert!(crate::native::component::gui::AtkComponentTextInput::COMPONENT_TEXT_DATA_OFFSET == 496);
  assert!(crate::native::component::gui::AtkComponentTextInput::INPUT_SANITIZATION_FLAGS_OFFSET == 620);
  assert!(crate::native::component::gui::AtkComponentTextInput::ATK_HISTORY_INDEX_OFFSET == 626);
  assert!(crate::native::component::gui::AtkComponentTextInput::ENABLED_OFFSET == 632);
  assert!(crate::native::component::gui::AtkComponentTextInput::ENABLE_TAB_CALLBACK_OFFSET == 637);
  assert!(crate::native::component::gui::AtkComponentTextInput::ENABLE_FOCUS_SOUNDS_OFFSET == 638);
  assert!(crate::native::component::gui::AtkComponentTextInput::UNK_TEXT01_OFFSET == 648);
  assert!(crate::native::component::gui::AtkComponentTextInput::UNK_TEXT02_OFFSET == 752);
  assert!(crate::native::component::gui::AtkComponentTextInput::AVAILABLE_LINES_OFFSET == 856);
  assert!(crate::native::component::gui::AtkComponentTextInput::AVAILABLE_LINES_TEXT_NODE_OFFSET == 960);
  assert!(crate::native::component::gui::AtkComponentTextInput::AVAILABLE_CHARS_TEXT_NODE_OFFSET == 968);
  assert!(crate::native::component::gui::AtkComponentTextInput::CONTAINING_ADDON2_OFFSET == 976);
  assert!(crate::native::component::gui::AtkComponentTextInput::AUTO_TRANSLATE_MENU_NODE_OFFSET == 984);
  assert!(crate::native::component::gui::AtkComponentTextInput::COMPLETION_OFFSET_OFFSET == 992);
  assert!(crate::native::component::gui::AtkComponentTextInput::_AUTO_TRANSLATE_MENU_BUTTONS_OFFSET == 1000);
  assert!(crate::native::component::gui::AtkComponentTextInput::AUTO_TRANSLATE_MENU_PAGE_INFO_TEXT_NODE_OFFSET == 1072);
  assert!(crate::native::component::gui::AtkComponentTextInput::AUTO_TRANSLATE_MENU_BACKGROUND_OFFSET == 1080);
  assert!(
    crate::native::component::gui::AtkComponentTextInput::HIGHLIGHTED_AUTO_TRANSLATE_OPTION_COLOR_PREFIX_OFFSET == 1112
  );
  assert!(
    crate::native::component::gui::AtkComponentTextInput::HIGHLIGHTED_AUTO_TRANSLATE_OPTION_COLOR_SUFFIX_OFFSET == 1216
  );
  assert!(crate::native::component::gui::AtkComponentTextInput::HANDLER_VALUES_OFFSET == 1328);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkComponentTextNineGrid>() == 232);
  assert!(align_of::<crate::native::component::gui::AtkComponentTextNineGrid>() == 8);
  assert!(crate::native::component::gui::AtkComponentTextNineGrid::ATK_COMPONENT_BASE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentTextNineGrid::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentTextNineGrid::ATK_TEXT_NODE_OFFSET == 192);
  assert!(crate::native::component::gui::AtkComponentTextNineGrid::PARENT_NODE_OFFSET == 200);
  assert!(crate::native::component::gui::AtkComponentTextNineGrid::OWNER_X_OFFSET == 208);
  assert!(crate::native::component::gui::AtkComponentTextNineGrid::FLAGS_OFFSET == 212);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkComponentTreeList>() == 560);
  assert!(align_of::<crate::native::component::gui::AtkComponentTreeList>() == 8);
  assert!(crate::native::component::gui::AtkComponentTreeList::ATK_COMPONENT_LIST_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentTreeList::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentTreeList::ITEMS_OFFSET == 432);
  assert!(crate::native::component::gui::AtkComponentTreeList::VISIBLE_ITEM_HEIGHT_OFFSET == 484);
  assert!(crate::native::component::gui::AtkComponentTreeList::MAX_SCROLL_POSITION_OFFSET == 488);
  assert!(crate::native::component::gui::AtkComponentTreeList::ITEM_COUNT_OFFSET == 492);
  assert!(crate::native::component::gui::AtkComponentTreeList::VISIBLE_ITEM_COUNT_OFFSET == 496);
  assert!(crate::native::component::gui::AtkComponentTreeList::LAYOUT_REFRESH_PENDING_OFFSET == 548);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkComponentTreeListItem>() == 72);
  assert!(align_of::<crate::native::component::gui::AtkComponentTreeListItem>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkComponentTreeListItem, u_int_values) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkComponentTreeListItem, string_values) == 24);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkComponentTreeListItem, renderer) == 48);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkComponentTreeListItem, unk38) == 56);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkComponentTreeListItem, height) == 64);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkComponentTreeListItem, state) == 66);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkComponentTreeListItem, type_) == 67);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkComponentTreeListItem, depth) == 68);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkComponentTreeListItem, is_hidden) == 69);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkComponentWindow>() == 264);
  assert!(align_of::<crate::native::component::gui::AtkComponentWindow>() == 8);
  assert!(crate::native::component::gui::AtkComponentWindow::ATK_COMPONENT_BASE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentWindow::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentWindow::OWNER_UNIT_BASE_OFFSET == 192);
  assert!(crate::native::component::gui::AtkComponentWindow::_NODE_IDS_OFFSET == 200);
  assert!(crate::native::component::gui::AtkComponentWindow::WINDOW_COLLISION_NODE_OFFSET == 232);
  assert!(crate::native::component::gui::AtkComponentWindow::TITLE_BAR_COLLISION_NODE_OFFSET == 240);
  assert!(crate::native::component::gui::AtkComponentWindow::TITLE_TEXT_ID_OFFSET == 248);
  assert!(crate::native::component::gui::AtkComponentWindow::SUBTITLE_TEXT_ID_OFFSET == 252);
  assert!(crate::native::component::gui::AtkComponentWindow::SUBTITLE_OFFSET_X_OFFSET == 256);
  assert!(crate::native::component::gui::AtkComponentWindow::SHOW_FLAGS_OFFSET == 260);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkComponentXBMContentStageEventMap>() == 2408);
  assert!(align_of::<crate::native::component::gui::AtkComponentXBMContentStageEventMap>() == 8);
  assert!(crate::native::component::gui::AtkComponentXBMContentStageEventMap::ATK_COMPONENT_BASE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentXBMContentStageEventMap::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentXBMContentStageEventMap::_ENTRIES_OFFSET == 192);
  assert!(crate::native::component::gui::AtkComponentXBMContentStageEventMap::GRID_SIZE_OFFSET == 2352);
  assert!(crate::native::component::gui::AtkComponentXBMContentStageEventMap::GRID_HALF_SIZE_OFFSET == 2354);
  assert!(
    crate::native::component::gui::AtkComponentXBMContentStageEventMap::XBM_CONTENT_STAGE_EVENT_MAP_ROW_ID_OFFSET ==
      2356
  );
  assert!(crate::native::component::gui::AtkComponentXBMContentStageEventMap::LOAD_STATE_OFFSET == 2360);
  assert!(
    crate::native::component::gui::AtkComponentXBMContentStageEventMap::CURRENT_EVENT_MARKER_COMPONENT_OFFSET == 2368
  );
  assert!(crate::native::component::gui::AtkComponentXBMContentStageEventMap::EVENT_MAP_ENTRIES_OFFSET == 2376);
  assert!(crate::native::component::gui::AtkComponentXBMContentStageEventMap::EVENT_MAP_ENTRY_CAPACITY_OFFSET == 2384);
  assert!(crate::native::component::gui::AtkComponentXBMContentStageEventMap::EVENT_MAP_ENTRY_COUNT_OFFSET == 2392);
  assert!(crate::native::component::gui::AtkComponentXBMContentStageEventMap::CURRENT_EVENT_INDEX_OFFSET == 2393);
  assert!(crate::native::component::gui::AtkComponentXBMContentStageEventMap::IS_EVENT_MAP_LOADED_OFFSET == 2394);
  assert!(crate::native::component::gui::AtkComponentXBMContentStageEventMap::SHOULD_RELOAD_EVENT_MAP_OFFSET == 2395);
  assert!(crate::native::component::gui::AtkComponentXBMContentStageEventMap::IS_EVENT_MAP_LOADING_OFFSET == 2396);
  assert!(crate::native::component::gui::AtkComponentXBMContentStageEventMap::USE_EVENT_HANDLER_STATE_OFFSET == 2397);
  assert!(crate::native::component::gui::AtkComponentXBMContentStageEventMap::SHEET_WAITER_OFFSET == 2400);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkComponentXBMItem>() == 552);
  assert!(align_of::<crate::native::component::gui::AtkComponentXBMItem>() == 8);
  assert!(crate::native::component::gui::AtkComponentXBMItem::ATK_COMPONENT_BASE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentXBMItem::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkComponentXBMItem::ICON_COMPONENT_OFFSET == 192);
  assert!(crate::native::component::gui::AtkComponentXBMItem::NAME_TEXT_NODE_OFFSET == 200);
  assert!(crate::native::component::gui::AtkComponentXBMItem::TYPE_TEXT_NODE_OFFSET == 208);
  assert!(crate::native::component::gui::AtkComponentXBMItem::DESCRIPTION_TEXT_NODE_OFFSET == 216);
  assert!(crate::native::component::gui::AtkComponentXBMItem::NAME_TEXT_OFFSET == 224);
  assert!(crate::native::component::gui::AtkComponentXBMItem::TYPE_TEXT_OFFSET == 328);
  assert!(crate::native::component::gui::AtkComponentXBMItem::DESCRIPTION_TEXT_OFFSET == 432);
  assert!(crate::native::component::gui::AtkComponentXBMItem::XBM_ITEM_ID_OFFSET == 536);
  assert!(crate::native::component::gui::AtkComponentXBMItem::ORIGINAL_DESCRIPTION_HEIGHT_OFFSET == 540);
  assert!(crate::native::component::gui::AtkComponentXBMItem::SHOW_POSSESSION_COUNT_OFFSET == 542);
  assert!(crate::native::component::gui::AtkComponentXBMItem::RESIZE_DESCRIPTION_TO_TEXT_OFFSET == 543);
  assert!(crate::native::component::gui::AtkComponentXBMItem::IS_ITEM_LOADED_OFFSET == 544);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkContext>() == 256);
  assert!(align_of::<crate::native::component::gui::AtkContext>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkCounterNode>() == 320);
  assert!(align_of::<crate::native::component::gui::AtkCounterNode>() == 8);
  assert!(crate::native::component::gui::AtkCounterNode::ATK_RES_NODE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkCounterNode::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkCounterNode::PARTS_LIST_OFFSET == 192);
  assert!(crate::native::component::gui::AtkCounterNode::PART_ID_OFFSET == 200);
  assert!(crate::native::component::gui::AtkCounterNode::NUMBER_WIDTH_OFFSET == 204);
  assert!(crate::native::component::gui::AtkCounterNode::COMMA_WIDTH_OFFSET == 205);
  assert!(crate::native::component::gui::AtkCounterNode::SPACE_WIDTH_OFFSET == 206);
  assert!(crate::native::component::gui::AtkCounterNode::TEXT_ALIGN_OFFSET == 208);
  assert!(crate::native::component::gui::AtkCounterNode::COUNTER_WIDTH_OFFSET == 212);
  assert!(crate::native::component::gui::AtkCounterNode::NODE_TEXT_OFFSET == 216);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkCrestManager>() == 72);
  assert!(align_of::<crate::native::component::gui::AtkCrestManager>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkCrestManager, atk_crest_factory) == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkCrestManager, atk_crest_color_pallete) == 16);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkCrestManager, atk_crest_base_pallete) == 24);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkCrestManager, texture_version) == 64);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkCursor>() == 32);
  assert!(align_of::<crate::native::component::gui::AtkCursor>() == 1);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkCursor, should_auto_hide) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkCursor, is_auto_hidden) == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkCursor, type_) == 12);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkCursor, is_visible) == 26);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkCursorNavigationInfo>() == 9);
  assert!(align_of::<crate::native::component::gui::AtkCursorNavigationInfo>() == 1);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkCursorNavigationInfo, index) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkCursorNavigationInfo, up_index) == 1);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkCursorNavigationInfo, down_index) == 2);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkCursorNavigationInfo, left_index) == 3);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkCursorNavigationInfo, right_index) == 4);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkCursorNavigationInfo, cursor_type) == 5);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkCursorNavigationInfo, offset_x) == 6);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkCursorNavigationInfo, offset_y) == 7);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkCursorNavigationInfo, navigation_mode) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkDialogue>() == 56);
  assert!(align_of::<crate::native::component::gui::AtkDialogue>() == 8);
  assert!(crate::native::component::gui::AtkDialogue::ATK_EVENT_LISTENER_OFFSET == 0);
  assert!(crate::native::component::gui::AtkDialogue::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkDialogue::UNK_ATK_VALUE_OFFSET == 8);
  assert!(crate::native::component::gui::AtkDialogue::ATK_STAGE_OFFSET == 24);
  assert!(crate::native::component::gui::AtkDialogue::UNK_ATK_UNIT_BASE_OFFSET == 32);
  assert!(crate::native::component::gui::AtkDialogue::UNK34_OFFSET == 52);
  assert!(crate::native::component::gui::AtkDialogue::UNK35_OFFSET == 53);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkDragDropInterface>() == 48);
  assert!(align_of::<crate::native::component::gui::AtkDragDropInterface>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkDragDropInterface, virtual_table) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkDragDropInterface, component_node) == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkDragDropInterface, active_node) == 16);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkDragDropInterface, fly_back_data) == 24);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkDragDropInterface, drag_start_x) == 32);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkDragDropInterface, drag_start_y) == 34);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkDragDropInterface, drag_drop_type) == 36);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkDragDropInterface,
      drag_drop_reference_index
    ) == 40
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkDragDropInterface, is_active) == 42);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkDragDropInterface,
      drag_drop_sound_effect_suppression
    ) == 43
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkDragDropManager>() == 200);
  assert!(align_of::<crate::native::component::gui::AtkDragDropManager>() == 8);
  assert!(crate::native::component::gui::AtkDragDropManager::ATK_EVENT_LISTENER_OFFSET == 0);
  assert!(crate::native::component::gui::AtkDragDropManager::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkDragDropManager::PAYLOAD_CONTAINER_OFFSET == 8);
  assert!(crate::native::component::gui::AtkDragDropManager::ATK_STAGE_OFFSET == 144);
  assert!(crate::native::component::gui::AtkDragDropManager::DRAG_DROP1_OFFSET == 152);
  assert!(crate::native::component::gui::AtkDragDropManager::DRAG_DROP2_OFFSET == 160);
  assert!(crate::native::component::gui::AtkDragDropManager::DRAG_DROP_S_OFFSET == 168);
  assert!(crate::native::component::gui::AtkDragDropManager::DRAG_DROP_TYPE_MASK_GETTER_OFFSET == 176);
  assert!(crate::native::component::gui::AtkDragDropManager::DRAG_START_X_OFFSET == 184);
  assert!(crate::native::component::gui::AtkDragDropManager::DRAG_START_Y_OFFSET == 186);
  assert!(crate::native::component::gui::AtkDragDropManager::IS_DRAGGING_OFFSET == 188);
  assert!(crate::native::component::gui::AtkDragDropManager::RECLICK_TO_DROP_OFFSET == 189);
  assert!(crate::native::component::gui::AtkDragDropManager::MOUSE_MOVED_OFFSET == 190);
  assert!(crate::native::component::gui::AtkDragDropManager::IS_NOT_DISCARDING_OFFSET == 191);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkDragDropPayloadContainer>() == 136);
  assert!(align_of::<crate::native::component::gui::AtkDragDropPayloadContainer>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkDragDropPayloadContainer, int1) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkDragDropPayloadContainer, int2) == 4);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkDragDropPayloadContainer, unk8) == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkDragDropPayloadContainer, atk_value) == 16);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkDragDropPayloadContainer, text) == 24);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkDragDropPayloadContainer, flags) == 128);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkEvent>() == 48);
  assert!(align_of::<crate::native::component::gui::AtkEvent>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkEvent, node) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkEvent, target) == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkEvent, listener) == 16);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkEvent, param) == 24);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkEvent, next_event) == 32);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkEvent, state) == 40);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkEventData>() == 40);
  assert!(align_of::<crate::native::component::gui::AtkEventData>() == 8);
  assert!(crate::native::component::gui::AtkEventData::ADDON_CONTROL_DATA_OFFSET == 0);
  assert!(crate::native::component::gui::AtkEventData::DRAG_DROP_DATA_OFFSET == 0);
  assert!(crate::native::component::gui::AtkEventData::FOCUS_DATA_OFFSET == 0);
  assert!(crate::native::component::gui::AtkEventData::INPUT_DATA_OFFSET == 0);
  assert!(crate::native::component::gui::AtkEventData::LINK_DATA_OFFSET == 0);
  assert!(crate::native::component::gui::AtkEventData::LIST_ITEM_DATA_OFFSET == 0);
  assert!(crate::native::component::gui::AtkEventData::MOUSE_DATA_OFFSET == 0);
  assert!(crate::native::component::gui::AtkEventData::RAW_INPUT_DATA_OFFSET == 0);
  assert!(crate::native::component::gui::AtkEventData::TIMELINE_DATA_OFFSET == 0);
  assert!(crate::native::component::gui::AtkEventData::VALUE_DATA_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkEventDispatcher>() == 40);
  assert!(align_of::<crate::native::component::gui::AtkEventDispatcher>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkEventDispatcher, atk_event_manager) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkEventDispatcher, events) == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkEventDispatcher, unk20) == 32);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkEventListener>() == 8);
  assert!(align_of::<crate::native::component::gui::AtkEventListener>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkEventListener, virtual_table) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkEventManager>() == 8);
  assert!(align_of::<crate::native::component::gui::AtkEventManager>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkEventManager, event) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkEventState>() == 4);
  assert!(align_of::<crate::native::component::gui::AtkEventState>() == 1);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkEventState, event_type) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkEventState, return_flags) == 1);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkEventState, state_flags) == 2);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkEventState, unk_flags3) == 3);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkEventTarget>() == 8);
  assert!(align_of::<crate::native::component::gui::AtkEventTarget>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkEventTarget, virtual_table) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkExternalInterface>() == 8);
  assert!(align_of::<crate::native::component::gui::AtkExternalInterface>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkExternalInterface, virtual_table) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkFontAnalyzer>() == 2432);
  assert!(align_of::<crate::native::component::gui::AtkFontAnalyzer>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkFontAnalyzer, atk_font_analyzer_count) == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkFontAnalyzer,
      atk_font_analyzer_draw_size
    ) == 120
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkFontAnalyzer,
      atk_font_analyzer_search_position
    ) == 1592
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkFontAnalyzer,
      atk_font_analyzer_crlf_count
    ) == 1776
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkFontAnalyzer,
      atk_font_analyzer_crlf_search
    ) == 1880
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkFontAnalyzer,
      atk_font_analyzer_build_link
    ) == 1992
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkFontAnalyzer,
      atk_font_analyzer_create_cache
    ) == 2176
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkFontAnalyzer,
      atk_font_analyzer_check_string_only_num_symbol
    ) == 2288
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkFontAnalyzer,
      atk_font_analyzer_functor
    ) == 2392
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkFontAnalyzer,
      atk_font_analyzer_functor_select
    ) == 2400
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkFontAnalyzerBase>() == 96);
  assert!(align_of::<crate::native::component::gui::AtkFontAnalyzerBase>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkFontAnalyzerBase, font_set) == 56);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkFontAnalyzerBase, font) == 64);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkFontAnalyzerBuildLink>() == 184);
  assert!(align_of::<crate::native::component::gui::AtkFontAnalyzerBuildLink>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkFontAnalyzerBuildLink,
      atk_font_analyzer_base
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkFontAnalyzerCRLFCount>() == 104);
  assert!(align_of::<crate::native::component::gui::AtkFontAnalyzerCRLFCount>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkFontAnalyzerCRLFCount,
      atk_font_analyzer_base
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkFontAnalyzerCRLFSearch>() == 112);
  assert!(align_of::<crate::native::component::gui::AtkFontAnalyzerCRLFSearch>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkFontAnalyzerCRLFSearch,
      atk_font_analyzer_base
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkFontAnalyzerCheckStringOnlyNumSymbol>() == 104);
  assert!(align_of::<crate::native::component::gui::AtkFontAnalyzerCheckStringOnlyNumSymbol>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkFontAnalyzerCheckStringOnlyNumSymbol,
      atk_font_analyzer_base
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkFontAnalyzerCount>() == 112);
  assert!(align_of::<crate::native::component::gui::AtkFontAnalyzerCount>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkFontAnalyzerCount,
      atk_font_analyzer_base
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkFontAnalyzerCreateCache>() == 112);
  assert!(align_of::<crate::native::component::gui::AtkFontAnalyzerCreateCache>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkFontAnalyzerCreateCache,
      atk_font_analyzer_base
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkFontAnalyzerDrawSize>() == 160);
  assert!(align_of::<crate::native::component::gui::AtkFontAnalyzerDrawSize>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkFontAnalyzerDrawSize,
      atk_font_analyzer_base
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkFontAnalyzerFunctor>() == 8);
  assert!(align_of::<crate::native::component::gui::AtkFontAnalyzerFunctor>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkFontAnalyzerFunctorSelect>() == 16);
  assert!(align_of::<crate::native::component::gui::AtkFontAnalyzerFunctorSelect>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkFontAnalyzerRenderCount>() == 304);
  assert!(align_of::<crate::native::component::gui::AtkFontAnalyzerRenderCount>() == 8);
  assert!(crate::native::component::gui::AtkFontAnalyzerRenderCount::ATK_FONT_ANALYZER_BASE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkFontAnalyzerRenderCount::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkFontAnalyzerRenderer>() == 1312);
  assert!(align_of::<crate::native::component::gui::AtkFontAnalyzerRenderer>() == 8);
  assert!(crate::native::component::gui::AtkFontAnalyzerRenderer::ATK_FONT_ANALYZER_BASE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkFontAnalyzerRenderer::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkFontAnalyzerRenderer::ATK_FONT_ANALYZER_RENDER_COUNT_OFFSET == 304);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkFontAnalyzerSearchPosition>() == 184);
  assert!(align_of::<crate::native::component::gui::AtkFontAnalyzerSearchPosition>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkFontAnalyzerSearchPosition,
      atk_font_analyzer_base
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkFontAnalyzerState>() == 352);
  assert!(align_of::<crate::native::component::gui::AtkFontAnalyzerState>() == 4);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkFontAnalyzerState, flags) == 56);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkFontCodeModule>() == 5504);
  assert!(align_of::<crate::native::component::gui::AtkFontCodeModule>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkFontCodeModule, macro_decoder) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkFontCodeModule, excel_module) == 96);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkFontCodeModule, max_units) == 336);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkFontCodeModule, used_units) == 340);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkFontCodeModule, consumed_units) == 5496);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkFontManager>() == 144);
  assert!(align_of::<crate::native::component::gui::AtkFontManager>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkFontManager, font_sets) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkFontManager, fonts) == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkFontManager, font_count) == 16);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkFontManager, gfd) == 24);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkFontManager, atk_font_code_module) == 32);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkFontManager, text_checker) == 40);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkFontManager,
      atk_texture_resource_manager
    ) == 48
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkFontManager, atk_font_analyzer) == 56);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkFontManager, icon2_remap_table) == 64);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkFontManager, setup_state) == 80);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkGrid>() == 56);
  assert!(align_of::<crate::native::component::gui::AtkGrid>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkGroupManager>() == 40);
  assert!(align_of::<crate::native::component::gui::AtkGroupManager>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkImageNode>() == 208);
  assert!(align_of::<crate::native::component::gui::AtkImageNode>() == 8);
  assert!(crate::native::component::gui::AtkImageNode::ATK_RES_NODE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkImageNode::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkImageNode::PARTS_LIST_OFFSET == 192);
  assert!(crate::native::component::gui::AtkImageNode::PART_ID_OFFSET == 200);
  assert!(crate::native::component::gui::AtkImageNode::WRAP_MODE_OFFSET == 202);
  assert!(crate::native::component::gui::AtkImageNode::FLAGS_OFFSET == 203);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkInputData>() == 2512);
  assert!(align_of::<crate::native::component::gui::AtkInputData>() == 8);
  assert!(crate::native::component::gui::AtkInputData::INPUT_DATA_OFFSET == 0);
  assert!(crate::native::component::gui::AtkInputData::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkInputManager>() == 6304);
  assert!(align_of::<crate::native::component::gui::AtkInputManager>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkInputManager, text_input) == 0);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkInputManager,
      _saved_mouse_clicks_collision_nodes
    ) == 8
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkInputManager, _saved_mouse_clicks) == 64);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkInputManager, _focus_list) == 128);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkInputManager, focused_node) == 6272);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkInputManager, focus_list_index) == 6292);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkInputManager, is_text_input_active) == 6294);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkManagedInterface>() == 8);
  assert!(align_of::<crate::native::component::gui::AtkManagedInterface>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkManagedInterface, virtual_table) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkMessageBoxManager>() == 144);
  assert!(align_of::<crate::native::component::gui::AtkMessageBoxManager>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkMessageBoxManager, dialogue_wrapper) == 88);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkMessageBoxManager, error_sheet) == 96);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkMessageBoxManager, ok_text) == 104);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkMessageBoxManager, cancel_text) == 112);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkMessageBoxManager, yes_text) == 120);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkMessageBoxManager, no_text) == 128);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkMessageBoxManager, unk88) == 136);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkMessageBoxManager, unk89) == 137);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkMessageBoxManager, unk8a) == 138);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkModule>() == 33520);
  assert!(align_of::<crate::native::component::gui::AtkModule>() == 8);
  assert!(crate::native::component::gui::AtkModule::ATK_MODULE_INTERFACE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkModule::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkModule::ATK_EXTERNAL_INTERFACE_OFFSET == 8);
  assert!(crate::native::component::gui::AtkModule::TEXT_SERVICE_EVENT_OFFSET == 16);
  assert!(crate::native::component::gui::AtkModule::ADDON_SHEET_OFFSET == 32);
  assert!(crate::native::component::gui::AtkModule::ATK_STAGE_OFFSET == 296);
  assert!(crate::native::component::gui::AtkModule::ATK_SERVER_OFFSET == 304);
  assert!(crate::native::component::gui::AtkModule::ATK_FONT_MANAGER_OFFSET == 464);
  assert!(crate::native::component::gui::AtkModule::ATK_TEXTURE_RESOURCE_MANAGER_OFFSET == 616);
  assert!(crate::native::component::gui::AtkModule::ATK_UNIT_MANAGER_OFFSET == 704);
  assert!(crate::native::component::gui::AtkModule::ATK_INPUT_MANAGER_OFFSET == 712);
  assert!(crate::native::component::gui::AtkModule::ATK_COLLISION_MANAGER_OFFSET == 7016);
  assert!(crate::native::component::gui::AtkModule::ATK_ARRAY_DATA_HOLDER_OFFSET == 7080);
  assert!(crate::native::component::gui::AtkModule::ATK_TIMER_HOLDER_OFFSET == 7160);
  assert!(crate::native::component::gui::AtkModule::ATK_SIMPLE_TWEEN_HOLDER_OFFSET == 7192);
  assert!(crate::native::component::gui::AtkModule::ATK_CREST_MANAGER_OFFSET == 23584);
  assert!(crate::native::component::gui::AtkModule::ATK_UI_COLOR_HOLDER_OFFSET == 23656);
  assert!(crate::native::component::gui::AtkModule::ATK_FONT_CODE_MODULE_OFFSET == 23832);
  assert!(crate::native::component::gui::AtkModule::CALLBACK_HANDLER_FUNCTIONS_OFFSET == 29336);
  assert!(crate::native::component::gui::AtkModule::UI_MODULE_EVENT_OFFSET == 29360);
  assert!(crate::native::component::gui::AtkModule::ADDON_CALLBACK_MAPPING_OFFSET == 29368);
  assert!(crate::native::component::gui::AtkModule::ATK_MESSAGE_BOX_MANAGER_OFFSET == 29384);
  assert!(crate::native::component::gui::AtkModule::TEXT_SERVICE_OFFSET == 29392);
  assert!(crate::native::component::gui::AtkModule::TEXT_INPUT_OFFSET == 29440);
  assert!(crate::native::component::gui::AtkModule::UNK7FE8_OFFSET == 32752);
  assert!(crate::native::component::gui::AtkModule::UNK8050_OFFSET == 32856);
  assert!(crate::native::component::gui::AtkModule::UNK80B8_OFFSET == 32960);
  assert!(crate::native::component::gui::AtkModule::UNK8120_OFFSET == 33064);
  assert!(crate::native::component::gui::AtkModule::SOFT_KEYBOARD_DEVICE_OFFSET == 33176);
  assert!(crate::native::component::gui::AtkModule::_CURRENT_UI_SCENE_OFFSET == 33456);
  assert!(crate::native::component::gui::AtkModule::_LOADING_UI_SCENE_OFFSET == 33472);
  assert!(crate::native::component::gui::AtkModule::SCREEN_WIDTH_OFFSET == 33496);
  assert!(crate::native::component::gui::AtkModule::SCREEN_HEIGHT_OFFSET == 33498);
  assert!(crate::native::component::gui::AtkModule::ENABLE_UI_DRAW_OFFSET == 33500);
  assert!(crate::native::component::gui::AtkModule::ENABLE_UI_INPUT_OFFSET == 33504);
  assert!(crate::native::component::gui::AtkModule::IS_HUD_INITIALIZED_OFFSET == 33505);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkModuleEvent>() == 8);
  assert!(align_of::<crate::native::component::gui::AtkModuleEvent>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkModuleEvent, virtual_table) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkModuleInterface>() == 8);
  assert!(align_of::<crate::native::component::gui::AtkModuleInterface>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkModuleInterface, virtual_table) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkNineGridNode>() == 224);
  assert!(align_of::<crate::native::component::gui::AtkNineGridNode>() == 8);
  assert!(crate::native::component::gui::AtkNineGridNode::ATK_RES_NODE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkNineGridNode::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkNineGridNode::PARTS_LIST_OFFSET == 192);
  assert!(crate::native::component::gui::AtkNineGridNode::PART_ID_OFFSET == 200);
  assert!(crate::native::component::gui::AtkNineGridNode::TOP_OFFSET_OFFSET == 204);
  assert!(crate::native::component::gui::AtkNineGridNode::BOTTOM_OFFSET_OFFSET == 206);
  assert!(crate::native::component::gui::AtkNineGridNode::LEFT_OFFSET_OFFSET == 208);
  assert!(crate::native::component::gui::AtkNineGridNode::RIGHT_OFFSET_OFFSET == 210);
  assert!(crate::native::component::gui::AtkNineGridNode::BLEND_MODE_OFFSET == 212);
  assert!(crate::native::component::gui::AtkNineGridNode::PARTS_TYPE_RENDER_TYPE_OFFSET == 216);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkRenderTexture>() == 24);
  assert!(align_of::<crate::native::component::gui::AtkRenderTexture>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkRenderTexture, texture) == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkRenderTexture, texture_scale) == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkResNode>() == 192);
  assert!(align_of::<crate::native::component::gui::AtkResNode>() == 8);
  assert!(crate::native::component::gui::AtkResNode::ATK_EVENT_TARGET_OFFSET == 0);
  assert!(crate::native::component::gui::AtkResNode::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkResNode::NODE_ID_OFFSET == 8);
  assert!(crate::native::component::gui::AtkResNode::TIMELINE_OFFSET == 16);
  assert!(crate::native::component::gui::AtkResNode::ATK_EVENT_MANAGER_OFFSET == 24);
  assert!(crate::native::component::gui::AtkResNode::PARENT_NODE_OFFSET == 32);
  assert!(crate::native::component::gui::AtkResNode::PREV_SIBLING_NODE_OFFSET == 40);
  assert!(crate::native::component::gui::AtkResNode::NEXT_SIBLING_NODE_OFFSET == 48);
  assert!(crate::native::component::gui::AtkResNode::CHILD_NODE_OFFSET == 56);
  assert!(crate::native::component::gui::AtkResNode::TYPE__OFFSET == 64);
  assert!(crate::native::component::gui::AtkResNode::CHILD_COUNT_OFFSET == 66);
  assert!(crate::native::component::gui::AtkResNode::X_OFFSET == 68);
  assert!(crate::native::component::gui::AtkResNode::Y_OFFSET == 72);
  assert!(crate::native::component::gui::AtkResNode::SCALE_X_OFFSET == 76);
  assert!(crate::native::component::gui::AtkResNode::SCALE_Y_OFFSET == 80);
  assert!(crate::native::component::gui::AtkResNode::ROTATION_OFFSET == 84);
  assert!(crate::native::component::gui::AtkResNode::TRANSFORM_OFFSET == 96);
  assert!(crate::native::component::gui::AtkResNode::SCREEN_X_OFFSET == 112);
  assert!(crate::native::component::gui::AtkResNode::SCREEN_Y_OFFSET == 116);
  assert!(crate::native::component::gui::AtkResNode::COLOR_OFFSET == 128);
  assert!(crate::native::component::gui::AtkResNode::DEPTH_OFFSET == 132);
  assert!(crate::native::component::gui::AtkResNode::DEPTH_2_OFFSET == 136);
  assert!(crate::native::component::gui::AtkResNode::ADD_RED_OFFSET == 140);
  assert!(crate::native::component::gui::AtkResNode::ADD_GREEN_OFFSET == 142);
  assert!(crate::native::component::gui::AtkResNode::ADD_BLUE_OFFSET == 144);
  assert!(crate::native::component::gui::AtkResNode::ADD_RED_2_OFFSET == 146);
  assert!(crate::native::component::gui::AtkResNode::ADD_GREEN_2_OFFSET == 148);
  assert!(crate::native::component::gui::AtkResNode::ADD_BLUE_2_OFFSET == 150);
  assert!(crate::native::component::gui::AtkResNode::MULTIPLY_RED_OFFSET == 152);
  assert!(crate::native::component::gui::AtkResNode::MULTIPLY_GREEN_OFFSET == 153);
  assert!(crate::native::component::gui::AtkResNode::MULTIPLY_BLUE_OFFSET == 154);
  assert!(crate::native::component::gui::AtkResNode::MULTIPLY_RED_2_OFFSET == 155);
  assert!(crate::native::component::gui::AtkResNode::MULTIPLY_GREEN_2_OFFSET == 156);
  assert!(crate::native::component::gui::AtkResNode::MULTIPLY_BLUE_2_OFFSET == 157);
  assert!(crate::native::component::gui::AtkResNode::ALPHA_2_OFFSET == 158);
  assert!(crate::native::component::gui::AtkResNode::UNK_BYTE_1_OFFSET == 159);
  assert!(crate::native::component::gui::AtkResNode::WIDTH_OFFSET == 160);
  assert!(crate::native::component::gui::AtkResNode::HEIGHT_OFFSET == 162);
  assert!(crate::native::component::gui::AtkResNode::ORIGIN_X_OFFSET == 164);
  assert!(crate::native::component::gui::AtkResNode::ORIGIN_Y_OFFSET == 168);
  assert!(crate::native::component::gui::AtkResNode::PRIORITY_OFFSET == 172);
  assert!(crate::native::component::gui::AtkResNode::NODE_FLAGS_OFFSET == 174);
  assert!(crate::native::component::gui::AtkResNode::DRAW_FLAGS_OFFSET == 176);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkResourceRendererManager>() == 280);
  assert!(align_of::<crate::native::component::gui::AtkResourceRendererManager>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkServer>() == 34432);
  assert!(align_of::<crate::native::component::gui::AtkServer>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, virtual_table) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, primitive_uivs_resource) == 16);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, _primitive_uivs_resource_2) == 24);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, _primitive_uivs_resource_3) == 32);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, _primitive_uivs_resource_4) == 40);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, font_vs_resource) == 48);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, font_edge_vs_resource) == 56);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, font_glare_vs_resource) == 64);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, font_highlight_vs_resource) == 72);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, font_emboss_vs_resource) == 80);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, primitive_uips_resource) == 88);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkServer,
      primitive_ui_navi_map_ps_resource
    ) == 96
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkServer,
      primitive_ui_area_map_ps_resource
    ) == 104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkServer,
      primitive_ui_chara_view_ps_resource
    ) == 112
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, font_ps_resource) == 120);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, font_edge_ps_resource) == 128);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, font_glare_ps_resource) == 136);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, font_highlight_ps_resource) == 144);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, font_emboss_ps_resource) == 152);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, primitive_ui_mask_ps_resource) == 160);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, primitive_uivs) == 232);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, _primitive_uivs_2) == 240);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, _primitive_uivs_3) == 248);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, _primitive_uivs_4) == 256);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, font_vs) == 264);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, font_edge_vs) == 272);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, font_glare_vs) == 280);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, font_highlight_vs) == 288);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, font_emboss_vs) == 296);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, primitive_uips) == 304);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, primitive_ui_navi_map_ps) == 312);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, primitive_ui_area_map_ps) == 320);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, primitive_ui_chara_view_ps) == 328);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, font_ps) == 336);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, font_edge_ps) == 344);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, font_glare_ps) == 352);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, font_hightlight_ps) == 360);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, font_emboss_ps) == 368);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, primitive_ui_mask_ps) == 376);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, vertex_declaration_array) == 448);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, vertex_buffer) == 472);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, index_buffer) == 480);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, white_texture) == 1216);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, black_texture) == 1224);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, ui_command_list) == 1408);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, ui_command_count) == 1416);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, context_array) == 1424);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkServer, is_rendering_to_texture) == 34416);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkSimpleTween>() == 80);
  assert!(align_of::<crate::native::component::gui::AtkSimpleTween>() == 8);
  assert!(crate::native::component::gui::AtkSimpleTween::ATK_EVENT_TARGET_OFFSET == 0);
  assert!(crate::native::component::gui::AtkSimpleTween::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkSimpleTween::STATE_OFFSET == 8);
  assert!(crate::native::component::gui::AtkSimpleTween::NODE_OFFSET == 16);
  assert!(crate::native::component::gui::AtkSimpleTween::CURRENT_TIMESTAMP_OFFSET == 24);
  assert!(crate::native::component::gui::AtkSimpleTween::DURATION_OFFSET == 28);
  assert!(crate::native::component::gui::AtkSimpleTween::ANIMATIONS_OFFSET == 32);
  assert!(crate::native::component::gui::AtkSimpleTween::ID_OFFSET == 56);
  assert!(crate::native::component::gui::AtkSimpleTween::EVENT_OFFSET == 64);
  assert!(crate::native::component::gui::AtkSimpleTween::EVENT_MANAGER_OFFSET == 64);
  assert!(crate::native::component::gui::AtkSimpleTween::EASING_FACTOR_OFFSET == 72);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkSimpleTweenHolder>() == 16392);
  assert!(align_of::<crate::native::component::gui::AtkSimpleTweenHolder>() == 4);
  assert!(crate::native::component::gui::AtkSimpleTweenHolder::_LIST_OFFSET == 0);
  assert!(crate::native::component::gui::AtkSimpleTweenHolder::NEXT_ID_OFFSET == 16384);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkTextInput>() == 3312);
  assert!(align_of::<crate::native::component::gui::AtkTextInput>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkTextInput,
      target_text_input_event_interface
    ) == 8
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTextInput, completion_module) == 16);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTextInput, text_service) == 24);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTextInput, _atk_history) == 32);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTextInput, active_atk_history_index) == 216);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTextInput, rapture_text_module) == 224);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTextInput, text_checker) == 232);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTextInput, atk_font_code_module) == 240);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTextInput, cursor_pos) == 250);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTextInput, text_length) == 252);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTextInput, selection_start) == 254);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTextInput, selection_end) == 256);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTextInput, previous_line_cursor_delta) == 472);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTextInput, next_line_cursor_delta) == 474);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTextInput, current_line_start) == 476);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTextInput, current_line_end) == 478);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTextInput, clipboard_data) == 480);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTextInput, copy_buffer_raw) == 704);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTextInput, copy_buffer_filtered) == 808);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTextInput, raw_text_before_selection) == 1848);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTextInput, raw_selected_text) == 1952);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTextInput, raw_text_after_selection) == 2056);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTextInput, raw_input_string) == 2160);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkTextInput,
      evaluated_text_before_selection
    ) == 2368
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTextInput, evaluated_selected_text) == 2472);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkTextInput,
      evaluated_text_after_selection
    ) == 2576
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTextInput, evaluated_input_string) == 2680);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTextInput, completion_depth) == 3096);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTextInput, input_sanitization_flags) == 3128);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkTextNode>() == 384);
  assert!(align_of::<crate::native::component::gui::AtkTextNode>() == 8);
  assert!(crate::native::component::gui::AtkTextNode::ATK_RES_NODE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkTextNode::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkTextNode::TEXT_ID_OFFSET == 192);
  assert!(crate::native::component::gui::AtkTextNode::TEXT_COLOR_OFFSET == 196);
  assert!(crate::native::component::gui::AtkTextNode::EDGE_COLOR_OFFSET == 200);
  assert!(crate::native::component::gui::AtkTextNode::BACKGROUND_COLOR_OFFSET == 204);
  assert!(crate::native::component::gui::AtkTextNode::NODE_TEXT_OFFSET == 208);
  assert!(crate::native::component::gui::AtkTextNode::ORIGINAL_TEXT_POINTER_OFFSET == 312);
  assert!(crate::native::component::gui::AtkTextNode::LINK_DATA_OFFSET == 320);
  assert!(crate::native::component::gui::AtkTextNode::SELECT_START_OFFSET == 328);
  assert!(crate::native::component::gui::AtkTextNode::SELECT_END_OFFSET == 332);
  assert!(crate::native::component::gui::AtkTextNode::NUMBER_FORMAT_OFFSET == 352);
  assert!(crate::native::component::gui::AtkTextNode::LINE_SPACING_OFFSET == 354);
  assert!(crate::native::component::gui::AtkTextNode::CHAR_SPACING_OFFSET == 355);
  assert!(crate::native::component::gui::AtkTextNode::ALIGNMENT_FONT_TYPE_OFFSET == 356);
  assert!(crate::native::component::gui::AtkTextNode::FONT_SIZE_OFFSET == 357);
  assert!(crate::native::component::gui::AtkTextNode::SHEET_TYPE_OFFSET == 358);
  assert!(crate::native::component::gui::AtkTextNode::FONT_CACHE_HANDLE_OFFSET == 360);
  assert!(crate::native::component::gui::AtkTextNode::TEXT_FLAGS_OFFSET == 368);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkTexture>() == 24);
  assert!(align_of::<crate::native::component::gui::AtkTexture>() == 8);
  assert!(crate::native::component::gui::AtkTexture::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkTexture::CREST_OFFSET == 8);
  assert!(crate::native::component::gui::AtkTexture::KERNEL_TEXTURE_OFFSET == 8);
  assert!(crate::native::component::gui::AtkTexture::RESOURCE_OFFSET == 8);
  assert!(crate::native::component::gui::AtkTexture::TEXTURE_TYPE_OFFSET == 16);
  assert!(crate::native::component::gui::AtkTexture::CACHED_IS_TEXTURE_READY_OFFSET == 17);
};
