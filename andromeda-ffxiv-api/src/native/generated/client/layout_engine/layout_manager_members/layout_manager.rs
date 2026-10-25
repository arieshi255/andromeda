// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct AnalyticShapeDataKey {
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Key"]
  pub key: u32,
  pub __tail: [u8; 12]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct Filter {
  #[doc = "source-name: Key"]
  pub key: u32,
  #[doc = "source-name: TerritoryTypeId"]
  pub territory_type_id: u32,
  #[doc = "source-name: CfcId"]
  pub cfc_id: u32
}
