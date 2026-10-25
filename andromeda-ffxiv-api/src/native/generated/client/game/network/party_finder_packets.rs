// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct CrossRealmListingSegmentPacket {
  pub __storage: [u8; 1616]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrossRealmListingSegmentPacket {
  #[doc = "source-name: SegmentIndex"]
  pub const SEGMENT_INDEX_OFFSET: usize = 12;
  #[doc = "source-name: SegmentIndex"]
  pub unsafe fn segment_index(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SEGMENT_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: SegmentIndex"]
  pub unsafe fn set_segment_index(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SEGMENT_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrossRealmListingSegmentPacket {
  #[doc = "source-name: Unk10"]
  pub const UNK10_OFFSET: usize = 0;
  #[doc = "source-name: Unk10"]
  pub unsafe fn unk10(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK10_OFFSET).cast())
  }
  #[doc = "source-name: Unk10"]
  pub unsafe fn set_unk10(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK10_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrossRealmListingSegmentPacket {
  #[doc = "source-name: _entries"]
  pub const _ENTRIES_OFFSET: usize = 16;
  #[doc = "source-name: _entries"]
  pub unsafe fn _entries(
    &self
  ) -> [crate::native::client::game::network::cross_realm_listing_segment_packet_members::CrossRealmListing; 4] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ENTRIES_OFFSET).cast())
  }
  #[doc = "source-name: _entries"]
  pub unsafe fn set__entries(
    &mut self,
    value: [crate::native::client::game::network::cross_realm_listing_segment_packet_members::CrossRealmListing; 4]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ENTRIES_OFFSET).cast(), value);
  }
}
