// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct QuestTodoList {
  pub __pad_0: [u8; 168],
  #[doc = "source-name: Todo"]
  pub todo: crate::native::client::game::ui::quest_todo_list_members::TodoStruct,
  pub __pad_1: [u8; 108],
  #[doc = "source-name: PendingGatheringLeveRowIdIndex"]
  pub pending_gathering_leve_row_id_index: i32,
  #[doc = "source-name: QuestSheet"]
  pub quest_sheet: *mut crate::native::common::component::excel::ExcelSheet,
  #[doc = "source-name: QuestSheetWaiter"]
  pub quest_sheet_waiter: *mut crate::native::common::component::excel::ExcelSheetWaiter,
  #[doc = "source-name: LeveSheet"]
  pub leve_sheet: *mut crate::native::common::component::excel::ExcelSheet,
  #[doc = "source-name: LeveSheetWaiter"]
  pub leve_sheet_waiter: *mut crate::native::common::component::excel::ExcelSheetWaiter,
  #[doc = "source-name: CraftLeveSheet"]
  pub craft_leve_sheet: *mut crate::native::common::component::excel::ExcelSheet,
  #[doc = "source-name: CraftLeveSheetWaiter"]
  pub craft_leve_sheet_waiter: *mut crate::native::common::component::excel::ExcelSheetWaiter,
  #[doc = "source-name: ItemSheet"]
  pub item_sheet: *mut crate::native::common::component::excel::ExcelSheet,
  #[doc = "source-name: ItemSheetWaiter"]
  pub item_sheet_waiter: *mut crate::native::common::component::excel::ExcelSheetWaiter,
  #[doc = "source-name: GatheringLeveSheet"]
  pub gathering_leve_sheet: *mut crate::native::common::component::excel::ExcelSheet,
  #[doc = "source-name: GatheringLeveSheetWaiter"]
  pub gathering_leve_sheet_waiter: *mut crate::native::common::component::excel::ExcelSheetWaiter,
  #[doc = "source-name: FishingSpotSheet"]
  pub fishing_spot_sheet: *mut crate::native::common::component::excel::ExcelSheet,
  #[doc = "source-name: _fishingSpotSheetWaiters"]
  pub _fishing_spot_sheet_waiters:
    [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_common_component_excel_excelsheetwaiter; 10],
  #[doc = "source-name: SpearfishingNotebookSheet"]
  pub spearfishing_notebook_sheet: *mut crate::native::common::component::excel::ExcelSheet,
  #[doc = "source-name: _spearfishingNotebookSheetWaiters"]
  pub _spearfishing_notebook_sheet_waiters:
    [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_common_component_excel_excelsheetwaiter; 10]
}
