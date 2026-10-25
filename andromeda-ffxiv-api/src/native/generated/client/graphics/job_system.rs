// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct JobSystem {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: Writers"]
  pub writers: *mut crate::native::client::graphics::job_system_members::Writer,
  #[doc = "source-name: WriterCount"]
  pub writer_count: u32,
  #[doc = "source-name: NextWriter"]
  pub next_writer: u32,
  #[doc = "source-name: JobList"]
  pub job_list: *mut crate::native::client::system::framework::JobListArgArrayAndIndex,
  #[doc = "source-name: CallbackThisArg"]
  pub callback_this_arg: *mut core::ffi::c_void,
  #[doc = "source-name: CallbackFunction"]
  pub callback_function: u64,
  #[doc = "source-name: _blockChunks"]
  pub _block_chunks: [crate::native::interop::Pointer__uint; 16],
  #[doc = "source-name: BlockCount"]
  pub block_count: u32,
  #[doc = "source-name: NextBlock"]
  pub next_block: u32,
  #[doc = "source-name: NextItem"]
  pub next_item: u32,
  #[doc = "source-name: ClaimPerItem"]
  pub claim_per_item: u8,
  pub __tail: [u8; 3]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobSystem {
  pub const CALLBACK_FUNCTION_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(void),None:pointer(void))->void";
  pub const CALLBACK_FUNCTION_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
