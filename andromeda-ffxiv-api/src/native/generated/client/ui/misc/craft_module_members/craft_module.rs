// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct FavoriteActionsSet {
  pub __storage: [u8; 44]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FavoriteActionsSet {
  #[doc = "source-name: Favorite0"]
  pub const FAVORITE0_OFFSET: usize = 0;
  #[doc = "source-name: Favorite0"]
  pub unsafe fn favorite0(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FAVORITE0_OFFSET).cast())
  }
  #[doc = "source-name: Favorite0"]
  pub unsafe fn set_favorite0(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FAVORITE0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FavoriteActionsSet {
  #[doc = "source-name: Favorite1"]
  pub const FAVORITE1_OFFSET: usize = 4;
  #[doc = "source-name: Favorite1"]
  pub unsafe fn favorite1(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FAVORITE1_OFFSET).cast())
  }
  #[doc = "source-name: Favorite1"]
  pub unsafe fn set_favorite1(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FAVORITE1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FavoriteActionsSet {
  #[doc = "source-name: Favorite2"]
  pub const FAVORITE2_OFFSET: usize = 8;
  #[doc = "source-name: Favorite2"]
  pub unsafe fn favorite2(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FAVORITE2_OFFSET).cast())
  }
  #[doc = "source-name: Favorite2"]
  pub unsafe fn set_favorite2(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FAVORITE2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FavoriteActionsSet {
  #[doc = "source-name: Favorite3"]
  pub const FAVORITE3_OFFSET: usize = 12;
  #[doc = "source-name: Favorite3"]
  pub unsafe fn favorite3(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FAVORITE3_OFFSET).cast())
  }
  #[doc = "source-name: Favorite3"]
  pub unsafe fn set_favorite3(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FAVORITE3_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FavoriteActionsSet {
  #[doc = "source-name: Favorite4"]
  pub const FAVORITE4_OFFSET: usize = 16;
  #[doc = "source-name: Favorite4"]
  pub unsafe fn favorite4(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FAVORITE4_OFFSET).cast())
  }
  #[doc = "source-name: Favorite4"]
  pub unsafe fn set_favorite4(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FAVORITE4_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FavoriteActionsSet {
  #[doc = "source-name: Favorite5"]
  pub const FAVORITE5_OFFSET: usize = 20;
  #[doc = "source-name: Favorite5"]
  pub unsafe fn favorite5(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FAVORITE5_OFFSET).cast())
  }
  #[doc = "source-name: Favorite5"]
  pub unsafe fn set_favorite5(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FAVORITE5_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FavoriteActionsSet {
  #[doc = "source-name: Favorite6"]
  pub const FAVORITE6_OFFSET: usize = 24;
  #[doc = "source-name: Favorite6"]
  pub unsafe fn favorite6(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FAVORITE6_OFFSET).cast())
  }
  #[doc = "source-name: Favorite6"]
  pub unsafe fn set_favorite6(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FAVORITE6_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FavoriteActionsSet {
  #[doc = "source-name: Favorite7"]
  pub const FAVORITE7_OFFSET: usize = 28;
  #[doc = "source-name: Favorite7"]
  pub unsafe fn favorite7(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FAVORITE7_OFFSET).cast())
  }
  #[doc = "source-name: Favorite7"]
  pub unsafe fn set_favorite7(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FAVORITE7_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FavoriteActionsSet {
  #[doc = "source-name: Favorite8"]
  pub const FAVORITE8_OFFSET: usize = 32;
  #[doc = "source-name: Favorite8"]
  pub unsafe fn favorite8(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FAVORITE8_OFFSET).cast())
  }
  #[doc = "source-name: Favorite8"]
  pub unsafe fn set_favorite8(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FAVORITE8_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FavoriteActionsSet {
  #[doc = "source-name: NumFavorites"]
  pub const NUM_FAVORITES_OFFSET: usize = 36;
  #[doc = "source-name: NumFavorites"]
  pub unsafe fn num_favorites(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUM_FAVORITES_OFFSET).cast())
  }
  #[doc = "source-name: NumFavorites"]
  pub unsafe fn set_num_favorites(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NUM_FAVORITES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FavoriteActionsSet {
  #[doc = "source-name: _favorites"]
  pub const _FAVORITES_OFFSET: usize = 0;
  #[doc = "source-name: _favorites"]
  pub unsafe fn _favorites(&self) -> [u32; 9] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_FAVORITES_OFFSET).cast())
  }
  #[doc = "source-name: _favorites"]
  pub unsafe fn set__favorites(&mut self, value: [u32; 9]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_FAVORITES_OFFSET).cast(), value);
  }
}
