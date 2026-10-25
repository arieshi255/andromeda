// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.Game.HousingFurnitureManager: missing-layout-oracle
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct HousingFurnitureManager;
pub struct HousingFurnitureManagerView<'a> {
  bytes: &'a [u8]
}
impl<'a> HousingFurnitureManagerView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field FurnitureVector at source offset 70176; provenance: FFXIVClientStructs/FFXIV/Client/Game/HousingFurnitureManager.cs
impl<'a> HousingFurnitureManagerView<'a> {
  pub fn furniture_vector(&self) -> Option<crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_housingfurniture>{
    let bytes = self.bytes.get(70176..70176 + 24)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LastUpdate at source offset 75160; provenance: FFXIVClientStructs/FFXIV/Client/Game/HousingFurnitureManager.cs
impl<'a> HousingFurnitureManagerView<'a> {
  pub fn last_update(&self) -> Option<i64> {
    let bytes = self.bytes.get(75160..75160 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ObjectManager at source offset 70200; provenance: FFXIVClientStructs/FFXIV/Client/Game/HousingFurnitureManager.cs
impl<'a> HousingFurnitureManagerView<'a> {
  pub fn object_manager(&self) -> Option<crate::native::client::game::HousingObjectManager> {
    let bytes = self.bytes.get(70200..70200 + 4840)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _furnitureMemory at source offset 0; provenance: FFXIVClientStructs/FFXIV/Client/Game/HousingFurnitureManager.cs
impl<'a> HousingFurnitureManagerView<'a> {
  pub fn _furniture_memory(&self) -> Option<[crate::native::client::game::HousingFurniture; 1462]> {
    let bytes = self.bytes.get(0..0 + 70176)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
