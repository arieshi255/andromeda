// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct Guid {
  #[doc = "source-name: Data1"]
  pub data1: u32,
  #[doc = "source-name: Data2"]
  pub data2: u16,
  #[doc = "source-name: Data3"]
  pub data3: u16,
  #[doc = "source-name: Data4"]
  pub data4: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Guid {
  pub const fn from_le_components(data1: u32, data2: u16, data3: u16, data4: [u8; 8]) -> Self {
    Self {
      data1: u32::from_le(data1),
      data2: u16::from_le(data2),
      data3: u16::from_le(data3),
      data4: data4
    }
  }
  pub const fn to_le_components(self) -> (u32, u16, u16, [u8; 8]) {
    (self.data1.to_le(), self.data2.to_le(), self.data3.to_le(), self.data4)
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct Half {
  #[doc = "source-name: Bits"]
  pub bits: u16
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Half {
  pub const fn from_bits(bits: u16) -> Self {
    Self { bits: bits }
  }
  pub const fn to_bits(self) -> u16 {
    self.bits
  }
  pub const fn from_le_bytes(bytes: [u8; 2]) -> Self {
    Self::from_bits(u16::from_le_bytes(bytes))
  }
  pub const fn to_le_bytes(self) -> [u8; 2] {
    self.bits.to_le_bytes()
  }
}
