// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct FavorsData {
  pub __storage: [u8; 792]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FavorsData {
  #[doc = "source-name: AddonOpened"]
  pub const ADDON_OPENED_OFFSET: usize = 784;
  #[doc = "source-name: AddonOpened"]
  pub unsafe fn addon_opened(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDON_OPENED_OFFSET).cast())
  }
  #[doc = "source-name: AddonOpened"]
  pub unsafe fn set_addon_opened(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ADDON_OPENED_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FavorsData {
  #[doc = "source-name: Flags"]
  pub const FLAGS_OFFSET: usize = 785;
  #[doc = "source-name: Flags"]
  pub unsafe fn flags(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: Flags"]
  pub unsafe fn set_flags(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FavorsData {
  #[doc = "source-name: FullDeliveryBonus"]
  pub const FULL_DELIVERY_BONUS_OFFSET: usize = 780;
  #[doc = "source-name: FullDeliveryBonus"]
  pub unsafe fn full_delivery_bonus(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FULL_DELIVERY_BONUS_OFFSET).cast())
  }
  #[doc = "source-name: FullDeliveryBonus"]
  pub unsafe fn set_full_delivery_bonus(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FULL_DELIVERY_BONUS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FavorsData {
  #[doc = "source-name: UpdateState"]
  pub const UPDATE_STATE_OFFSET: usize = 0;
  #[doc = "source-name: UpdateState"]
  pub unsafe fn update_state(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UPDATE_STATE_OFFSET).cast())
  }
  #[doc = "source-name: UpdateState"]
  pub unsafe fn set_update_state(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UPDATE_STATE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FavorsData {
  #[doc = "source-name: WeekStartTime"]
  pub const WEEK_START_TIME_OFFSET: usize = 776;
  #[doc = "source-name: WeekStartTime"]
  pub unsafe fn week_start_time(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WEEK_START_TIME_OFFSET).cast())
  }
  #[doc = "source-name: WeekStartTime"]
  pub unsafe fn set_week_start_time(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::WEEK_START_TIME_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FavorsData {
  #[doc = "source-name: _items"]
  pub const _ITEMS_OFFSET: usize = 8;
  #[doc = "source-name: _items"]
  pub unsafe fn _items(&self) -> [crate::native::client::ui::agent::agent_mji_nekomimi_request_members::ItemData; 6] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: _items"]
  pub unsafe fn set__items(
    &mut self,
    value: [crate::native::client::ui::agent::agent_mji_nekomimi_request_members::ItemData; 6]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ITEMS_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ItemData {
  #[doc = "source-name: CraftObjectId"]
  pub craft_object_id: u16,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: IconRowId"]
  pub icon_row_id: u32,
  #[doc = "source-name: ItemRowId"]
  pub item_row_id: u32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: NumShipped"]
  pub num_shipped: u8,
  #[doc = "source-name: NumRequired"]
  pub num_required: u8,
  #[doc = "source-name: NumScheduled"]
  pub num_scheduled: u8,
  #[doc = "source-name: Reward"]
  pub reward: u8,
  #[doc = "source-name: Flags"]
  pub flags: crate::native::client::ui::agent::agent_mji_nekomimi_request_members::ItemFlags,
  pub __tail: [u8; 3]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ItemFlags(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFlags {
  #[doc = "source-name: Bonus"]
  pub const BONUS: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFlags {
  #[doc = "source-name: Initialized"]
  pub const INITIALIZED: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFlags {
  #[doc = "source-name: Shipped"]
  pub const SHIPPED: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFlags {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
