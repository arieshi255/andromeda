// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:InteropGenerator.Runtime.BitArray.BitArrayEnumerator: missing-layout-oracle
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct BitArrayEnumerator;
pub struct BitArrayEnumeratorView<'a> {
  bytes: &'a [u8],
}
impl<'a> BitArrayEnumeratorView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field <bitArray>P at source offset 0; provenance: InteropGenerator.Runtime/BitArray.cs
impl<'a> BitArrayEnumeratorView<'a> {
  pub fn _bit_array_p(&self) -> core::option::Option<crate::native::recovered33::interop::interop_generator::runtime::BitArray> {
    let bytes = self.bytes.get(0..0 + 16)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _index at source offset 16; provenance: InteropGenerator.Runtime/BitArray.cs
impl<'a> BitArrayEnumeratorView<'a> {
  pub fn _index(&self) -> core::option::Option<i32> {
    let bytes = self.bytes.get(16..16 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
