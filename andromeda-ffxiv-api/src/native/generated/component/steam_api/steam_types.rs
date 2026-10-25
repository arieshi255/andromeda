// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SteamInterfaceContext {
  #[doc = "source-name: FindOrCreateInterfaceFPtr"]
  pub find_or_create_interface_f_ptr: u64,
  #[doc = "source-name: Counter"]
  pub counter: usize,
  #[doc = "source-name: CachedInterfacePtr"]
  pub cached_interface_ptr: *mut core::ffi::c_void
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SteamInterfaceContext {
  pub const FIND_OR_CREATE_INTERFACE_F_PTR_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(void))->pointer(void)";
  pub const FIND_OR_CREATE_INTERFACE_F_PTR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct SteamTypes {
  pub __tail: [u8; 1]
}
