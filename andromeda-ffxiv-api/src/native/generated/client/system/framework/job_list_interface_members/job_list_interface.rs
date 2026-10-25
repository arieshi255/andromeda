// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct JobDescriptor {
  #[doc = "source-name: Invoker"]
  pub invoker: u64,
  #[doc = "source-name: Object"]
  pub object: *mut core::ffi::c_void,
  #[doc = "source-name: Function"]
  pub function: *mut core::ffi::c_void,
  #[doc = "source-name: ObjectOffset"]
  pub object_offset: i32,
  pub __tail: [u8; 4]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobDescriptor {
  pub const INVOKER_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(void),None:pointer(void),None:pointer(pointer(void)),None:pointer(int))->pointer(global::FFXIVClientStructs.FFXIV.Client.System.Framework.Task)";
  pub const INVOKER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
