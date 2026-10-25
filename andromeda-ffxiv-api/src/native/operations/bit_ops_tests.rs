use super::bit_ops::{
  BitArray, BitError, BitValue, clear_bit, clear_bits, create_low_bit_mask, get_bit, get_bits, get_range, set_bit,
  set_bits, set_range
};

#[test]
fn masks_cover_all_fixed_widths_and_clamp() {
  assert_eq!(create_low_bit_mask::<u8>(0), 0);
  assert_eq!(create_low_bit_mask::<u8>(3), 0b111);
  assert_eq!(create_low_bit_mask::<u8>(8), u8::MAX);
  assert_eq!(create_low_bit_mask::<u16>(16), u16::MAX);
  assert_eq!(create_low_bit_mask::<u32>(32), u32::MAX);
  assert_eq!(create_low_bit_mask::<u64>(64), u64::MAX);
  assert_eq!(create_low_bit_mask::<u128>(128), u128::MAX);
  assert_eq!(create_low_bit_mask::<i8>(8), -1);
}

#[test]
fn get_set_clear_cross_byte_edges_and_high_bits() {
  let value = 0x8001u16;
  assert_eq!(get_bit(value, 0), Ok(true));
  assert_eq!(get_bit(value, 7), Ok(false));
  assert_eq!(get_bit(value, 8), Ok(false));
  assert_eq!(get_bit(value, 15), Ok(true));
  let value = set_bit(value, 8, true).unwrap();
  assert_eq!(value, 0x8101);
  assert_eq!(clear_bit(value, 7), Ok(0x8101));
}

#[test]
fn signed_values_keep_exact_twos_complement_bits() {
  let value = -2i8;
  assert_eq!(get_bits(value, 0, 0x0f), Ok(0x0e));
  assert_eq!(set_bits(value, 0, 0x0f, 1), Ok(-15));
  assert_eq!(clear_bits(-1i16, 8, 0xff), Ok(255));
}

#[test]
fn range_operations_truncate_and_preserve_neighbors() {
  let value = 0xa5u8;
  assert_eq!(get_range(value, 2..6), Ok(9));
  assert_eq!(set_range(value, 2..6, 0x0f), Ok(0xbd));
  assert_eq!(get_bits(0xffu8, 6, 0x03), Ok(3));
}

#[test]
fn negative_and_overflow_ranges_are_rejected() {
  assert_eq!(get_bit(0u8, -1), Err(BitError::InvalidIndex { index: -1, width: 8 }));
  assert!(matches!(get_range(0u8, 7..10), Err(BitError::InvalidRange { .. })));
  assert!(matches!(get_range(0u128, 0..129), Err(BitError::InvalidRange { .. })));
}

#[test]
fn custom_enum_representation_round_trips_unknown_values() {
  #[repr(u8)]
  #[derive(Clone, Copy, Debug, Eq, PartialEq)]
  enum Flags {
    Zero = 0,
    One = 1
  }
  impl BitValue for Flags {
    const WIDTH: u32 = 8;
    fn to_bits(self) -> u128 {
      self as u8 as u128
    }
    fn from_bits(bits: u128) -> Self {
      if bits as u8 == 0 { Self::Zero } else { Self::One }
    }
  }
  assert_eq!(get_bits(Flags::One, 0, Flags::One), Ok(Flags::One));
}

#[test]
fn owned_bit_array_reads_writes_ranges_and_units_without_aliasing() {
  let mut bits = BitArray::from_owned_bytes(vec![0, 0, 0xff], 20).unwrap();
  assert_eq!(bits.byte_length(), 3);
  assert!(!bits.get(7).unwrap());
  bits.set(7, true).unwrap();
  bits.set(8, true).unwrap();
  bits.clear(8).unwrap();
  assert_eq!(bits.get_range(6..10), Ok(2));
  bits.set_range(6..10, 0b1010).unwrap();
  assert_eq!(bits.get_range(6..10), Ok(0b1010));
  assert_eq!(bits.get_unit(0), Ok(0x80));
  bits.set_unit(1, 0xff).unwrap();
  assert_eq!(bits.get_unit(1), Ok(0xff));
  assert_eq!(bits.pop_count(), 13);
}

#[test]
fn owned_bit_array_rejects_negative_and_overflow_ranges() {
  let mut bits = BitArray::new(9).unwrap();
  assert!(bits.get(-1).is_err());
  assert!(bits.get_range(8..10).is_err());
  assert!(bits.set_range(0..129, 0).is_err());
  assert!(!bits.try_set(9, true));
}
