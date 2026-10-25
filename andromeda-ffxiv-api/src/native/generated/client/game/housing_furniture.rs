// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct HousingFurniture {
  #[doc = "source-name: Id"]
  pub id: u32,
  pub __pad_0: [u8; 12],
  #[doc = "source-name: Position"]
  pub position: crate::native::common::math::Vector3,
  #[doc = "source-name: Rotation"]
  pub rotation: f32,
  #[doc = "source-name: Index"]
  pub index: i32,
  #[doc = "source-name: Stain"]
  pub stain: u8,
  pub __tail: [u8; 7]
}
