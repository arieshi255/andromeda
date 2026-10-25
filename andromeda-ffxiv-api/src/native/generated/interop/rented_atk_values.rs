// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.RentedAtkValues: missing-layout-oracle
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct RentedAtkValues;
pub struct RentedAtkValuesView<'a> {
  bytes: &'a [u8]
}
impl<'a> RentedAtkValuesView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field Pointer at source offset 0; provenance: FFXIVClientStructs/Interop/RentedAtkValues.cs
impl<'a> RentedAtkValuesView<'a> {
  pub fn pointer(&self) -> Option<*mut crate::native::component::gui::AtkValue> {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Span at source offset 8; provenance: FFXIVClientStructs/Interop/RentedAtkValues.cs
