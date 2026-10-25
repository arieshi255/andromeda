// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct RefCountedString {
  #[doc = "source-name: NumRefs"]
  pub num_refs: i32,
  #[doc = "source-name: _data"]
  pub _data: [u8; 260]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct StringTable {
    #[doc = "source-name: Strings"]
    pub strings: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_layoutengine_refcountedstring,
    #[doc = "source-name: NumNulls"]
    pub num_nulls: i32,
    pub __tail: [u8; 4],
}
