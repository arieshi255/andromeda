// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct MapEffectItem {
  #[doc = "source-name: LayoutId"]
  pub layout_id: u32,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: Unknown1"]
  pub unknown1: u8,
  pub __pad_1: [u8; 2],
  #[doc = "source-name: State"]
  pub state: u16,
  #[doc = "source-name: Flags"]
  pub flags: u8,
  pub __tail: [u8; 1]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct MapEffectList {
  pub __storage: [u8; 1544]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapEffectList {
  #[doc = "source-name: ContentDirectorManagedSGRowId"]
  pub const CONTENT_DIRECTOR_MANAGED_SG_ROW_ID_OFFSET: usize = 1536;
  #[doc = "source-name: ContentDirectorManagedSGRowId"]
  pub unsafe fn content_director_managed_sg_row_id(&self) -> u16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONTENT_DIRECTOR_MANAGED_SG_ROW_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ContentDirectorManagedSGRowId"]
  pub unsafe fn set_content_director_managed_sg_row_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONTENT_DIRECTOR_MANAGED_SG_ROW_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapEffectList {
  #[doc = "source-name: Dirty"]
  pub const DIRTY_OFFSET: usize = 1540;
  #[doc = "source-name: Dirty"]
  pub unsafe fn dirty(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DIRTY_OFFSET).cast())
  }
  #[doc = "source-name: Dirty"]
  pub unsafe fn set_dirty(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DIRTY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapEffectList {
  #[doc = "source-name: ItemCount"]
  pub const ITEM_COUNT_OFFSET: usize = 1538;
  #[doc = "source-name: ItemCount"]
  pub unsafe fn item_count(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: ItemCount"]
  pub unsafe fn set_item_count(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEM_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapEffectList {
  #[doc = "source-name: _items"]
  pub const _ITEMS_OFFSET: usize = 0;
  #[doc = "source-name: _items"]
  pub unsafe fn _items(
    &self
  ) -> [crate::native::client::game::instance_content::content_director_members::MapEffectItem; 128] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: _items"]
  pub unsafe fn set__items(
    &mut self,
    value: [crate::native::client::game::instance_content::content_director_members::MapEffectItem; 128]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ITEMS_OFFSET).cast(), value);
  }
}
