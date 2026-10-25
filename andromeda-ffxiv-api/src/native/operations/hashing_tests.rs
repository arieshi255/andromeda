use super::hashing::{DefaultHasher, FNV1A64_OFFSET_BASIS, FNV1A64_PRIME, StaticHasher};

fn dispatch<H, T: ?Sized>(value: &T) -> u64
where
  H: StaticHasher<T>
{
  H::hash(value)
}

#[test]
fn known_fnv1a64_vectors_match_independent_fixture() {
  assert_eq!(DefaultHasher::hash_bytes(b""), 0xcbf2_9ce4_8422_2325);
  assert_eq!(DefaultHasher::hash_bytes(b"a"), 0xaf63_dc4c_8601_ec8c);
  assert_eq!(DefaultHasher::hash_bytes(b"hello"), 0xa430_d846_80aa_bd0b);

  // Independent C/C#-style byte fixture: xor one byte, then multiply modulo
  // 2^64 for each element.  It deliberately contains zero and high bytes.
  const C_FIXTURE: [u8; 4] = [0x00, 0x01, 0xff, 0x80];
  assert_eq!(DefaultHasher::hash_bytes(&C_FIXTURE), 0x4653_dd7f_9a76_930d);
}

#[test]
fn empty_embedded_zero_high_bytes_and_wrapping_are_observable() {
  assert_eq!(DefaultHasher::hash_bytes(&[]), FNV1A64_OFFSET_BASIS);
  assert_ne!(DefaultHasher::hash_bytes(&[0]), DefaultHasher::hash_bytes(&[]));
  assert_eq!(DefaultHasher::hash_bytes(&[0, 1, 0xff, 0x80]), 0x4653_dd7f_9a76_930d);
  assert_eq!(
    DefaultHasher::hash_bytes(&(0u8..=15).collect::<Vec<_>>()),
    0x7c84_dc94_7785_1775
  );
  assert_eq!(FNV1A64_PRIME, 1_099_511_628_211);
}

#[test]
fn trait_dispatch_uses_the_default_policy() {
  assert_eq!(dispatch::<DefaultHasher, [u8]>(b"hello"), 0xa430_d846_80aa_bd0b);
}

#[test]
fn changing_the_prime_changes_the_pinned_result() {
  let mut hash = FNV1A64_OFFSET_BASIS;
  for byte in b"hello" {
    hash = (hash ^ *byte as u64).wrapping_mul(FNV1A64_PRIME.wrapping_add(2));
  }
  assert_ne!(hash, DefaultHasher::hash_bytes(b"hello"));
}

#[test]
fn unsafe_initialized_object_bytes_match_the_safe_byte_boundary() {
  let bytes = [0x00_u8, 0x01, 0xff, 0x80];
  let raw_hash = unsafe { DefaultHasher::hash_initialized(bytes.as_ptr().cast::<[u8; 4]>()) };
  assert_eq!(raw_hash, DefaultHasher::hash_bytes(&bytes));
}
