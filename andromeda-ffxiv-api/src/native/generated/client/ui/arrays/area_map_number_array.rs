// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct AreaMapNumberArray {
  pub __storage: [u8; 24]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AreaMapNumberArray {
  #[doc = "source-name: ConeRotation"]
  pub const CONE_ROTATION_OFFSET: usize = 12;
  #[doc = "source-name: ConeRotation"]
  pub unsafe fn cone_rotation(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONE_ROTATION_OFFSET).cast())
  }
  #[doc = "source-name: ConeRotation"]
  pub unsafe fn set_cone_rotation(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONE_ROTATION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AreaMapNumberArray {
  #[doc = "source-name: PlayerRotation"]
  pub const PLAYER_ROTATION_OFFSET: usize = 8;
  #[doc = "source-name: PlayerRotation"]
  pub unsafe fn player_rotation(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PLAYER_ROTATION_OFFSET).cast())
  }
  #[doc = "source-name: PlayerRotation"]
  pub unsafe fn set_player_rotation(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PLAYER_ROTATION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AreaMapNumberArray {
  #[doc = "source-name: X"]
  pub const X_OFFSET: usize = 0;
  #[doc = "source-name: X"]
  pub unsafe fn x(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::X_OFFSET).cast())
  }
  #[doc = "source-name: X"]
  pub unsafe fn set_x(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::X_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AreaMapNumberArray {
  #[doc = "source-name: Y"]
  pub const Y_OFFSET: usize = 4;
  #[doc = "source-name: Y"]
  pub unsafe fn y(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::Y_OFFSET).cast())
  }
  #[doc = "source-name: Y"]
  pub unsafe fn set_y(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::Y_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AreaMapNumberArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [i32; 6] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [i32; 6]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
