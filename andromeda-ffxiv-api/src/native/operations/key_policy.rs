//! Lifetime-correct key policies for pinned `STD.Helper` declarations.
//!
//! Pair extraction is intentionally expressed as an explicit reference policy.
//! It does not cast a generated pair descriptor, guess its layout, or fabricate
//! a live game reference.

/// Rust equivalent of `IStaticKeyExtractor<T, TKey>`.
pub trait StaticKeyExtractor<Input: ?Sized, Key: ?Sized> {
  fn extract_key<'a>(&self, value: &'a Input) -> &'a Key;
}

/// The identity policy corresponding to `DefaultKeyExtractor<T>`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DefaultKeyExtractor;

impl<T: ?Sized> StaticKeyExtractor<T, T> for DefaultKeyExtractor {
  fn extract_key<'a>(&self, value: &'a T) -> &'a T {
    value
  }
}

/// An explicit first-key reference contract for an owned typed pair.
///
/// Implementations are responsible for returning a reference into `self` and
/// must not manufacture a reference from an address or an assumed generated
/// layout.  This trait is deliberately not implemented for generated pair
/// descriptors in this narrow lane.
pub trait PairKeySource<Key: ?Sized> {
  fn first_key(&self) -> &Key;
}

/// The policy corresponding to `PairKeyExtractor<TKey, TValue>`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PairKeyExtractor;

impl<Pair: ?Sized, Key: ?Sized> StaticKeyExtractor<Pair, Key> for PairKeyExtractor
where
  Pair: PairKeySource<Key>
{
  fn extract_key<'a>(&self, value: &'a Pair) -> &'a Key {
    value.first_key()
  }
}

/// A closure-backed explicit key policy for generated or application-owned
/// pair views whose layout has not been promoted as an ordinary Rust struct.
pub struct ClosureKeyExtractor<F>(pub F);

impl<Pair: ?Sized, Key: ?Sized, F> StaticKeyExtractor<Pair, Key> for ClosureKeyExtractor<F>
where
  F: for<'a> Fn(&'a Pair) -> &'a Key
{
  fn extract_key<'a>(&self, value: &'a Pair) -> &'a Key {
    (self.0)(value)
  }
}
