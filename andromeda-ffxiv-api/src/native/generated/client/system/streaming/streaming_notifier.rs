// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct StreamingNotifier {
  pub __storage: [u8; 24]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StreamingNotifier {
  #[doc = "source-name: Notifier"]
  pub const NOTIFIER_OFFSET: usize = 0;
  #[doc = "source-name: Notifier"]
  pub unsafe fn notifier(&self) -> crate::native::client::graphics::kernel::Notifier {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NOTIFIER_OFFSET).cast())
  }
  #[doc = "source-name: Notifier"]
  pub unsafe fn set_notifier(&mut self, value: crate::native::client::graphics::kernel::Notifier) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NOTIFIER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StreamingNotifier {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::system::streaming::streaming_notifier_members::StreamingNotifierVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::system::streaming::streaming_notifier_members::StreamingNotifierVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StreamingNotifier {
  #[doc = "source-name: Notifier.Next"]
  pub const BASE_NOTIFIER_NEXT_OFFSET: usize = 8;
  #[doc = "source-name: Notifier.Next"]
  pub unsafe fn base_notifier_next_ptr(&self) -> *const *mut crate::native::client::graphics::kernel::Notifier {
    (self as *const Self as *const u8)
      .add(Self::BASE_NOTIFIER_NEXT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StreamingNotifier {
  #[doc = "source-name: Notifier.NotifierBase"]
  pub const BASE_NOTIFIER_NOTIFIER_BASE_OFFSET: usize = 0;
  #[doc = "source-name: Notifier.NotifierBase"]
  pub unsafe fn base_notifier_notifier_base_ptr(&self) -> *const crate::native::client::graphics::kernel::NotifierBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_NOTIFIER_NOTIFIER_BASE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StreamingNotifier {
  #[doc = "source-name: Notifier.Prev"]
  pub const BASE_NOTIFIER_PREV_OFFSET: usize = 16;
  #[doc = "source-name: Notifier.Prev"]
  pub unsafe fn base_notifier_prev_ptr(&self) -> *const *mut crate::native::client::graphics::kernel::Notifier {
    (self as *const Self as *const u8)
      .add(Self::BASE_NOTIFIER_PREV_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StreamingNotifier {
  #[doc = "source-name: Notifier.VirtualTable"]
  pub const BASE_NOTIFIER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: Notifier.VirtualTable"]
  pub unsafe fn base_notifier_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::kernel::notifier_members::NotifierVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_NOTIFIER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
