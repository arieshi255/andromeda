// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RecipeData {
  pub __pad_0: [u8; 184],
  #[doc = "source-name: RecipeId"]
  pub recipe_id: u16,
  pub __pad_1: [u8; 2],
  #[doc = "source-name: ResultItemId"]
  pub result_item_id: u32,
  #[doc = "source-name: ResultAmount"]
  pub result_amount: u32,
  #[doc = "source-name: ResultItemIconId"]
  pub result_item_icon_id: u32,
  #[doc = "source-name: ItemName"]
  pub item_name: crate::native::client::system::string::Utf8String,
  pub __pad_2: [u8; 2],
  #[doc = "source-name: Amount"]
  pub amount: u16,
  pub __tail: [u8; 380]
}
