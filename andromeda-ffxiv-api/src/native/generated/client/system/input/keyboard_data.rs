// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct KeyStateFlags(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl KeyStateFlags {
  #[doc = "source-name: Down"]
  pub const DOWN: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl KeyStateFlags {
  #[doc = "source-name: Held"]
  pub const HELD: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl KeyStateFlags {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl KeyStateFlags {
  #[doc = "source-name: Pressed"]
  pub const PRESSED: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl KeyStateFlags {
  #[doc = "source-name: Released"]
  pub const RELEASED: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl KeyStateFlags {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct KeyboardInputData {
  pub __storage: [u8; 1172]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl KeyboardInputData {
  #[doc = "source-name: KeyHeldKeycode"]
  pub const KEY_HELD_KEYCODE_OFFSET: usize = 645;
  #[doc = "source-name: KeyHeldKeycode"]
  pub unsafe fn key_held_keycode(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::KEY_HELD_KEYCODE_OFFSET).cast())
  }
  #[doc = "source-name: KeyHeldKeycode"]
  pub unsafe fn set_key_held_keycode(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::KEY_HELD_KEYCODE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl KeyboardInputData {
  #[doc = "source-name: LastKeyChar"]
  pub const LAST_KEY_CHAR_OFFSET: usize = 656;
  #[doc = "source-name: LastKeyChar"]
  pub unsafe fn last_key_char(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LAST_KEY_CHAR_OFFSET).cast())
  }
  #[doc = "source-name: LastKeyChar"]
  pub unsafe fn set_last_key_char(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LAST_KEY_CHAR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl KeyboardInputData {
  #[doc = "source-name: LastKeyCharKeyCode"]
  pub const LAST_KEY_CHAR_KEY_CODE_OFFSET: usize = 648;
  #[doc = "source-name: LastKeyCharKeyCode"]
  pub unsafe fn last_key_char_key_code(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LAST_KEY_CHAR_KEY_CODE_OFFSET).cast())
  }
  #[doc = "source-name: LastKeyCharKeyCode"]
  pub unsafe fn set_last_key_char_key_code(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LAST_KEY_CHAR_KEY_CODE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl KeyboardInputData {
  #[doc = "source-name: _keyState"]
  pub const _KEY_STATE_OFFSET: usize = 4;
  #[doc = "source-name: _keyState"]
  pub unsafe fn _key_state(&self) -> [crate::native::client::system::input::KeyStateFlags; 159] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_KEY_STATE_OFFSET).cast())
  }
  #[doc = "source-name: _keyState"]
  pub unsafe fn set__key_state(&mut self, value: [crate::native::client::system::input::KeyStateFlags; 159]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_KEY_STATE_OFFSET).cast(), value);
  }
}
