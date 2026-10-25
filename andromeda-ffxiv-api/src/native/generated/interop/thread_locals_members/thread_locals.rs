// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct _TEB {
  pub __pad_0: [u8; 88],
  #[doc = "source-name: ThreadLocalStoragePointer"]
  pub thread_local_storage_pointer: *mut *mut crate::native::interop::ThreadLocals,
  pub __tail: [u8; 160]
}
