// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct CraftingTypeEntry {
  pub __storage: [u8; 40]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftingTypeEntry {
  #[doc = "source-name: _recipes"]
  pub const _RECIPES_OFFSET: usize = 0;
  #[doc = "source-name: _recipes"]
  pub unsafe fn _recipes(&self) -> [crate::native::client::ui::misc::recipe_favorite_module_members::RecipeEntry; 10] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_RECIPES_OFFSET).cast())
  }
  #[doc = "source-name: _recipes"]
  pub unsafe fn set__recipes(
    &mut self,
    value: [crate::native::client::ui::misc::recipe_favorite_module_members::RecipeEntry; 10]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_RECIPES_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct RecipeEntry {
  #[doc = "source-name: RecipeId"]
  pub recipe_id: u16,
  #[doc = "source-name: IsFavorite"]
  pub is_favorite: u8,
  pub __tail: [u8; 1]
}
