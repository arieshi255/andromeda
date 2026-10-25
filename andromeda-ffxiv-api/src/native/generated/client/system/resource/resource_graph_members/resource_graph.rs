// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct CategoryContainer {
  pub __storage: [u8; 160]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CategoryContainer {
  #[doc = "source-name: _categoryMaps"]
  pub const _CATEGORY_MAPS_OFFSET: usize = 0;
  #[doc = "source-name: _categoryMaps"]
  pub unsafe fn _category_maps(&self) -> [crate::native::interop::Pointer__ffxivclientstructs_std_stdmap_uint_ffxivclientstructs_interop_pointer_ffxivclientstructs_std_stdmap_uint_ffxivclientstru_bc82e127; 20]{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_CATEGORY_MAPS_OFFSET).cast())
  }
  #[doc = "source-name: _categoryMaps"]
  pub unsafe fn set__category_maps(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_std_stdmap_uint_ffxivclientstructs_interop_pointer_ffxivclientstructs_std_stdmap_uint_ffxivclientstru_bc82e127; 20]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_CATEGORY_MAPS_OFFSET).cast(),
      value
    );
  }
}
