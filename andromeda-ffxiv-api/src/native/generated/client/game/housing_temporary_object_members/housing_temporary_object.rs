// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct HousingTemporaryObjectData {
  #[doc = "source-name: Kind"]
  pub kind: u8,
  #[doc = "source-name: Stain"]
  pub stain: u8,
  #[doc = "source-name: ModelKey"]
  pub model_key: i16,
  #[doc = "source-name: HousingItemCategory"]
  pub housing_item_category: u8,
  #[doc = "source-name: IsPadModeEnabled"]
  pub is_pad_mode_enabled: u8,
  #[doc = "source-name: Unk6"]
  pub unk6: u8,
  #[doc = "source-name: Unk7"]
  pub unk7: u8,
  #[doc = "source-name: Unk8"]
  pub unk8: u8,
  pub __pad_0: [u8; 7],
  #[doc = "source-name: OwnerTemporaryObject"]
  pub owner_temporary_object: *mut crate::native::client::game::HousingTemporaryObject,
  pub __tail: [u8; 8]
}
