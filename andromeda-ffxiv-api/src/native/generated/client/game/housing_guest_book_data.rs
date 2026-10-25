// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct HousingGuestBookData {
  #[doc = "source-name: UnkCallbackPtr"]
  pub unk_callback_ptr: isize,
  #[doc = "source-name: HouseId"]
  pub house_id: crate::native::client::game::HouseId,
  #[doc = "source-name: _greeting"]
  pub _greeting: [u8; 192],
  #[doc = "source-name: UnkD0"]
  pub unk_d0: u8,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: UnkD4"]
  pub unk_d4: u32,
  #[doc = "source-name: Likes"]
  pub likes: i32,
  #[doc = "source-name: UnkDC"]
  pub unk_dc: u8,
  #[doc = "source-name: NumEntries"]
  pub num_entries: u8,
  pub __pad_1: [u8; 2],
  #[doc = "source-name: CurrentPage"]
  pub current_page: u8,
  #[doc = "source-name: NumEntriesOnPage"]
  pub num_entries_on_page: u8,
  pub __pad_2: [u8; 6],
  #[doc = "source-name: _entries"]
  pub _entries: [crate::native::client::game::housing_guest_book_data_members::HousingGuestBookEntry; 6],
  #[doc = "source-name: Unk6E8"]
  pub unk6e8: u8,
  #[doc = "source-name: Unk6E9"]
  pub unk6e9: u8,
  #[doc = "source-name: Unk6EA"]
  pub unk6ea: u8,
  pub __pad_3: [u8; 193],
  #[doc = "source-name: Unk7AC"]
  pub unk7ac: u32
}
