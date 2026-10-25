// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct FriendListNumberArray {
  pub __storage: [u8; 9616]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FriendListNumberArray {
  #[doc = "source-name: FriendCountInGroup"]
  pub const FRIEND_COUNT_IN_GROUP_OFFSET: usize = 9604;
  #[doc = "source-name: FriendCountInGroup"]
  pub unsafe fn friend_count_in_group(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FRIEND_COUNT_IN_GROUP_OFFSET).cast())
  }
  #[doc = "source-name: FriendCountInGroup"]
  pub unsafe fn set_friend_count_in_group(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FRIEND_COUNT_IN_GROUP_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FriendListNumberArray {
  #[doc = "source-name: TotalFriendCount"]
  pub const TOTAL_FRIEND_COUNT_OFFSET: usize = 9600;
  #[doc = "source-name: TotalFriendCount"]
  pub unsafe fn total_friend_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TOTAL_FRIEND_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: TotalFriendCount"]
  pub unsafe fn set_total_friend_count(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TOTAL_FRIEND_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FriendListNumberArray {
  #[doc = "source-name: UnkBool2403"]
  pub const UNK_BOOL2403_OFFSET: usize = 9612;
  #[doc = "source-name: UnkBool2403"]
  pub unsafe fn unk_bool2403(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_BOOL2403_OFFSET).cast())
  }
  #[doc = "source-name: UnkBool2403"]
  pub unsafe fn set_unk_bool2403(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_BOOL2403_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FriendListNumberArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [i32; 2404] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [i32; 2404]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FriendListNumberArray {
  #[doc = "source-name: _friends"]
  pub const _FRIENDS_OFFSET: usize = 0;
  #[doc = "source-name: _friends"]
  pub unsafe fn _friends(&self) -> [crate::native::client::ui::arrays::common::SocialListMemberNumberArray; 200] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_FRIENDS_OFFSET).cast())
  }
  #[doc = "source-name: _friends"]
  pub unsafe fn set__friends(
    &mut self,
    value: [crate::native::client::ui::arrays::common::SocialListMemberNumberArray; 200]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_FRIENDS_OFFSET).cast(), value);
  }
}
