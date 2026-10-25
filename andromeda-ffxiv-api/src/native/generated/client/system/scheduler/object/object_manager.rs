// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct ObjectManager {
  pub __pad_0: [u8; 64],
  #[doc = "source-name: CriticalSection1"]
  pub critical_section1: *mut u8,
  pub __pad_1: [u8; 32],
  #[doc = "source-name: CriticalSection2"]
  pub critical_section2: *mut u8,
  pub __tail: [u8; 40]
}
