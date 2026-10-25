//! Explicit hashing policies for pinned `STD.Helper` declarations.
//!
//! `DefaultHasher<T>` in the source hashes the native object representation,
//! including padding.  Rust therefore exposes initialized bytes as the safe
//! boundary instead of providing a blanket `&T -> &[u8]` conversion.

/// FNV-1a 64-bit offset basis used by `DefaultHasher<T>`.
pub const FNV1A64_OFFSET_BASIS: u64 = 14_695_981_039_346_656_037;

/// FNV-1a 64-bit prime used by `DefaultHasher<T>`.
pub const FNV1A64_PRIME: u64 = 1_099_511_628_211;

/// Static hash policy corresponding to `IStaticHasher<T>`.
pub trait StaticHasher<T: ?Sized> {
  fn hash(value: &T) -> u64;
}

/// The pinned default native-byte hashing policy.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DefaultHasher;

impl DefaultHasher {
  /// Hash an initialized native-byte representation with wrapping FNV-1a64.
  pub const fn hash_bytes(bytes: &[u8]) -> u64 {
    let mut hash = FNV1A64_OFFSET_BASIS;
    let mut index = 0;
    while index < bytes.len() {
      hash ^= bytes[index] as u64;
      hash = hash.wrapping_mul(FNV1A64_PRIME);
      index += 1;
    }
    hash
  }

  /// Hash an initialized native object representation.
  ///
  /// # Safety
  /// `value` must be non-null, properly aligned for `T`, point to a live `T`,
  /// and every byte in `size_of::<T>()` must be initialized and readable for
  /// the duration of this call.  The caller must also ensure that reading the
  /// representation as bytes is valid for the native object being modeled.
  /// This operation intentionally does not construct a Rust reference and is
  /// not a safe way to hash arbitrary Rust values with potentially uninitialized
  /// padding.
  pub unsafe fn hash_initialized<T>(value: *const T) -> u64 {
    let length = core::mem::size_of::<T>();
    if length == 0 {
      return Self::hash_bytes(&[]);
    }
    // SAFETY: upheld by this function's caller contract.
    let bytes = unsafe { core::slice::from_raw_parts(value.cast::<u8>(), length) };
    Self::hash_bytes(bytes)
  }
}

impl StaticHasher<[u8]> for DefaultHasher {
  fn hash(value: &[u8]) -> u64 {
    Self::hash_bytes(value)
  }
}
