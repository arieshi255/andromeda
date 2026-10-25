// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyItemSearch: by-value-address-copy-type:T:FFXIVClientStructs.FFXIV.Client.UI.Info.LastPurchasedMarketboardItem
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct InfoProxyItemSearch;
pub struct InfoProxyItemSearchView<'a> {
  bytes: &'a [u8]
}
impl<'a> InfoProxyItemSearchView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field CurrentRequestId at source offset 25; provenance: FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyItemSearch.Inheritance.InteropGenerator.g.cs
impl<'a> InfoProxyItemSearchView<'a> {
  pub fn current_request_id(&self) -> Option<u8> {
    let bytes = self.bytes.get(25..25 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field EntryCount at source offset 16; provenance: FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyItemSearch.Inheritance.InteropGenerator.g.cs
impl<'a> InfoProxyItemSearchView<'a> {
  pub fn entry_count(&self) -> Option<u32> {
    let bytes = self.bytes.get(16..16 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field InfoProxyPageInterface at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyItemSearch.Inheritance.InteropGenerator.g.cs
impl<'a> InfoProxyItemSearchView<'a> {
  pub fn info_proxy_page_interface(&self) -> Option<crate::native::client::ui::info::InfoProxyPageInterface> {
    let bytes = self.bytes.get(0..0 + 32)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LastPurchasedMarketboardItem at source offset 22144; provenance: FFXIVClientStructs/FFXIV/Client/UI/Info/InfoProxyItemSearch.cs
impl<'a> InfoProxyItemSearchView<'a> {
  pub fn last_purchased_marketboard_item(
    &self
  ) -> Option<crate::native::client::ui::info::LastPurchasedMarketboardItemBytes> {
    let bytes = self.bytes.get(22144..22144 + 36)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ListingCount at source offset 18448; provenance: FFXIVClientStructs/FFXIV/Client/UI/Info/InfoProxyItemSearch.cs
impl<'a> InfoProxyItemSearchView<'a> {
  pub fn listing_count(&self) -> Option<u32> {
    let bytes = self.bytes.get(18448..18448 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field NextRequestId at source offset 24; provenance: FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyItemSearch.Inheritance.InteropGenerator.g.cs
impl<'a> InfoProxyItemSearchView<'a> {
  pub fn next_request_id(&self) -> Option<u8> {
    let bytes = self.bytes.get(24..24 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field PlayerRetainerCount at source offset 23384; provenance: FFXIVClientStructs/FFXIV/Client/UI/Info/InfoProxyItemSearch.cs
impl<'a> InfoProxyItemSearchView<'a> {
  pub fn player_retainer_count(&self) -> Option<u32> {
    let bytes = self.bytes.get(23384..23384 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field RetainerListingCount at source offset 22136; provenance: FFXIVClientStructs/FFXIV/Client/UI/Info/InfoProxyItemSearch.cs
impl<'a> InfoProxyItemSearchView<'a> {
  pub fn retainer_listing_count(&self) -> Option<u32> {
    let bytes = self.bytes.get(22136..22136 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field SearchItemId at source offset 32; provenance: FFXIVClientStructs/FFXIV/Client/UI/Info/InfoProxyItemSearch.cs
impl<'a> InfoProxyItemSearchView<'a> {
  pub fn search_item_id(&self) -> Option<u32> {
    let bytes = self.bytes.get(32..32 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UIModule at source offset 8; provenance: FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyItemSearch.Inheritance.InteropGenerator.g.cs
impl<'a> InfoProxyItemSearchView<'a> {
  pub fn ui_module(&self) -> Option<*mut crate::native::client::ui::UIModule> {
    let bytes = self.bytes.get(8..8 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field VirtualTable at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyItemSearch.InteropGenerator.g.cs
impl<'a> InfoProxyItemSearchView<'a> {
  pub fn virtual_table(
    &self
  ) -> Option<*mut crate::native::client::ui::info::info_proxy_item_search_members::InfoProxyItemSearchVirtualTable> {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field WaitingForListings at source offset 23446; provenance: FFXIVClientStructs/FFXIV/Client/UI/Info/InfoProxyItemSearch.cs
impl<'a> InfoProxyItemSearchView<'a> {
  pub fn waiting_for_listings(&self) -> Option<u8> {
    let bytes = self.bytes.get(23446..23446 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field WaitingForWishlistUpdate at source offset 23445; provenance: FFXIVClientStructs/FFXIV/Client/UI/Info/InfoProxyItemSearch.cs
impl<'a> InfoProxyItemSearchView<'a> {
  pub fn waiting_for_wishlist_update(&self) -> Option<u8> {
    let bytes = self.bytes.get(23445..23445 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field WishlistSize at source offset 23440; provenance: FFXIVClientStructs/FFXIV/Client/UI/Info/InfoProxyItemSearch.cs
impl<'a> InfoProxyItemSearchView<'a> {
  pub fn wishlist_size(&self) -> Option<u32> {
    let bytes = self.bytes.get(23440..23440 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _listings at source offset 48; provenance: FFXIVClientStructs/FFXIV/Client/UI/Info/InfoProxyItemSearch.cs
impl<'a> InfoProxyItemSearchView<'a> {
  pub fn _listings(&self) -> Option<[crate::native::client::ui::info::MarketBoardListing; 100]> {
    let bytes = self.bytes.get(48..48 + 18400)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _playerRetainers at source offset 22184; provenance: FFXIVClientStructs/FFXIV/Client/UI/Info/InfoProxyItemSearch.cs
impl<'a> InfoProxyItemSearchView<'a> {
  pub fn _player_retainers(&self) -> Option<[crate::native::client::ui::info::PlayerRetainerInfo; 10]> {
    let bytes = self.bytes.get(22184..22184 + 1200)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _retainerListings at source offset 18456; provenance: FFXIVClientStructs/FFXIV/Client/UI/Info/InfoProxyItemSearch.cs
impl<'a> InfoProxyItemSearchView<'a> {
  pub fn _retainer_listings(&self) -> Option<[crate::native::client::ui::info::MarketBoardListing; 20]> {
    let bytes = self.bytes.get(18456..18456 + 3680)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _wishlistItems at source offset 23400; provenance: FFXIVClientStructs/FFXIV/Client/UI/Info/InfoProxyItemSearch.cs
impl<'a> InfoProxyItemSearchView<'a> {
  pub fn _wishlist_items(&self) -> Option<[u32; 10]> {
    let bytes = self.bytes.get(23400..23400 + 40)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct LastPurchasedMarketboardItem {
  _descriptor: [u8; 0]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LastPurchasedMarketboardItem {
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct LastPurchasedMarketboardItemBytes {
  pub __storage: [u8; 36]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LastPurchasedMarketboardItemBytes {
  pub const SOURCE_EXTENT: usize = 36;
  pub const SOURCE_STRIDE: usize = 36;
  pub fn from_slice(bytes: &[u8]) -> Option<Self> {
    let source = bytes.get(..Self::SOURCE_EXTENT)?;
    let mut value = Self {
      __storage: [0; Self::SOURCE_EXTENT]
    };
    value.__storage.copy_from_slice(source);
    Some(value)
  }
  pub fn as_bytes(&self) -> &[u8] {
    &self.__storage
  }
  pub fn as_bytes_mut(&mut self) -> &mut [u8] {
    &mut self.__storage
  }
  pub fn element_at(bytes: &[u8], index: usize) -> Option<Self> {
    let start = index.checked_mul(Self::SOURCE_STRIDE)?;
    Self::from_slice(bytes.get(start..)?)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LastPurchasedMarketboardItemBytes {
  #[doc = "source-name: ContainerIndex"]
  pub const CONTAINER_INDEX_OFFSET: usize = 32;
  #[doc = "source-name: ContainerIndex"]
  pub fn container_index(&self) -> Option<u16> {
    let bytes = self
      .__storage
      .get(Self::CONTAINER_INDEX_OFFSET..Self::CONTAINER_INDEX_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: ContainerIndex"]
  pub fn set_container_index(&mut self, value: u16) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::CONTAINER_INDEX_OFFSET..Self::CONTAINER_INDEX_OFFSET + 2)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LastPurchasedMarketboardItemBytes {
  #[doc = "source-name: IsHqItem"]
  pub const IS_HQ_ITEM_OFFSET: usize = 34;
  #[doc = "source-name: IsHqItem"]
  pub fn is_hq_item(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::IS_HQ_ITEM_OFFSET..Self::IS_HQ_ITEM_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: IsHqItem"]
  pub fn set_is_hq_item(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::IS_HQ_ITEM_OFFSET..Self::IS_HQ_ITEM_OFFSET + 1)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LastPurchasedMarketboardItemBytes {
  #[doc = "source-name: ItemId"]
  pub const ITEM_ID_OFFSET: usize = 16;
  #[doc = "source-name: ItemId"]
  pub fn item_id(&self) -> Option<u32> {
    let bytes = self.__storage.get(Self::ITEM_ID_OFFSET..Self::ITEM_ID_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: ItemId"]
  pub fn set_item_id(&mut self, value: u32) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::ITEM_ID_OFFSET..Self::ITEM_ID_OFFSET + 4) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LastPurchasedMarketboardItemBytes {
  #[doc = "source-name: ListingId"]
  pub const LISTING_ID_OFFSET: usize = 8;
  #[doc = "source-name: ListingId"]
  pub fn listing_id(&self) -> Option<u64> {
    let bytes = self
      .__storage
      .get(Self::LISTING_ID_OFFSET..Self::LISTING_ID_OFFSET + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: ListingId"]
  pub fn set_listing_id(&mut self, value: u64) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::LISTING_ID_OFFSET..Self::LISTING_ID_OFFSET + 8)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LastPurchasedMarketboardItemBytes {
  #[doc = "source-name: Quantity"]
  pub const QUANTITY_OFFSET: usize = 20;
  #[doc = "source-name: Quantity"]
  pub fn quantity(&self) -> Option<u32> {
    let bytes = self.__storage.get(Self::QUANTITY_OFFSET..Self::QUANTITY_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Quantity"]
  pub fn set_quantity(&mut self, value: u32) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::QUANTITY_OFFSET..Self::QUANTITY_OFFSET + 4) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LastPurchasedMarketboardItemBytes {
  #[doc = "source-name: RetainerId"]
  pub const RETAINER_ID_OFFSET: usize = 0;
  #[doc = "source-name: RetainerId"]
  pub fn retainer_id(&self) -> Option<u64> {
    let bytes = self
      .__storage
      .get(Self::RETAINER_ID_OFFSET..Self::RETAINER_ID_OFFSET + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: RetainerId"]
  pub fn set_retainer_id(&mut self, value: u64) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::RETAINER_ID_OFFSET..Self::RETAINER_ID_OFFSET + 8)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LastPurchasedMarketboardItemBytes {
  #[doc = "source-name: TotalTax"]
  pub const TOTAL_TAX_OFFSET: usize = 28;
  #[doc = "source-name: TotalTax"]
  pub fn total_tax(&self) -> Option<u32> {
    let bytes = self.__storage.get(Self::TOTAL_TAX_OFFSET..Self::TOTAL_TAX_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: TotalTax"]
  pub fn set_total_tax(&mut self, value: u32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::TOTAL_TAX_OFFSET..Self::TOTAL_TAX_OFFSET + 4)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LastPurchasedMarketboardItemBytes {
  #[doc = "source-name: TownId"]
  pub const TOWN_ID_OFFSET: usize = 35;
  #[doc = "source-name: TownId"]
  pub fn town_id(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::TOWN_ID_OFFSET..Self::TOWN_ID_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: TownId"]
  pub fn set_town_id(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::TOWN_ID_OFFSET..Self::TOWN_ID_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LastPurchasedMarketboardItemBytes {
  #[doc = "source-name: UnitPrice"]
  pub const UNIT_PRICE_OFFSET: usize = 24;
  #[doc = "source-name: UnitPrice"]
  pub fn unit_price(&self) -> Option<u32> {
    let bytes = self
      .__storage
      .get(Self::UNIT_PRICE_OFFSET..Self::UNIT_PRICE_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: UnitPrice"]
  pub fn set_unit_price(&mut self, value: u32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::UNIT_PRICE_OFFSET..Self::UNIT_PRICE_OFFSET + 4)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MarketBoardListing {
  #[doc = "source-name: CharacterName"]
  pub character_name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: ListingId"]
  pub listing_id: u64,
  #[doc = "source-name: RetainerId"]
  pub retainer_id: u64,
  #[doc = "source-name: ContentId"]
  pub content_id: u64,
  #[doc = "source-name: ArtisanId"]
  pub artisan_id: u64,
  #[doc = "source-name: UnitPrice"]
  pub unit_price: u32,
  #[doc = "source-name: TotalTax"]
  pub total_tax: u32,
  #[doc = "source-name: Quantity"]
  pub quantity: u32,
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: ContainerIndex"]
  pub container_index: u16,
  #[doc = "source-name: Durability"]
  pub durability: u16,
  #[doc = "source-name: Spiritbond"]
  pub spiritbond: u16,
  #[doc = "source-name: _materia"]
  pub _materia: [u16; 5],
  #[doc = "source-name: IsHqItem"]
  pub is_hq_item: u8,
  #[doc = "source-name: MateriaCount"]
  pub materia_count: u8,
  #[doc = "source-name: IsMannequin"]
  pub is_mannequin: u8,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: Flags"]
  pub flags: u32,
  #[doc = "source-name: TownId"]
  pub town_id: u8,
  #[doc = "source-name: Stain0Id"]
  pub stain0_id: u8,
  #[doc = "source-name: Stain1Id"]
  pub stain1_id: u8,
  pub __tail: [u8; 5]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PlayerRetainerInfo {
  #[doc = "source-name: RetainerId"]
  pub retainer_id: u64,
  #[doc = "source-name: TownId"]
  pub town_id: u8,
  #[doc = "source-name: SellingItems"]
  pub selling_items: u8,
  pub __pad_0: [u8; 6],
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String
}
