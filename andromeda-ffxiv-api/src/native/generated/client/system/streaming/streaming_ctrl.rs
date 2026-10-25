// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct StreamingCtrl {
  #[doc = "source-name: IStreamingCtrl"]
  pub i_streaming_ctrl: crate::native::client::system::streaming::IStreamingCtrl,
  #[doc = "source-name: StreamingNotifier"]
  pub streaming_notifier: crate::native::client::system::streaming::StreamingNotifier,
  pub __tail: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StreamingCtrl {
  #[doc = "source-name: StreamingNotifier.Next"]
  pub const BASE_STREAMING_NOTIFIER_NEXT_OFFSET: usize = 16;
  #[doc = "source-name: StreamingNotifier.Next"]
  pub unsafe fn base_streaming_notifier_next_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::kernel::Notifier {
    (self as *const Self as *const u8)
      .add(Self::BASE_STREAMING_NOTIFIER_NEXT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StreamingCtrl {
  #[doc = "source-name: StreamingNotifier.Notifier"]
  pub const BASE_STREAMING_NOTIFIER_NOTIFIER_OFFSET: usize = 8;
  #[doc = "source-name: StreamingNotifier.Notifier"]
  pub unsafe fn base_streaming_notifier_notifier_ptr(
    &self
  ) -> *const crate::native::client::graphics::kernel::Notifier {
    (self as *const Self as *const u8)
      .add(Self::BASE_STREAMING_NOTIFIER_NOTIFIER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StreamingCtrl {
  #[doc = "source-name: StreamingNotifier.Prev"]
  pub const BASE_STREAMING_NOTIFIER_PREV_OFFSET: usize = 24;
  #[doc = "source-name: StreamingNotifier.Prev"]
  pub unsafe fn base_streaming_notifier_prev_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::kernel::Notifier {
    (self as *const Self as *const u8)
      .add(Self::BASE_STREAMING_NOTIFIER_PREV_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StreamingCtrl {
  #[doc = "source-name: StreamingNotifier.VirtualTable"]
  pub const BASE_STREAMING_NOTIFIER_VIRTUAL_TABLE_OFFSET: usize = 8;
  #[doc = "source-name: StreamingNotifier.VirtualTable"]
  pub unsafe fn base_streaming_notifier_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::system::streaming::streaming_notifier_members::StreamingNotifierVirtualTable
  {
    (self as *const Self as *const u8)
      .add(Self::BASE_STREAMING_NOTIFIER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
