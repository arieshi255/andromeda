// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MemoryPool {
  #[doc = "source-name: FirstAllocatedPage"]
  pub first_allocated_page: *mut crate::native::common::component::bg_collision::MemoryPoolPageHeader,
  #[doc = "source-name: FirstActivePage"]
  pub first_active_page: *mut crate::native::common::component::bg_collision::MemoryPoolPageHeader
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MemoryPoolEntryHeader {
  #[doc = "source-name: Page"]
  pub page: *mut crate::native::common::component::bg_collision::MemoryPoolPageHeader,
  #[doc = "source-name: Index"]
  pub index: u32,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MemoryPoolPageHeader {
  #[doc = "source-name: NextAllocatedPage"]
  pub next_allocated_page: *mut crate::native::common::component::bg_collision::MemoryPoolPageHeader,
  #[doc = "source-name: PrevAllocatedPage"]
  pub prev_allocated_page: *mut crate::native::common::component::bg_collision::MemoryPoolPageHeader,
  #[doc = "source-name: NextActivePage"]
  pub next_active_page: *mut crate::native::common::component::bg_collision::MemoryPoolPageHeader,
  #[doc = "source-name: PrevActivePage"]
  pub prev_active_page: *mut crate::native::common::component::bg_collision::MemoryPoolPageHeader,
  #[doc = "source-name: FreeEntriesMask"]
  pub free_entries_mask: u32,
  #[doc = "source-name: EntrySize"]
  pub entry_size: u16,
  #[doc = "source-name: NumEntriesUsed"]
  pub num_entries_used: u8,
  #[doc = "source-name: NumEntriesTotal"]
  pub num_entries_total: u8,
  #[doc = "source-name: IsActive"]
  pub is_active: u8,
  pub __tail: [u8; 7]
}
